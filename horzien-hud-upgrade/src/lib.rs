//! Horzien HUD Upgrade: integrated-world-only aim assist and optional auto-attack.
mod aim;
mod settings;

use mod_api::{ClientHost, Hooks, Registrar, RegistrationContext};
use std::sync::atomic::AtomicU64;

const MOD_ID: &str = "horzien_hud_upgrade";

#[derive(Default)]
struct HorzienHudUpgrade {
    ticks: AtomicU64,
    last_attack_tick: AtomicU64,
}

#[mod_api::horizon_mod]
impl Hooks for HorzienHudUpgrade {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        settings::register(registrar);
    }

    /// Runs before each client tick. The integrated-local check is authoritative:
    /// remote multiplayer sessions never receive aim or attack input from this mod.
    fn client_tick_pre(&self, host: &mut dyn ClientHost) {
        if !host.on(MOD_ID) || !host.setting_bool("enabled").unwrap_or(false) {
            aim::clear_target(host);
            return;
        }

        let integrated_local = host
            .client_session()
            .client_server()
            .is_some_and(|server| server.integrated_local);
        if !integrated_local {
            aim::clear_target(host);
            return;
        }

        let tick = self.ticks.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        aim::tick(
            host,
            tick,
            &self.last_attack_tick,
        );
    }
}
