//! NOVA-HUD: a minimal, borderless native hotbar for Horizon.
//!
//! Replaces only Horizon's namespaced vanilla "minecraft:hotbar" GUI layer. Slot identities are obtained
//! from the current menu's typed Player(0..=8) layout, not guessed indices.

use mod_api::{
    self, ClientHost, Flow, GuiLayerPreEvent, Hooks, MenuSlotKind,
};

const HOTBAR_LAYER: &str = "minecraft:hotbar";

#[derive(Default)]
struct NovaHud;

#[mod_api::horizon_mod]
impl Hooks for NovaHud {
    fn gui_layer_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut GuiLayerPreEvent<'_>,
    ) -> Flow {
        // Horizon passes registry-qualified layer ids (see its HUD renderer),
        // so the vanilla hotbar is "minecraft:hotbar", not "hotbar".
        if event.layer != HOTBAR_LAYER {
            return Flow::Continue;
        }

        let Some(player) = host.local_player() else {
            return Flow::Continue;
        };
        let Some(menu) = player.container_menu(host) else {
            return Flow::Continue;
        };
        let Some(kinds) = menu.slot_kinds(host) else {
            return Flow::Continue;
        };

        // Resolve every hotbar slot before cancelling vanilla. This avoids
        // hiding the original HUD if a menu layout cannot identify all slots.
        let mut menu_slots: [Option<usize>; 9] = [None; 9];
        for (menu_index, kind) in kinds.iter().enumerate() {
            if let MenuSlotKind::Player(inventory_slot) = kind {
                if *inventory_slot < 9 {
                    menu_slots[*inventory_slot as usize] = Some(menu_index);
                }
            }
        }
        if menu_slots.iter().any(Option::is_none) {
            return Flow::Continue;
        }

        let selected = player.selected_slot(host).unwrap_or(0);
        let [screen_width, screen_height] = event.draw.size();
        let left = (screen_width - 182.0) * 0.5;
        let top = screen_height - 22.0;

        for slot in 0..9 {
            let x = left + 3.0 + slot as f32 * 20.0;
            let y = top + 3.0;

            // A subtle under-icon glow, never a square or slot panel.
            if slot == selected {
                event.draw.fill([x - 1.0, y + 14.0, 18.0, 3.0], 0x4588D8FF);
                event.draw.fill_gradient(
                    [x - 1.0, y + 17.0, 18.0, 2.0],
                    0x2088D8FF,
                    0x0088D8FF,
                );
            }

            if let Some(Some(stack)) = menu.slot(host, menu_slots[slot].unwrap()) {
                let count = stack.count();
                let count_text = if count > 1 {
                    Some(count.to_string())
                } else {
                    None
                };
                // Horizon draws the real item model and its durability
                // decoration; the optional text restores the stack count.
                event.draw.gui_draw_item_with(
                    &stack,
                    [x, y],
                    count_text.as_deref(),
                );
            }
        }

        Flow::Cancel
    }
}
