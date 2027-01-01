//! Entity classification used by ESP toggles and colour selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EntityClass { Player, Mob, Item, Projectile, Vehicle, Misc }
impl EntityClass {
    pub(crate) fn setting_key(self) -> &'static str {
        match self { Self::Player=>"players",Self::Mob=>"mobs",Self::Item=>"dropped_items",Self::Projectile=>"projectiles",Self::Vehicle=>"vehicles",Self::Misc=>"misc" }
    }
    pub(crate) fn color_key(self) -> &'static str {
        match self { Self::Player=>"player_color",Self::Mob=>"mob_color",Self::Item=>"item_color",Self::Projectile=>"projectile_color",Self::Vehicle=>"vehicle_color",Self::Misc=>"misc_color" }
    }
    pub(crate) fn default_color(self) -> u32 {
        match self { Self::Player=>0x55_FF_FF,Self::Mob=>0xFF_55_55,Self::Item=>0x55_FF_55,Self::Projectile=>0xFF_AA_00,Self::Vehicle=>0xAA_55_FF,Self::Misc=>0xFF_FF_FF }
    }
}
/// Unknown/modded entity ids default to Mob rather than being silently excluded.
pub(crate) fn classify_entity(kind: &str) -> EntityClass {
    let id=kind.rsplit(':').next().unwrap_or(kind);
    if id=="player" { return EntityClass::Player; }
    if matches!(id,"item"|"experience_orb") { return EntityClass::Item; }
    if id.ends_with("_arrow") || matches!(id,"arrow"|"trident"|"snowball"|"egg"|"ender_pearl"|"firework_rocket"|"potion"|"experience_bottle"|"small_fireball"|"fireball"|"wither_skull"|"llama_spit"|"shulker_bullet"|"dragon_fireball"|"wind_charge"|"breeze_wind_charge") { return EntityClass::Projectile; }
    if id.contains("boat") || id.contains("minecart") || id.ends_with("_raft") { return EntityClass::Vehicle; }
    if matches!(id,"armor_stand"|"item_frame"|"glow_item_frame"|"painting"|"end_crystal"|"tnt"|"primed_tnt"|"falling_block"|"text_display"|"block_display"|"item_display"|"interaction"|"lightning_bolt"|"leash_knot") { return EntityClass::Misc; }
    EntityClass::Mob
}
#[cfg(test)]
mod tests {
    use super::{classify_entity,EntityClass};
    #[test] fn classifies_players_items_and_xp() {
        assert_eq!(classify_entity("minecraft:player"),EntityClass::Player);
        assert_eq!(classify_entity("minecraft:item"),EntityClass::Item);
        assert_eq!(classify_entity("minecraft:experience_orb"),EntityClass::Item);
    }
    #[test] fn classifies_projectiles_and_vehicles() {
        assert_eq!(classify_entity("minecraft:spectral_arrow"),EntityClass::Projectile);
        assert_eq!(classify_entity("minecraft:oak_boat"),EntityClass::Vehicle);
        assert_eq!(classify_entity("minecraft:chest_minecart"),EntityClass::Vehicle);
    }
    #[test] fn unknown_entities_fall_back_to_mobs() {
        assert_eq!(classify_entity("example:custom_creature"),EntityClass::Mob);
    }
}
