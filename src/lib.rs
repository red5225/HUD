//! NOVA-HITBOX: client-side hitbox visualizer for living entities in Horizon.

use mod_api::{BlockEntityDrawContext, ClientHost, Hooks, Registrar, RegistrationContext, RenderLivingPreEvent, SettingSpec};

const MOD_ID: &str = "nova_hitbox";
const EDGE: f32 = 0.025;
const WIDTH: f32 = 0.60;
const HEIGHT: f32 = 1.80;
const DEPTH: f32 = 0.60;
const COLOR: u32 = 0xD9_35E7FF;

#[derive(Default)]
struct NovaHitbox;

fn edge(draw: &mut dyn BlockEntityDrawContext, from: [f32; 3], to: [f32; 3]) {
    let face = mod_api::CubeFace::new("block/white_concrete");
    let faces = [
        Some(face), Some(face), Some(face),
        Some(face), Some(face), Some(face),
    ];
    let _ = draw.cube(from, to, faces, COLOR);
}

fn draw_box(draw: &mut dyn BlockEntityDrawContext, width: f32, height: f32, depth: f32) {
    let x0 = -width * 0.5;
    let x1 =  width * 0.5;
    let z0 = -depth * 0.5;
    let z1 =  depth * 0.5;
    let y0 = 0.0;
    let y1 = height;
    let e = EDGE;

    // Four vertical edges.
    for &(x, z) in &[(x0, z0), (x0, z1), (x1, z0), (x1, z1)] {
        edge(draw, [x-e, y0, z-e], [x+e, y1, z+e]);
    }
    // Four edges at the feet and four at the top.
    for &y in &[y0, y1] {
        edge(draw, [x0, y-e, z0-e], [x1, y+e, z0+e]);
        edge(draw, [x0, y-e, z1-e], [x1, y+e, z1+e]);
        edge(draw, [x0-e, y-e, z0], [x0+e, y+e, z1]);
        edge(draw, [x1-e, y-e, z0], [x1+e, y+e, z1]);
    }
}

#[mod_api::horizon_mod]
impl Hooks for NovaHitbox {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let enabled = SettingSpec::toggle(
            "enabled",
            "nova_hitbox.setting.enabled",
            false,
        ).tooltip("nova_hitbox.setting.enabled.tooltip");
        let _ = registrar.register_setting(enabled);
        let _ = registrar.categorize_setting("enabled", "nova_hitbox.category.visuals");
    }

    fn render_living_pre(&self, host: &dyn ClientHost, event: &mut RenderLivingPreEvent<'_>) {
        if !host.on(MOD_ID) || !host.setting_bool("enabled").unwrap_or(false) {
            return;
        }
        // Living entities are drawn in a feet-origin, body-relative coordinate space.
        // A standard Minecraft-sized box is used here; the renderer hook covers
        // players, mobs and animals (not dropped items/projectiles).
        let kind = event.entity.kind;
        let (width, height, depth) = if kind == "minecraft:slime" || kind == "minecraft:magma_cube" {
            (WIDTH, HEIGHT, DEPTH)
        } else if kind == "minecraft:ender_dragon" {
            (WIDTH, HEIGHT, DEPTH)
        } else {
            (WIDTH, HEIGHT, DEPTH)
        };
        draw_box(event.draw, width, height, depth);
    }
}
