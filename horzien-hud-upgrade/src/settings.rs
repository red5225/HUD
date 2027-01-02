//! In-game settings for Horzien HUD Upgrade.
use mod_api::{Registrar, SettingSpec};

const GENERAL: &str = "horzien_hud_upgrade.category.general";
const AIM: &str = "horzien_hud_upgrade.category.aim";
const ATTACK: &str = "horzien_hud_upgrade.category.attack";

pub(crate) fn register(registrar: &mut dyn Registrar) {
    if registrar
        .register_setting(
            SettingSpec::toggle("enabled", "horzien_hud_upgrade.setting.enabled", false)
                .tooltip("horzien_hud_upgrade.setting.enabled.tooltip"),
        )
        .is_ok()
    {
        let _ = registrar.categorize_setting("enabled", GENERAL);
    }

    if registrar
        .register_setting(
            SettingSpec::range(
                "aim_radius",
                "horzien_hud_upgrade.setting.aim_radius",
                1.0,
                30.0,
                1.0,
                8.0,
            )
            .tooltip("horzien_hud_upgrade.setting.aim_radius.tooltip"),
        )
        .is_ok()
    {
        let _ = registrar.categorize_setting("aim_radius", AIM);
    }

    if registrar
        .register_setting(
            SettingSpec::range(
                "smoothness",
                "horzien_hud_upgrade.setting.smoothness",
                0.05,
                1.0,
                0.05,
                0.35,
            )
            .tooltip("horzien_hud_upgrade.setting.smoothness.tooltip"),
        )
        .is_ok()
    {
        let _ = registrar.categorize_setting("smoothness", AIM);
    }

    if registrar
        .register_setting(
            SettingSpec::toggle("auto_attack", "horzien_hud_upgrade.setting.auto_attack", true)
                .tooltip("horzien_hud_upgrade.setting.auto_attack.tooltip"),
        )
        .is_ok()
    {
        let _ = registrar.categorize_setting("auto_attack", ATTACK);
    }

    if registrar
        .register_setting(
            SettingSpec::range(
                "attack_delay_ticks",
                "horzien_hud_upgrade.setting.attack_delay_ticks",
                1.0,
                40.0,
                1.0,
                10.0,
            )
            .tooltip("horzien_hud_upgrade.setting.attack_delay_ticks.tooltip"),
        )
        .is_ok()
    {
        let _ = registrar.categorize_setting("attack_delay_ticks", ATTACK);
    }

    if registrar
        .register_setting(
            SettingSpec::toggle("kill_aura", "horzien_hud_upgrade.setting.kill_aura", false)
                .tooltip("horzien_hud_upgrade.setting.kill_aura.tooltip"),
        )
        .is_ok()
    {
        let _ = registrar.categorize_setting("kill_aura", ATTACK);
    }

    if registrar
        .register_setting(
            SettingSpec::range(
                "kill_aura_radius",
                "horzien_hud_upgrade.setting.kill_aura_radius",
                1.0,
                4.2,
                0.1,
                3.0,
            )
            .tooltip("horzien_hud_upgrade.setting.kill_aura_radius.tooltip"),
        )
        .is_ok()
    {
        let _ = registrar.categorize_setting("kill_aura_radius", ATTACK);
    }
}
