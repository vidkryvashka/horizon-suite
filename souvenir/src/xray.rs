pub const BIT_ENABLED: u16 = 1 << 0;
pub const BIT_VALUABLE_ORES: u16 = 1 << 1;
pub const BIT_COMMON_ORES: u16 = 1 << 2;
pub const BIT_SPAWNERS: u16 = 1 << 3;
pub const BIT_CONTAINERS: u16 = 1 << 4;
pub const BIT_PORTALS: u16 = 1 << 5;
pub const BIT_FLUIDS: u16 = 1 << 6;
pub const BIT_REDSTONE: u16 = 1 << 7;
pub const BIT_STRUCTURES: u16 = 1 << 8;
pub const CAT_AIR: u16 = 1 << 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub enabled: bool,
    pub show_valuable_ores: bool,
    pub show_common_ores: bool,
    pub show_spawners: bool,
    pub show_containers: bool,
    pub show_portals: bool,
    pub show_fluids: bool,
    pub show_redstone: bool,
    pub show_structures: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            show_valuable_ores: true,
            show_common_ores: true,
            show_spawners: true,
            show_containers: true,
            show_portals: true,
            show_fluids: false,
            show_redstone: false,
            show_structures: false,
        }
    }
}

impl Settings {
    /// Returns true if changing from `self` to `other` changes which blocks are visible.
    pub fn visibility_changed(self, other: Self) -> bool {
        if self.enabled != other.enabled {
            return true;
        }
        if !self.enabled {
            return false;
        }
        self.show_valuable_ores != other.show_valuable_ores
            || self.show_common_ores != other.show_common_ores
            || self.show_spawners != other.show_spawners
            || self.show_containers != other.show_containers
            || self.show_portals != other.show_portals
            || self.show_fluids != other.show_fluids
            || self.show_redstone != other.show_redstone
            || self.show_structures != other.show_structures
    }

    /// Packs settings into a lock-free `u16` bitmask for O(1) mixin/mesher checks.
    pub fn to_bits(self) -> u16 {
        let mut bits = 0u16;
        if self.enabled {
            bits |= BIT_ENABLED;
        }
        if self.show_valuable_ores {
            bits |= BIT_VALUABLE_ORES;
        }
        if self.show_common_ores {
            bits |= BIT_COMMON_ORES;
        }
        if self.show_spawners {
            bits |= BIT_SPAWNERS;
        }
        if self.show_containers {
            bits |= BIT_CONTAINERS;
        }
        if self.show_portals {
            bits |= BIT_PORTALS;
        }
        if self.show_fluids {
            bits |= BIT_FLUIDS;
        }
        if self.show_redstone {
            bits |= BIT_REDSTONE;
        }
        if self.show_structures {
            bits |= BIT_STRUCTURES;
        }
        bits
    }
}

/// Pre-classifies a block name into its category bitmask once per registry load.
pub fn classify_block_bits(block_id: &str) -> u16 {
    let path = block_id.strip_prefix("minecraft:").unwrap_or(block_id);
    if matches!(path, "air" | "cave_air" | "void_air") {
        return CAT_AIR;
    }
    let mut bits = 0u16;
    if is_valuable_ore(path) {
        bits |= BIT_VALUABLE_ORES;
    }
    if is_common_ore(path) {
        bits |= BIT_COMMON_ORES;
    }
    if is_spawner_or_special(path) {
        bits |= BIT_SPAWNERS;
    }
    if is_container(path) {
        bits |= BIT_CONTAINERS;
    }
    if is_portal_or_rare(path) {
        bits |= BIT_PORTALS;
    }
    if is_fluid(path) {
        bits |= BIT_FLUIDS;
    }
    if is_redstone_or_rail(path) {
        bits |= BIT_REDSTONE;
    }
    if is_structure_hint(path) {
        bits |= BIT_STRUCTURES;
    }
    bits
}

/// Lock-free O(1) visibility check matching [`should_hide`] for pre-classified block bitmasks.
pub const fn should_hide_bits(block_bits: u16, settings_bits: u16) -> bool {
    if (settings_bits & BIT_ENABLED) == 0 || (block_bits & CAT_AIR) != 0 {
        return false;
    }
    let enabled_cats = settings_bits & !BIT_ENABLED;
    (block_bits & enabled_cats) == 0
}

/// Returns `true` when `block_id` should be hidden by X-Ray under `settings`.
pub fn should_hide(block_id: &str, settings: Settings) -> bool {
    if !settings.enabled {
        return false;
    }
    !should_show(block_id, settings)
}

pub fn should_show(block_id: &str, settings: Settings) -> bool {
    let path = block_id.strip_prefix("minecraft:").unwrap_or(block_id);

    if settings.show_valuable_ores && is_valuable_ore(path) {
        return true;
    }
    if settings.show_common_ores && is_common_ore(path) {
        return true;
    }
    if settings.show_spawners && is_spawner_or_special(path) {
        return true;
    }
    if settings.show_containers && is_container(path) {
        return true;
    }
    if settings.show_portals && is_portal_or_rare(path) {
        return true;
    }
    if settings.show_fluids && is_fluid(path) {
        return true;
    }
    if settings.show_redstone && is_redstone_or_rail(path) {
        return true;
    }
    if settings.show_structures && is_structure_hint(path) {
        return true;
    }
    false
}

fn is_valuable_ore(path: &str) -> bool {
    matches!(
        path,
        "diamond_ore"
            | "deepslate_diamond_ore"
            | "diamond_block"
            | "emerald_ore"
            | "deepslate_emerald_ore"
            | "emerald_block"
            | "ancient_debris"
            | "netherite_block"
            | "gold_ore"
            | "deepslate_gold_ore"
            | "nether_gold_ore"
            | "gold_block"
            | "raw_gold_block"
            | "lapis_ore"
            | "deepslate_lapis_ore"
            | "lapis_block"
            | "redstone_ore"
            | "deepslate_redstone_ore"
            | "redstone_block"
            | "gilded_blackstone"
    )
}

fn is_common_ore(path: &str) -> bool {
    if matches!(
        path,
        "iron_ore"
            | "deepslate_iron_ore"
            | "iron_block"
            | "raw_iron_block"
            | "copper_ore"
            | "deepslate_copper_ore"
            | "copper_block"
            | "raw_copper_block"
            | "coal_ore"
            | "deepslate_coal_ore"
            | "coal_block"
            | "nether_quartz_ore"
            | "quartz_block"
    ) {
        return true;
    }
    !is_valuable_ore(path)
        && (path.ends_with("_ore") || path.starts_with("ore_") || path.contains("_ore_"))
}

fn is_spawner_or_special(path: &str) -> bool {
    matches!(
        path,
        "spawner"
            | "trial_spawner"
            | "vault"
            | "sculk_shrieker"
            | "budding_amethyst"
            | "suspicious_sand"
            | "suspicious_gravel"
            | "creaking_heart"
    )
}

fn is_container(path: &str) -> bool {
    if path == "shulker_box" || path.ends_with("_shulker_box") {
        return true;
    }
    matches!(
        path,
        "chest"
            | "trapped_chest"
            | "ender_chest"
            | "barrel"
            | "decorated_pot"
            | "hopper"
            | "dispenser"
            | "dropper"
            | "furnace"
            | "blast_furnace"
            | "smoker"
            | "brewing_stand"
            | "crafter"
            | "bookshelf"
            | "chiseled_bookshelf"
    )
}

fn is_portal_or_rare(path: &str) -> bool {
    matches!(
        path,
        "end_portal_frame"
            | "end_portal"
            | "end_gateway"
            | "nether_portal"
            | "crying_obsidian"
            | "beacon"
            | "conduit"
            | "lodestone"
            | "respawn_anchor"
            | "enchanting_table"
            | "dragon_egg"
            | "anvil"
            | "chipped_anvil"
            | "damaged_anvil"
            | "smithing_table"
            | "grindstone"
            | "stonecutter"
            | "cartography_table"
            | "loom"
            | "lectern"
            | "bell"
    )
}

fn is_fluid(path: &str) -> bool {
    matches!(path, "lava" | "water" | "bubble_column")
}

fn is_redstone_or_rail(path: &str) -> bool {
    matches!(
        path,
        "redstone_wire"
            | "redstone_torch"
            | "redstone_wall_torch"
            | "repeater"
            | "comparator"
            | "piston"
            | "sticky_piston"
            | "observer"
            | "tnt"
            | "lever"
            | "tripwire_hook"
            | "tripwire"
            | "daylight_detector"
            | "redstone_lamp"
            | "target"
            | "sculk_sensor"
            | "calibrated_sculk_sensor"
            | "sculk_shrieker"
            | "rail"
            | "powered_rail"
            | "detector_rail"
            | "activator_rail"
    )
}

fn is_structure_hint(path: &str) -> bool {
    matches!(
        path,
        "torch"
            | "wall_torch"
            | "soul_torch"
            | "soul_wall_torch"
            | "lantern"
            | "soul_lantern"
            | "chain"
            | "cobweb"
            | "ladder"
            | "oak_planks"
            | "dark_oak_planks"
            | "oak_fence"
            | "dark_oak_fence"
            | "stone_bricks"
            | "mossy_stone_bricks"
            | "cracked_stone_bricks"
            | "iron_bars"
            | "reinforced_deepslate"
            | "sculk_catalyst"
            | "sculk_shrieker"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_xray_hides_nothing() {
        let s = Settings::default();
        assert!(!s.enabled);
        assert!(!should_hide("minecraft:stone", s));
        assert!(!should_hide("minecraft:deepslate", s));
        assert!(!should_hide("minecraft:diamond_ore", s));
    }

    #[test]
    fn enabled_xray_hides_terrain_and_shows_ores_and_loot() {
        let s = Settings {
            enabled: true,
            ..Settings::default()
        };
        assert!(should_hide("minecraft:stone", s));
        assert!(should_hide("minecraft:deepslate", s));
        assert!(should_hide("minecraft:netherrack", s));
        assert!(should_hide("minecraft:dirt", s));
        assert!(should_hide("minecraft:bedrock", s));
        assert!(should_hide("minecraft:lava", s));

        assert!(!should_hide("minecraft:diamond_ore", s));
        assert!(!should_hide("minecraft:deepslate_diamond_ore", s));
        assert!(!should_hide("minecraft:ancient_debris", s));
        assert!(!should_hide("minecraft:iron_ore", s));
        assert!(!should_hide("minecraft:spawner", s));
        assert!(!should_hide("minecraft:trial_spawner", s));
        assert!(!should_hide("minecraft:sculk_shrieker", s));
        assert!(!should_hide("minecraft:chest", s));
        assert!(!should_hide("minecraft:purple_shulker_box", s));
        assert!(!should_hide("minecraft:end_portal_frame", s));
        assert!(!should_hide("mymod:mythril_ore", s));

        // Lock-free bitmask classifier must match string-based should_hide identically
        let bits = s.to_bits();
        for id in [
            "minecraft:stone",
            "minecraft:deepslate",
            "minecraft:glow_lichen",
            "minecraft:sculk_vein",
            "minecraft:sculk_shrieker",
            "minecraft:diamond_ore",
            "minecraft:chest",
            "minecraft:lava",
        ] {
            assert_eq!(
                should_hide_bits(classify_block_bits(id), bits),
                should_hide(id, s),
                "bitmask mismatch for {id}"
            );
        }
        assert!(!should_hide_bits(classify_block_bits("minecraft:air"), bits));
    }

    #[test]
    fn category_toggles_control_visibility() {
        let mut s = Settings {
            enabled: true,
            show_common_ores: false,
            show_fluids: true,
            ..Settings::default()
        };
        assert!(should_hide("minecraft:iron_ore", s));
        assert!(!should_hide("minecraft:diamond_ore", s));
        assert!(!should_hide("minecraft:lava", s));
        assert!(!should_hide("minecraft:water", s));

        s.show_valuable_ores = false;
        assert!(should_hide("minecraft:diamond_ore", s));
    }

    #[test]
    fn visibility_change_detection_tracks_category_changes() {
        let a = Settings {
            enabled: true,
            ..Settings::default()
        };
        let mut b = a;
        assert!(!a.visibility_changed(b));

        b.show_fluids = true;
        assert!(a.visibility_changed(b));

        let off = Settings::default();
        assert!(!off.visibility_changed(Settings {
            show_fluids: true,
            ..Settings::default()
        }));
    }
}
