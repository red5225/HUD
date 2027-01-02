//! Horizon Visuals: modular client-side entity outlines for Horizon.

mod entities;
mod settings;

use mod_api::{
    ClientHost, EntityOutlineEvent, EntityOutlineRadiusEvent, Hooks, Registrar,
    RegistrationContext,
};

#[derive(Default)]
struct HorizonVisuals;

#[mod_api::horizon_mod]
impl Hooks for HorizonVisuals {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        settings::register(registrar);
    }

    /// Horizon's outline pass has no depth attachment, so selected silhouettes remain
    /// visible behind opaque world geometry. This is a local visual effect only.
    fn entity_outline(&self, host: &dyn ClientHost, event: &mut EntityOutlineEvent<'_>) {
        if !host.setting_bool("enabled").unwrap_or(false) {
            return;
        }

        let class = entities::classify_entity(event.kind);
        if !host.setting_bool(class.setting_key()).unwrap_or(true) {
            return;
        }

        let color = host
            .setting_color(class.color_key())
            .unwrap_or_else(|| class.default_color());
        *event.outline = Some(color);
    }

    fn entity_outline_radius(
        &self,
        host: &dyn ClientHost,
        event: &mut EntityOutlineRadiusEvent,
    ) {
        if !host.setting_bool("enabled").unwrap_or(false) {
            return;
        }

        if let Some(radius) = host.setting_f64("outline_radius") {
            event.radius = radius.clamp(0.5, 8.0) as f32;
        }
    }
}
