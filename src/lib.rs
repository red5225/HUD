//! Horizon HUD Fixes: client-side living-entity hitbox outlines.

use mod_api::{BlockEntityDrawContext, ClientHost, Flow, Hooks, Registrar, RegistrationContext, RenderLivingPreEvent, SettingSpec};

const MOD_ID: &str = "horizon_hud_fixes";
const EDGE: f32 = 0.025;
const WIDTH: f32 = 0.60;
const HEIGHT: f32 = 1.80;
const DEPTH: f32 = 0.60;
const COLOR: u32 = 0x35E7FF;

#[derive(Default)]
struct HorizonHudFixes;

fn edge(draw: &mut dyn BlockEntityDrawContext, from: [f32; 3], to: [f32; 3]) {
    let mut lo = [0.0f32; 3];
    let mut hi = [0.0f32; 3];
    for axis in 0..3 {
        lo[axis] = from[axis].min(to[axis]) - EDGE;
        hi[axis] = from[axis].max(to[axis]) + EDGE;
    }
    // The entity draw context uses model texels: 16 texels per block.
    for axis in 0..3 {
        lo[axis] *= 16.0;
        hi[axis] *= 16.0;
    }
    let face = Some(mod_api::CubeFace::new("block/white_concrete"));
    draw.cube(lo, hi, [face; 6], COLOR);
}

fn draw_box(draw: &mut dyn BlockEntityDrawContext) {
    let x0 = -WIDTH * 0.5;
    let x1 = WIDTH * 0.5;
    let z0 = -DEPTH * 0.5;
    let z1 = DEPTH * 0.5;
    let y0 = 0.0;
    let y1 = HEIGHT;

    for &(x, z) in &[(x0, z0), (x0, z1), (x1, z0), (x1, z1)] {
        edge(draw, [x, y0, z], [x, y1, z]);
    }
    for &y in &[y0, y1] {
        edge(draw, [x0, y, z0], [x1, y, z0]);
        edge(draw, [x0, y, z1], [x1, y, z1]);
        edge(draw, [x0, y, z0], [x0, y, z1]);
        edge(draw, [x1, y, z0], [x1, y, z1]);
    }
}

#[mod_api::horizon_mod]
impl Hooks for HorizonHudFixes {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        registrar
            .register_setting(
                SettingSpec::toggle(
                    "enabled",
                    "horizon_hud_fixes.setting.enabled",
                    false,
                ),
            )
            .expect("register hitbox toggle");
    }

    fn render_living_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderLivingPreEvent<'_>,
    ) -> Flow {
        if !host.setting_bool("enabled").unwrap_or(false) {
            return Flow::Continue;
        }
        draw_box(event.draw);
        Flow::Continue
    }
}
