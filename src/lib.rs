//! NOVA-HUD: a minimal, borderless native hotbar for Horizon.
//!
//! We replace only the vanilla "hotbar" GUI layer. The item stacks are read
//! from the live local-player menu using its typed Player(0..=8) slot roles,
//! so the implementation also works while a container menu is open.

use mod_api::{
    self, ClientHost, DrawContext, Flow, GuiLayerPreEvent, Hooks, MenuSlotKind,
};

#[derive(Default)]
struct NovaHud;

#[mod_api::horizon_mod]
impl Hooks for NovaHud {
    fn gui_layer_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut GuiLayerPreEvent<'_>,
    ) -> Flow {
        // Leave every other HUD layer completely vanilla.
        if event.layer != "hotbar" {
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

        let selected = player.selected_slot(host).unwrap_or(0);
        let [screen_width, screen_height] = event.draw.size();

        // Vanilla's 182x22 hotbar footprint, with 20 GUI pixels per slot.
        // Only the item layer is retained; the nine backgrounds and frame
        // are intentionally not drawn.
        let hotbar_left = (screen_width - 182.0) * 0.5;
        let hotbar_top = screen_height - 22.0;
        let mut found_hotbar = false;

        for (menu_slot, kind) in kinds.iter().enumerate() {
            let MenuSlotKind::Player(inventory_slot) = kind else {
                continue;
            };
            if *inventory_slot > 8 {
                continue;
            }

            found_hotbar = true;
            let slot = *inventory_slot as usize;
            let x = hotbar_left + 3.0 + slot as f32 * 20.0;
            let y = hotbar_top + 3.0;

            // A restrained translucent glow, not a selected-slot square.
            if slot == selected {
                event.draw.fill([x - 1.0, y - 1.0, 18.0, 18.0], 0x30A8E8FF);
                event.draw.fill_gradient(
                    [x - 1.0, y + 15.0, 18.0, 2.0],
                    0x0088D8FF,
                    0x7088D8FF,
                );
            }

            // DrawContext's stack renderer retains the item's model,
            // durability bar and vanilla count decoration.
            if let Some(Some(stack)) = menu.slot(host, menu_slot) {
                event.draw.gui_draw_item_with(&stack, [x, y], None);
            }
        }

        // If the current menu layout cannot identify the hotbar, do not hide
        // vanilla's HUD and risk making the player's items disappear.
        if found_hotbar {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}
