//! Target selection, view easing and singleplayer-only attack input.
use mod_api::{ClientHost, CrosshairTarget, EntityRef};
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_AIM_DISTANCE_SQUARED: f64 = 17.64; // 4.2 blocks; attack reach is checked again by Horizon.
const SELF_EXCLUSION_DISTANCE_SQUARED: f64 = 0.64;

pub(crate) fn clear_target(host: &mut dyn ClientHost) {
    let mut targeting = host.targeting();
    targeting.entity = None;
    targeting.hit_through_walls = false;
    let _ = host.set_targeting(targeting);
}

pub(crate) fn tick(
    host: &mut dyn ClientHost,
    tick: u64,
    last_attack_tick: &AtomicU64,
) {
    let Some(server) = host.client_session().client_server() else {
        clear_target(host);
        return;
    };
    if !server.integrated_local {
        clear_target(host);
        return;
    }

    let Some(origin) = host.camera_placement().map(|placement| placement.eye) else {
        clear_target(host);
        return;
    };
    let Some([current_yaw, current_pitch]) = host.local_rotation() else {
        clear_target(host);
        return;
    };
    let Some(players) = host.client_session().client_player_infos() else {
        clear_target(host);
        return;
    };

    let radius = host.setting_f64("aim_radius").unwrap_or(8.0).clamp(1.0, 30.0) as f32;
    let smoothing = host.setting_f64("smoothness").unwrap_or(0.35).clamp(0.05, 1.0) as f32;
    let attack_delay = host
        .setting_f64("attack_delay_ticks")
        .unwrap_or(10.0)
        .round()
        .clamp(1.0, 40.0) as u64;

    let mut best: Option<(f32, EntityRef, f32, f32)> = None;

    // The player-info table is the client-visible roster. Resolve each UUID to a
    // live player handle through the shared PlayersHost API.
    for info in players {
        let Some(target) = host.player(info.player.uuid).map(|player| player.entity()) else {
            continue;
        };
        let Some([x, feet_y, z]) = host.entity_position(target) else {
            continue;
        };

        // Player eye height is approximately 1.62 blocks above the feet.
        let y = feet_y + 1.62;
        let dx = x - origin[0];
        let dy = y - origin[1];
        let dz = z - origin[2];
        let distance_squared = dx * dx + dy * dy + dz * dz;
        if !(SELF_EXCLUSION_DISTANCE_SQUARED..=MAX_AIM_DISTANCE_SQUARED)
            .contains(&distance_squared)
        {
            continue;
        }

        let horizontal = (dx * dx + dz * dz).sqrt();
        if horizontal <= f64::EPSILON {
            continue;
        }

        // Minecraft yaw 0 faces +Z; positive pitch looks down.
        let desired_yaw = (-dx).atan2(dz).to_degrees() as f32;
        let desired_pitch = (-dy).atan2(horizontal).to_degrees() as f32;
        let yaw_delta = wrap_degrees(desired_yaw - current_yaw);
        let pitch_delta = desired_pitch - current_pitch;
        let angular_distance = (yaw_delta * yaw_delta + pitch_delta * pitch_delta).sqrt();

        if angular_distance > radius {
            continue;
        }

        if best
            .as_ref()
            .is_none_or(|(best_angle, _, _, _)| angular_distance < *best_angle)
        {
            best = Some((angular_distance, target, yaw_delta, pitch_delta));
        }
    }

    let Some((_, target, yaw_delta, pitch_delta)) = best else {
        clear_target(host);
        return;
    };

    // Ease toward the selected player without snapping the camera.
    let new_yaw = current_yaw + yaw_delta * smoothing;
    let new_pitch = (current_pitch + pitch_delta * smoothing).clamp(-90.0, 90.0);
    let _ = host.set_local_rotation(new_yaw, new_pitch);

    // Keep vanilla reach and occlusion checks. The override is revalidated by
    // Horizon when the next pick and attack are processed.
    let mut targeting = host.targeting();
    targeting.entity = Some(target);
    targeting.hit_through_walls = false;
    if !host.set_targeting(targeting) {
        return;
    }

    if !host.setting_bool("auto_attack").unwrap_or(true) || !host.crosshair_living() {
        return;
    }

    // Only click once Horizon's own crosshair read confirms that this exact target
    // is the current living target in attack reach.
    let is_selected_target = matches!(
        host.crosshair_target(),
        Some(CrosshairTarget::Entity { entity, .. }) if entity == target
    );
    if !is_selected_target {
        return;
    }

    let last = last_attack_tick.load(Ordering::Relaxed);
    if tick.saturating_sub(last) < attack_delay {
        return;
    }

    if host.click_mapping("key.attack").is_ok() {
        last_attack_tick.store(tick, Ordering::Relaxed);
    }
}

fn wrap_degrees(angle: f32) -> f32 {
    let mut angle = angle % 360.0;
    if angle >= 180.0 {
        angle -= 360.0;
    }
    if angle < -180.0 {
        angle += 360.0;
    }
    angle
}

#[cfg(test)]
mod tests {
    use super::wrap_degrees;

    #[test]
    fn wraps_yaw_across_both_boundaries() {
        assert!((wrap_degrees(190.0) + 170.0).abs() < 0.001);
        assert!((wrap_degrees(-190.0) - 170.0).abs() < 0.001);
        assert!((wrap_degrees(360.0)).abs() < 0.001);
    }
}
