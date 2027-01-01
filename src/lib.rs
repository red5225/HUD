//! NOVA-HUD: configurable resource counters and low-inventory alerts for Horizon.
//!
//! Each alert line in Options > Mods is:
//!     minecraft:totem_of_undying=1
//!
//! Counts are summed from the player's actual inventory-backed menu slots:
//! hotbar, main inventory, armour and offhand. Container storage is not counted.

use mod_api::{
    self, ClientHost, ClientTickPreEvent, GuiRenderPostEvent, Hooks,
    Identifier, InputKeyEvent, ItemKey, KeyAction, MenuSlotBacking, Registrar,
    RegistrationContext, SettingSpec,
};

use std::sync::Mutex;

const MOD_ID: &str = "nova_hud";
const PLAYER_INVENTORY_SLOTS: usize = 41;

const DEFAULT_ALERTS: &[&str] = &[
    "minecraft:totem_of_undying=1",
    "minecraft:golden_apple=4",
    "minecraft:ender_pearl=16",
    "minecraft:obsidian=64",
    "minecraft:cobweb=16",
    "minecraft:cooked_beef=16",
    "minecraft:golden_carrot=16",
    "minecraft:end_crystal=8",
];

#[derive(Clone)]
struct TrackedItem {
    key: ItemKey,
    label: String,
    minimum: u32,
}

#[derive(Clone)]
struct ResourceRow {
    key: ItemKey,
    label: String,
    count: u32,
    minimum: u32,
    low: bool,
}

#[derive(Default)]
struct Snapshot {
    enabled: bool,
    show_all: bool,
    corner: usize,
    max_rows: usize,
    rows: Vec<ResourceRow>,
}

#[derive(Default)]
struct NovaResources {
    snapshot: Mutex<Snapshot>,
}

impl NovaResources {
    fn clear(&self) {
        *self.snapshot.lock().unwrap() = Snapshot::default();
    }

    fn refresh(&self, host: &mut dyn ClientHost) {
        if !host.on(MOD_ID) {
            self.clear();
            return;
        }

        let enabled = host.setting_bool("enabled").unwrap_or(true);
        if !enabled {
            self.clear();
            return;
        }

        let show_all = host.setting_bool("show_all").unwrap_or(false);
        let corner = host.setting_choice("corner").unwrap_or(0) as usize;
        let max_rows = host
            .setting_f64("max_rows")
            .unwrap_or(8.0)
            .round()
            .clamp(1.0, 12.0) as usize;

        let Some(player) = host.local_player() else {
            self.clear();
            return;
        };
        let Some(menu) = player.container_menu(host) else {
            self.clear();
            return;
        };
        let Some(slot_count) = menu.slot_count(host) else {
            self.clear();
            return;
        };

        let mut tracked = Vec::<TrackedItem>::new();
        for line in host.setting_text_list("alerts").unwrap_or_default() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let Some((raw_id, raw_minimum)) = line.split_once('=') else {
                continue;
            };
            let raw_id = raw_id.trim();
            let Ok(minimum) = raw_minimum.trim().parse::<u32>() else {
                continue;
            };
            let Ok(identifier) = Identifier::parse(raw_id) else {
                continue;
            };
            let Some(key) = host.item_key(&identifier) else {
                // An uninstalled mod item or misspelled id is ignored rather
                // than generating a false zero-count warning.
                continue;
            };

            if let Some(existing) = tracked.iter_mut().find(|entry| entry.key == key) {
                existing.minimum = minimum;
            } else {
                tracked.push(TrackedItem {
                    key,
                    label: display_label(raw_id),
                    minimum,
                });
            }
        }

        if tracked.is_empty() {
            *self.snapshot.lock().unwrap() = Snapshot {
                enabled: true,
                show_all,
                corner,
                max_rows,
                rows: Vec::new(),
            };
            return;
        }

        let mut totals = vec![0u32; tracked.len()];
        let mut seen_player_slots = [false; PLAYER_INVENTORY_SLOTS];

        // MenuSlotBacking::Player identifies the actual player-owned storage,
        // even when a chest, furnace or another container screen is open.
        for menu_index in 0..slot_count {
            let Some(MenuSlotBacking::Player(inventory_index)) =
                menu.slot_backing(host, menu_index)
            else {
                // Container, ender-chest, crafting and mod-owned storage are
                // deliberately excluded from the player's inventory total.
                continue;
            };
            if inventory_index >= PLAYER_INVENTORY_SLOTS || seen_player_slots[inventory_index] {
                continue;
            }
            seen_player_slots[inventory_index] = true;

            let Some(Some(stack)) = menu.slot(host, menu_index) else {
                continue;
            };
            if let Some(item_index) = tracked.iter().position(|entry| entry.key == stack.item()) {
                totals[item_index] = totals[item_index].saturating_add(stack.count());
            }
        }

        let mut rows = tracked
            .into_iter()
            .zip(totals)
            .map(|(item, count)| ResourceRow {
                key: item.key,
                label: item.label,
                count,
                minimum: item.minimum,
                low: count < item.minimum,
            })
            .collect::<Vec<_>>();

        // Put warnings first so a short overlay never hides the urgent rows.
        rows.sort_by_key(|row| !row.low);

        *self.snapshot.lock().unwrap() = Snapshot {
            enabled: true,
            show_all,
            corner,
            max_rows,
            rows,
        };
    }

    fn draw(&self, event: &mut GuiRenderPostEvent<'_>) {
        if !event.focused || event.gui_hidden {
            return;
        }

        let snapshot = self.snapshot.lock().unwrap();
        if !snapshot.enabled {
            return;
        }

        let visible_count = if snapshot.show_all {
            snapshot.rows.len()
        } else {
            snapshot.rows.iter().filter(|row| row.low).count()
        };
        if visible_count == 0 {
            return;
        }

        let row_count = visible_count.min(snapshot.max_rows);
        let hidden_count = visible_count.saturating_sub(row_count);
        let panel_width = 204.0f32;
        let header_height = 23.0f32;
        let row_height = 18.0f32;
        let footer_height = if hidden_count > 0 { 15.0 } else { 5.0 };
        let panel_height = header_height + row_count as f32 * row_height + footer_height;

        let [screen_width, screen_height] = event.batch.size();
        if screen_width < 80.0 || screen_height < 60.0 {
            return;
        }
        let x = if snapshot.corner % 2 == 0 {
            (screen_width - panel_width - 8.0).max(4.0)
        } else {
            8.0
        };
        let y = if snapshot.corner < 2 {
            8.0
        } else {
            (screen_height - panel_height - 8.0).max(4.0)
        };

        let has_warning = snapshot.rows.iter().any(|row| row.low);
        let accent = if has_warning { 0xffff626e } else { 0xff62c6a1 };
        event.batch.fill([x, y, panel_width, panel_height], 0xe817202b);
        event.batch.fill([x, y, panel_width, 2.0], accent);

        let heading = if snapshot.show_all {
            "RESOURCE COUNTER"
        } else {
            "LOW RESOURCES"
        };
        event.batch.text(heading, [x + 9.0, y + 6.0], 0xfff3f6fb, true);

        let mut rendered = 0usize;
        for row in snapshot.rows.iter().filter(|row| snapshot.show_all || row.low) {
            if rendered >= row_count {
                break;
            }
            let row_y = y + header_height + rendered as f32 * row_height;
            if row.low {
                event.batch.fill(
                    [x + 4.0, row_y, panel_width - 8.0, row_height],
                    0x443e171d,
                );
            }
            let color = if row.low { 0xffff7b83 } else { 0xffd9e2ed };
            let quantity = format!("{} / {}", row.count, row.minimum);
            let quantity_width = event.batch.text_width(&quantity);

            event.batch.item(row.key, [x + 8.0, row_y + 1.0], 15.0);
            event
                .batch
                .text(&row.label, [x + 29.0, row_y + 4.0], color, false);
            event.batch.text(
                &quantity,
                [x + panel_width - quantity_width - 9.0, row_y + 4.0],
                color,
                true,
            );
            rendered += 1;
        }

        if hidden_count > 0 {
            event.batch.text(
                &format!("+ {} more tracked", hidden_count),
                [x + 9.0, y + header_height + row_count as f32 * row_height + 1.0],
                0xffaab7c7,
                false,
            );
        }
    }
}

fn display_label(id: &str) -> String {
    let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", id));
    let name = path.replace('_', " ");
    let name = if namespace == "minecraft" {
        name
    } else {
        format!("{}:{}", namespace, name)
    };

    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => name,
    }
}

#[mod_api::horizon_mod]
impl Hooks for NovaResources {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let enabled = SettingSpec::toggle(
            "enabled",
            "nova_hud.setting.enabled",
            true,
        )
        .tooltip("nova_hud.setting.enabled.tooltip");
        let show_all = SettingSpec::toggle(
            "show_all",
            "nova_hud.setting.show_all",
            false,
        )
        .tooltip("nova_hud.setting.show_all.tooltip");
        let alerts = SettingSpec::text_list(
            "alerts",
            "nova_hud.setting.alerts",
            DEFAULT_ALERTS.iter().copied(),
            300,
        )
        .tooltip("nova_hud.setting.alerts.tooltip");
        let corner = SettingSpec::choice(
            "corner",
            "nova_hud.setting.corner",
            [
                "nova_hud.corner.top_right",
                "nova_hud.corner.top_left",
                "nova_hud.corner.bottom_right",
                "nova_hud.corner.bottom_left",
            ],
            0,
        )
        .tooltip("nova_hud.setting.corner.tooltip");
        let max_rows = SettingSpec::range(
            "max_rows",
            "nova_hud.setting.max_rows",
            1.0,
            12.0,
            1.0,
            8.0,
        )
        .tooltip("nova_hud.setting.max_rows.tooltip");

        for setting in [enabled, show_all, alerts, corner, max_rows] {
            let key = setting.key.clone();
            if registrar.register_setting(setting).is_ok() {
                let category = if key == "alerts" {
                    "nova_hud.category.resources"
                } else {
                    "nova_hud.category.display"
                };
                let _ = registrar.categorize_setting(&key, category);
            }
        }
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        // F8 opens the actual Horizon settings screen for this mod, where the
        // tracked resource list and each minimum can be edited in-game.
        if event.action == KeyAction::Press && event.key == "key.keyboard.f8" && host.playing() {
            host.open_mod_settings(MOD_ID);
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        self.refresh(host);
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        if host.on(MOD_ID) {
            self.draw(event);
        }
    }
}
