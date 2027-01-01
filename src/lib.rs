//! Horizon HUD Fixes: client-side entity ESP using Horizon's depth-independent outline pass.
//!
//! Horizon's native entity-outline renderer draws silhouettes into a separate target with no
//! depth attachment, then composites the outline over the world. This makes the outline visible
//! through opaque blocks without changing the entity or sending anything to the server.

use mod_api::{
    ClientHost, EntityOutlineEvent, EntityOutlineRadiusEvent, Hooks, Registrar,
    RegistrationContext, SettingSpec,
};

#[derive(Default)]
struct HorizonHudFixes;

const CATEGORY_GENERAL: &str = "horizon_hud_fixes.category.general";
const CATEGORY_ENTITIES: &str = "horizon_hud_fixes.category.entities";
const CATEGORY_COLORS: &str = "horizon_hud_fixes.category.colors";
const CATEGORY_OUTLINE: &str = "horizon_hud_fixes.category.outline";

fn add_toggle(
    registrar: &mut dyn Registrar,
    key: &str,
    label: &str,
    tooltip: &str,
    category: &str,
    default: bool,
) {
    registrar
        .register_setting(SettingSpec::toggle(key, label, default).tooltip(tooltip))
        .expect("register ESP toggle");
    registrar
        .categorize_setting(key, category)
        .expect("categorize ESP toggle");
}

fn add_color(
    registrar: &mut dyn Registrar,
    key: &str,
    label: &str,
    tooltip: &str,
    default: u32,
) {
    registrar
        .register_setting(SettingSpec::color(key, label, default).tooltip(tooltip))
        .expect("register ESP colour");
    registrar
        .categorize_setting(key, CATEGORY_COLORS)
        .expect("categorize ESP colour");
}

#[derive(Clone, Copy)]
enum EntityClass {
    Player,
    Mob,
    Item,
    Projectile,
    Vehicle,
    Misc,
}

impl EntityClass {
    fn setting_key(self) -> &'static str {
        match self {
            Self::Player => "players",
            Self::Mob => "mobs",
            Self::Item => "dropped_items",
            Self::Projectile => "projectiles",
            Self::Vehicle => "vehicles",
            Self::Misc => "misc",
        }
    }

    fn color_key(self) -> &'static str {
        match self {
            Self::Player => "player_color",
            Self::Mob => "mob_color",
            Self::Item => "item_color",
            Self::Projectile => "projectile_color",
            Self::Vehicle => "vehicle_color",
            Self::Misc => "misc_color",
        }
    }

    fn default_color(self) -> u32 {
        match self {
            Self::Player => 0x55_FF_FF,
            Self::Mob => 0xFF_55_55,
            Self::Item => 0x55_FF_55,
            Self::Projectile => 0xFF_AA_00,
            Self::Vehicle => 0xAA_55_FF,
            Self::Misc => 0xFF_FF_FF,
        }
    }
}

/// Classify common vanilla entity ids for per-type toggles and colours.
/// Unknown/modded entity ids still get ESP as mobs, so custom entities are not silently missed.
fn classify_entity(kind: &str) -> EntityClass {
    let id = kind.rsplit(':').next().unwrap_or(kind);

    if id == "player" {
        return EntityClass::Player;
    }

    if matches!(id, "item" | "experience_orb") {
        return EntityClass::Item;
    }

    if id.ends_with("_arrow")
        || matches!(
            id,
            "arrow"
                | "trident"
                | "snowball"
                | "egg"
                | "ender_pearl"
                | "firework_rocket"
                | "potion"
                | "experience_bottle"
                | "small_fireball"
                | "fireball"
                | "wither_skull"
                | "llama_spit"
                | "shulker_bullet"
                | "dragon_fireball"
                | "wind_charge"
                | "breeze_wind_charge"
                | "wind_charge"
        )
    {
        return EntityClass::Projectile;
    }

    if id.contains("boat") || id.contains("minecart") || id.ends_with("_raft") {
        return EntityClass::Vehicle;
    }

    if matches!(
        id,
        "armor_stand"
            | "item_frame"
            | "glow_item_frame"
            | "painting"
            | "end_crystal"
            | "tnt"
            | "primed_tnt"
            | "falling_block"
            | "text_display"
            | "block_display"
            | "item_display"
            | "interaction"
            | "lightning_bolt"
            | "leash_knot"
    ) {
        return EntityClass::Misc;
    }

    EntityClass::Mob
}

#[mod_api::horizon_mod]
impl Hooks for HorizonHudFixes {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        add_toggle(
            registrar,
            "enabled",
            "horizon_hud_fixes.setting.enabled",
            "horizon_hud_fixes.setting.enabled.tooltip",
            CATEGORY_GENERAL,
            false,
        );

        add_toggle(
            registrar,
            "players",
            "horizon_hud_fixes.setting.players",
            "horizon_hud_fixes.setting.players.tooltip",
            CATEGORY_ENTITIES,
            true,
        );
        add_toggle(
            registrar,
            "mobs",
            "horizon_hud_fixes.setting.mobs",
            "horizon_hud_fixes.setting.mobs.tooltip",
            CATEGORY_ENTITIES,
            true,
        );
        add_toggle(
            registrar,
            "dropped_items",
            "horizon_hud_fixes.setting.dropped_items",
            "horizon_hud_fixes.setting.dropped_items.tooltip",
            CATEGORY_ENTITIES,
            true,
        );
        add_toggle(
            registrar,
            "projectiles",
            "horizon_hud_fixes.setting.projectiles",
            "horizon_hud_fixes.setting.projectiles.tooltip",
            CATEGORY_ENTITIES,
            true,
        );
        add_toggle(
            registrar,
            "vehicles",
            "horizon_hud_fixes.setting.vehicles",
            "horizon_hud_fixes.setting.vehicles.tooltip",
            CATEGORY_ENTITIES,
            true,
        );
        add_toggle(
            registrar,
            "misc",
            "horizon_hud_fixes.setting.misc",
            "horizon_hud_fixes.setting.misc.tooltip",
            CATEGORY_ENTITIES,
            true,
        );

        add_color(
            registrar,
            "player_color",
            "horizon_hud_fixes.setting.player_color",
            "horizon_hud_fixes.setting.player_color.tooltip",
            0x55_FF_FF,
        );
        add_color(
            registrar,
            "mob_color",
            "horizon_hud_fixes.setting.mob_color",
            "horizon_hud_fixes.setting.mob_color.tooltip",
            0xFF_55_55,
        );
        add_color(
            registrar,
            "item_color",
            "horizon_hud_fixes.setting.item_color",
            "horizon_hud_fixes.setting.item_color.tooltip",
            0x55_FF_55,
        );
        add_color(
            registrar,
            "projectile_color",
            "horizon_hud_fixes.setting.projectile_color",
            "horizon_hud_fixes.setting.projectile_color.tooltip",
            0xFF_AA_00,
        );
        add_color(
            registrar,
            "vehicle_color",
            "horizon_hud_fixes.setting.vehicle_color",
            "horizon_hud_fixes.setting.vehicle_color.tooltip",
            0xAA_55_FF,
        );
        add_color(
            registrar,
            "misc_color",
            "horizon_hud_fixes.setting.misc_color",
            "horizon_hud_fixes.setting.misc_color.tooltip",
            0xFF_FF_FF,
        );

        registrar
            .register_setting(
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
            .expect("register ESP outline radius");
        registrar
            .categorize_setting("outline_radius", CATEGORY_OUTLINE)
            .expect("categorize ESP outline radius");
    }

    /// Set the outline colour for each entity the client is drawing.
    /// Horizon renders these silhouettes in its no-depth entity-outline pass, so walls do not
    /// occlude the ESP. This affects only the local client.
    fn entity_outline(&self, host: &dyn ClientHost, event: &mut EntityOutlineEvent<'_>) {
        if !host.setting_bool("enabled").unwrap_or(false) {
            return;
        }

        let class = classify_entity(event.kind);
        if !host.setting_bool(class.setting_key()).unwrap_or(true) {
            return;
        }

        let color = host
            .setting_color(class.color_key())
            .unwrap_or_else(|| class.default_color());
        *event.outline = Some(color);
    }

    /// Width of Horizon's global entity-outline blur. Horizon clamps the supported value to 0..=8.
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
