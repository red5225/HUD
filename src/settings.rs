//! Registration of user-facing Horizon settings.
use mod_api::{Registrar, SettingSpec};

pub(crate) const CATEGORY_GENERAL: &str = "horizon_hud_fixes.category.general";
pub(crate) const CATEGORY_ENTITIES: &str = "horizon_hud_fixes.category.entities";
pub(crate) const CATEGORY_COLORS: &str = "horizon_hud_fixes.category.colors";
pub(crate) const CATEGORY_OUTLINE: &str = "horizon_hud_fixes.category.outline";

fn add_toggle(
    r: &mut dyn Registrar,
    key: &str,
    label: &str,
    tip: &str,
    category: &str,
    default: bool,
) {
    // A refused setting is reported by Horizon on the mod's page. Do not panic
    // during registration and prevent the rest of the mod from loading.
    if r.register_setting(SettingSpec::toggle(key, label, default).tooltip(tip)).is_ok() {
        let _ = r.categorize_setting(key, category);
    }
}

fn add_color(r: &mut dyn Registrar, key: &str, label: &str, tip: &str, default: u32) {
    if r.register_setting(SettingSpec::color(key, label, default).tooltip(tip)).is_ok() {
        let _ = r.categorize_setting(key, CATEGORY_COLORS);
    }
}

pub(crate) fn register(r: &mut dyn Registrar) {
    add_toggle(
        r,
        "enabled",
        "horizon_hud_fixes.setting.enabled",
        "horizon_hud_fixes.setting.enabled.tooltip",
        CATEGORY_GENERAL,
        false,
    );

    for (key, label, tip) in [
        (
            "players",
            "horizon_hud_fixes.setting.players",
            "horizon_hud_fixes.setting.players.tooltip",
        ),
        (
            "mobs",
            "horizon_hud_fixes.setting.mobs",
            "horizon_hud_fixes.setting.mobs.tooltip",
        ),
        (
            "dropped_items",
            "horizon_hud_fixes.setting.dropped_items",
            "horizon_hud_fixes.setting.dropped_items.tooltip",
        ),
        (
            "projectiles",
            "horizon_hud_fixes.setting.projectiles",
            "horizon_hud_fixes.setting.projectiles.tooltip",
        ),
        (
            "vehicles",
            "horizon_hud_fixes.setting.vehicles",
            "horizon_hud_fixes.setting.vehicles.tooltip",
        ),
        (
            "misc",
            "horizon_hud_fixes.setting.misc",
            "horizon_hud_fixes.setting.misc.tooltip",
        ),
    ] {
        add_toggle(r, key, label, tip, CATEGORY_ENTITIES, true);
    }

    for (key, label, tip, default) in [
        (
            "player_color",
            "horizon_hud_fixes.setting.player_color",
            "horizon_hud_fixes.setting.player_color.tooltip",
            0x55_FF_FF,
        ),
        (
            "mob_color",
            "horizon_hud_fixes.setting.mob_color",
            "horizon_hud_fixes.setting.mob_color.tooltip",
            0xFF_55_55,
        ),
        (
            "item_color",
            "horizon_hud_fixes.setting.item_color",
            "horizon_hud_fixes.setting.item_color.tooltip",
            0x55_FF_55,
        ),
        (
            "projectile_color",
            "horizon_hud_fixes.setting.projectile_color",
            "horizon_hud_fixes.setting.projectile_color.tooltip",
            0xFF_AA_00,
        ),
        (
            "vehicle_color",
            "horizon_hud_fixes.setting.vehicle_color",
            "horizon_hud_fixes.setting.vehicle_color.tooltip",
            0xAA_55_FF,
        ),
        (
            "misc_color",
            "horizon_hud_fixes.setting.misc_color",
            "horizon_hud_fixes.setting.misc_color.tooltip",
            0xFF_FF_FF,
        ),
    ] {
        add_color(r, key, label, tip, default);
    }

    if r.register_setting(
        SettingSpec::range(
            "outline_radius",
            "horizon_hud_fixes.setting.outline_radius",
            0.5,
            8.0,
            0.5,
            2.0,
        )
        .tooltip("horizon_hud_fixes.setting.outline_radius.tooltip"),
    )
    .is_ok()
    {
        let _ = r.categorize_setting("outline_radius", CATEGORY_OUTLINE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_spec_is_valid_for_the_pinned_horizon_api() {
        let specs = [
            SettingSpec::toggle("enabled", "enabled", false),
            SettingSpec::toggle("players", "players", true),
            SettingSpec::toggle("mobs", "mobs", true),
            SettingSpec::toggle("dropped_items", "items", true),
            SettingSpec::toggle("projectiles", "projectiles", true),
            SettingSpec::toggle("vehicles", "vehicles", true),
            SettingSpec::toggle("misc", "misc", true),
            SettingSpec::color("player_color", "player", 0x55_FF_FF),
            SettingSpec::color("mob_color", "mob", 0xFF_55_55),
            SettingSpec::color("item_color", "item", 0x55_FF_55),
            SettingSpec::color("projectile_color", "projectile", 0xFF_AA_00),
            SettingSpec::color("vehicle_color", "vehicle", 0xAA_55_FF),
            SettingSpec::color("misc_color", "misc", 0xFF_FF_FF),
            SettingSpec::range("outline_radius", "radius", 0.5, 8.0, 0.5, 2.0),
        ];
        for spec in specs {
            assert_eq!(spec.check(), Ok(()), "invalid setting key: {}", spec.key);
        }
    }
}
