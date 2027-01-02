//! Kill Aura: attacks the closest valid player in the local world or on an allowlisted server.
//! Reach, occlusion and server validation stay Horizon's own.
use crate::aim::clear_target;
use mod_api::{ClientHost, CrosshairTarget, EntityRef, GameMode};
use std::sync::atomic::{AtomicU64, Ordering};

/// Servers where you have permission to use this, written as you join them,
/// e.g. "play.example.net". The default port (:25565) may be left off.
/// This repository is public, so anything added here is visible to others.
const ALLOWED_SERVERS: &[&str] = &["Mythmc.net"];

/// True in the owned singleplayer world or on an allowlisted server. A missing
/// `client_server()` means there is no logged-in world, so this is false.
pub(crate) fn permitted(host: &mut dyn ClientHost) -> bool {
    let Some(server) = host.client_session().client_server() else {
        return false;
    };
    server.integrated_local
        || server
            .address
            .as_deref()
            .is_some_and(|address| is_allowed(address, ALLOWED_SERVERS))
}

fn is_allowed(address: &str, allowed: &[&str]) -> bool {
    fn normalize(address: &str) -> String {
        let address = address.trim().to_ascii_lowercase();
        address.strip_suffix(":25565").unwrap_or(&address).to_owned()
    }
    let address = normalize(address);
    allowed.iter().any(|entry| normalize(entry) == address)
}

pub(crate) fn tick(host: &mut dyn ClientHost, tick: u64, last_attack_tick: &AtomicU64) {
    let Some(eye) = host.camera_placement().map(|placement| placement.eye) else {
        clear_target(host);
        return;
    };
    let Some(me) = host.local_player().map(|player| player.entity()) else {
        clear_target(host);
        return;
    };
    let Some(players) = host.client_session().client_player_infos() else {
        clear_target(host);
        return;
    };
    let radius = host.setting_f64("kill_aura_radius").unwrap_or(3.0).clamp(1.0, 4.2);

    let mut best: Option<(f64, EntityRef, [f64; 3])> = None;
    for info in players {
        // Creative and spectator players are never targets.
        if !matches!(info.player.game_mode, GameMode::Survival | GameMode::Adventure) {
            continue;
        }
        let Some(target) = host.player(info.player.uuid).map(|player| player.entity()) else {
            continue;
        };
        if target == me {
            continue;
        }
        // Skip dead or dying players.
        let dead = host.client_living_snapshot(target).is_some_and(|living| {
            living.alive == Some(false) || living.health.is_some_and(|health| health <= 0.0)
        });
        if dead {
            continue;
        }
        let Some(feet) = target.position(host) else {
            continue;
        };
        let distance = reach_distance(eye, feet);
        if distance <= radius && best.as_ref().is_none_or(|(nearest, _, _)| distance < *nearest) {
            best = Some((distance, target, feet));
        }
    }

    let Some((_, target, [x, feet_y, z])) = best else {
        clear_target(host);
        return;
    };

    // Face the middle of the target. Minecraft yaw 0 faces +Z; positive pitch looks down.
    let (dx, dy, dz) = (x - eye[0], feet_y + 0.9 - eye[1], z - eye[2]);
    let yaw = (-dx).atan2(dz).to_degrees() as f32;
    let pitch = (-dy).atan2(dx.hypot(dz)).to_degrees() as f32;
    let _ = host.set_local_rotation(yaw, pitch);

    let mut targeting = host.targeting();
    targeting.entity = Some(target);
    targeting.hit_through_walls = false;
    if !host.set_targeting(targeting) {
        return;
    }

    // Attack only once Horizon confirms this exact player is in reach and visible.
    let on_target = matches!(
        host.crosshair_target(),
        Some(CrosshairTarget::Entity { entity, .. }) if entity == target
    );
    if !on_target {
        return;
    }

    let delay = host
        .setting_f64("attack_delay_ticks")
        .unwrap_or(10.0)
        .round()
        .clamp(1.0, 40.0) as u64;
    let last = last_attack_tick.load(Ordering::Relaxed);
    if tick.saturating_sub(last) >= delay && host.click_mapping("key.attack").is_ok() {
        last_attack_tick.store(tick, Ordering::Relaxed);
    }
}

/// Distance from the eye to the closest point of a standing player's hitbox.
fn reach_distance(eye: [f64; 3], feet: [f64; 3]) -> f64 {
    let dx = eye[0] - eye[0].clamp(feet[0] - 0.3, feet[0] + 0.3);
    let dy = eye[1] - eye[1].clamp(feet[1], feet[1] + 1.8);
    let dz = eye[2] - eye[2].clamp(feet[2] - 0.3, feet[2] + 0.3);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

#[cfg(test)]
mod tests {
    use super::{is_allowed, reach_distance};

    #[test]
    fn only_listed_servers_are_allowed() {
        let allowed = ["Play.Example.net"];
        assert!(is_allowed("play.example.net:25565", &allowed));
        assert!(!is_allowed("play.example.net:25566", &allowed));
        assert!(!is_allowed("other.example.net", &allowed));
        assert!(!is_allowed("play.example.net", &[]));
    }

    #[test]
    fn measures_to_the_hitbox() {
        let distance = reach_distance([0.0, 1.62, 0.0], [0.0, 0.0, 3.0]);
        assert!((distance - 2.7).abs() < 1e-9);
    }
}
