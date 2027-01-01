//! NOVA-HITBOX: client-side hitbox visualizer for living entities in Horizon.

use mod_api::{BlockEntityDrawContext, ClientHost, Hooks, Registrar, RegistrationContext, RenderLivingPreEvent, SettingSpec, Flow};

const MOD_ID: &str = "nova_hitbox";
const EDGE: f32 = 0.025;
const WIDTH: f32 = 0.60;
const HEIGHT: f32 = 1.80;
const DEPTH: f32 = 0.60;
const COLOR: u32 = 0x35E7FF; // Cube tint is 0xRRGGBB, not ARGB.

#[derive(Default)]
struct NovaHitbox;

fn edge(draw: &mut dyn BlockEntityDrawContext, from: [f32; 3], to: [f32; 3]) {
    // A narrow rectangular prism between two points (not a diagonal solid box).
    let mut lo = [0.0f32; 3];
    let mut hi = [0.0f32; 3];
    for axis in 0..3 {
        lo[axis] = from[axis].min(to[axis]) - EDGE;
        hi[axis] = from[axis].max(to[axis]) + EDGE;
        if (hi[axis] - lo[axis]).abs() < EDGE * 2.0 {
            lo[axis] = from[axis].min(to[axis]) - EDGE;
            hi[axis] = from[axis].max(to[axis]) + EDGE;
        }
    }
    // BlockEntityDrawContext::cube takes model texels (16 texels = 1 block),
    // while this helper's coordinates are in blocks. Convert before submitting.
    for axis in 0..3 {
        lo[axis] *= 16.0;
        hi[axis] *= 16.0;
    }
    let face = mod_api::CubeFace::new("minecraft:block/white_concrete");
    let faces = [Some(face), Some(face), Some(face), Some(face), Some(face), Some(face)];
    let _ = draw.cube(lo, hi, faces, COLOR);
}

fn draw_box(draw: &mut dyn BlockEntityDrawContext, width: f32, height: f32, depth: f32) {
    let x0 = -width * 0.5;
    let x1 =  width * 0.5;
    let z0 = -depth * 0.5;
    let z1 =  depth * 0.5;
    let y0 = 0.0;
    let y1 = height;

    // Four vertical edges.
    for &(x, z) in &[(x0, z0), (x0, z1), (x1, z0), (x1, z1)] {
        edge(draw, [x, y0, z], [x, y1, z]);
    }
    // Four edges at the feet and four at the top.
    for &y in &[y0, y1] {
        edge(draw, [x0, y, z0], [x1, y, z0]);
        edge(draw, [x0, y, z1], [x1, y, z1]);
        edge(draw, [x0, y, z0], [x0, y, z1]);
        edge(draw, [x1, y, z0], [x1, y, z1]);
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

    fn render_living_pre(&self, host: &dyn ClientHost, event: &mut RenderLivingPreEvent<'_>) -> Flow {
        if !host.on(MOD_ID) || !host.setting_bool("enabled").unwrap_or(false) {
            return Flow::Continue;
        }
        // Living entities are drawn in a feet-origin, body-relative coordinate space.
        // A standard Minecraft-sized box is used here; the renderer hook covers
        // players, mobs and animals (not dropped items/projectiles).
        draw_box(event.draw, WIDTH, HEIGHT, DEPTH);
        Flow::Continue
    }
}
