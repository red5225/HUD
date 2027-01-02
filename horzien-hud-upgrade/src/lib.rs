//! Horzien HUD Upgrade: singleplayer aim assist, plus Kill Aura for allowlisted servers.
mod aim;
mod kill_aura;
mod settings;

use mod_api::{ClientHost, ClientTickPreEvent, Hooks, Registrar, RegistrationContext};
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

    /// Runs before each client tick. Aim assist stays singleplayer-only.
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        if !host.on(MOD_ID) || !host.setting_bool("enabled").unwrap_or(false) {
            aim::clear_target(host);
            return;
        }

        let kill_aura = host.setting_bool("kill_aura").unwrap_or(false);
        let allowed = if kill_aura {
            kill_aura::permitted(host)
        } else {
            host.client_session()
                .client_server()
                .is_some_and(|server| server.integrated_local)
        };
        if !allowed {
            aim::clear_target(host);
            return;
        }

        let tick = self.ticks.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if kill_aura {
            kill_aura::tick(host, tick, &self.last_attack_tick);
            return;
        }
        aim::tick(host, tick, &self.last_attack_tick);
    }
}
