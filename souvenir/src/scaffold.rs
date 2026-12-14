//! Scaffold — automatic block placement beneath the player while moving, bridging, or towering.
//!
//! Pure placement solver, hotbar block selector, and cooldown/keep-Y state machine so all logic
//! is thoroughly unit-testable without game state.

use crate::bridging::runtime::{Aabb, Block, Face, World, is_air, is_torch};

pub const SCAFFOLD_MIN_DELAY: f64 = 0.0;
pub const SCAFFOLD_MAX_DELAY: f64 = 10.0;
pub const SCAFFOLD_DEFAULT_DELAY: u32 = 0;

/// Horizontal neighbor search order when bridging outward over air.
const HORIZ_FACES: [Face; 4] = [Face::North, Face::South, Face::East, Face::West];

/// Vertical + horizontal support directions checked for placing a block at `target`.
/// Checks `Down` first (for towering up), then the four horizontal neighbors (for bridging).
const SUPPORT_DIRS: [Face; 5] = [Face::Down, Face::North, Face::South, Face::East, Face::West];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScaffoldSettings {
    pub enabled: bool,
    /// Automatically switch to a suitable solid block in hotbar slots `0..9`.
    pub auto_switch: bool,
    /// Automatically sneak at block edges when walking over air to prevent falling.
    pub safe_walk: bool,
    /// Place blocks directly underneath while holding Jump (`Space`) to tower upward.
    pub tower: bool,
    /// Lock scaffold Y level to the starting ground height while moving horizontally.
    pub keep_y: bool,
    /// Send a hand-swing animation packet on each placement.
    pub swing_hand: bool,
    /// Minimum tick cooldown between consecutive block placements (`0..=10`).
    pub place_delay: u32,
}

impl Default for ScaffoldSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            auto_switch: true,
            safe_walk: true,
            tower: true,
            keep_y: false,
            swing_hand: true,
            place_delay: SCAFFOLD_DEFAULT_DELAY,
        }
    }
}

impl ScaffoldSettings {
    pub fn clamp_delay(value: f64) -> u32 {
        if value.is_finite() {
            value.round().clamp(SCAFFOLD_MIN_DELAY, SCAFFOLD_MAX_DELAY) as u32
        } else {
            SCAFFOLD_DEFAULT_DELAY
        }
    }
}

/// A resolved scaffold placement: click `face` of `support_pos` to place a block at `target_pos`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScaffoldPlacement {
    pub support_pos: [i32; 3],
    pub face: Face,
    pub target_pos: [i32; 3],
}

/// Runtime controller for Scaffold cooldown & Keep-Y height lock.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScaffoldController {
    cooldown: u32,
    locked_y: Option<i32>,
}

impl ScaffoldController {
    pub fn reset(&mut self) {
        self.cooldown = 0;
        self.locked_y = None;
    }

    pub fn tick_cooldown(&mut self) {
        if self.cooldown > 0 {
            self.cooldown -= 1;
        }
    }

    pub fn ready(&self) -> bool {
        self.cooldown == 0
    }

    pub fn on_placed(&mut self, settings: ScaffoldSettings) {
        self.cooldown = settings.place_delay;
    }

    /// Computes the desired support-block Y level beneath the player's feet.
    pub fn target_y(
        &mut self,
        settings: ScaffoldSettings,
        feet_y: f64,
        on_ground: bool,
        jumping: bool,
    ) -> i32 {
        let natural_under_y = (feet_y - 0.05).floor() as i32;
        // When standing cleanly on integer ground `y`, `(y - 0.05).floor()` is `y - 1`.
        // If `feet_y` is slightly above an integer (mid-jump), `floor(feet_y - 0.05)` is the block
        // right beneath the feet; ensure we always place strictly below feet:
        let under_y = if f64::from(natural_under_y) + 1.0 > feet_y + 0.01 {
            natural_under_y - 1
        } else {
            natural_under_y
        };

        if !settings.keep_y || (settings.tower && jumping) {
            self.locked_y = None;
            return under_y;
        }

        if on_ground || self.locked_y.is_none() || under_y < self.locked_y.unwrap_or(under_y) {
            self.locked_y = Some(under_y);
        }
        self.locked_y.unwrap_or(under_y)
    }
}

/// Returns `true` when `block_name` is a safe, full solid building block suitable for scaffolding.
/// Filters out torches, gravity blocks (sand/gravel/powder/anvil), interactive/hazardous blocks,
/// and thin/non-full decorations.
pub fn is_scaffold_block(block_name: &str) -> bool {
    let path = block_name.strip_prefix("minecraft:").unwrap_or(block_name);
    if path.is_empty() || is_torch(block_name) {
        return false;
    }
    if matches!(
        path,
        "air"
            | "cave_air"
            | "void_air"
            | "water"
            | "lava"
            | "sand"
            | "red_sand"
            | "suspicious_sand"
            | "gravel"
            | "suspicious_gravel"
            | "dragon_egg"
            | "tnt"
            | "cactus"
            | "scaffolding"
            | "cobweb"
            | "powder_snow"
            | "pointed_dripstone"
            | "chest"
            | "trapped_chest"
            | "ender_chest"
            | "crafting_table"
            | "furnace"
            | "blast_furnace"
            | "smoker"
            | "enchanting_table"
            | "brewing_stand"
            | "beacon"
            | "bell"
            | "lectern"
            | "respawn_anchor"
            | "campfire"
            | "soul_campfire"
            | "magma_block"
            | "soul_sand"
            | "slime_block"
            | "honey_block"
            | "ice"
            | "frosted_ice"
            | "ladder"
            | "vine"
            | "lever"
            | "tripwire_hook"
            | "redstone_wire"
            | "repeater"
            | "comparator"
            | "flower_pot"
            | "lily_pad"
            | "bamboo"
            | "sugar_cane"
            | "kelp"
            | "seagrass"
            | "short_grass"
            | "tall_grass"
            | "fern"
            | "large_fern"
            | "dead_bush"
            | "sweet_berry_bush"
            | "glow_lichen"
            | "sculk_vein"
            | "sculk_shrieker"
            | "sculk_sensor"
            | "calibrated_sculk_sensor"
    ) {
        return false;
    }

    let bad_suffixes = [
        "_concrete_powder",
        "_anvil",
        "anvil",
        "_carpet",
        "_slab",
        "_stairs",
        "_fence",
        "_fence_gate",
        "_wall",
        "_door",
        "_trapdoor",
        "_button",
        "_pressure_plate",
        "_sign",
        "_hanging_sign",
        "_banner",
        "_bed",
        "_sapling",
        "_leaves",
        "_pane",
        "_bars",
        "_rail",
        "_coral",
        "_coral_fan",
        "_candle",
        "_head",
        "_skull",
        "_shulker_box",
        "_tulip",
        "_mushroom",
        "_flower",
        "_vines",
        "_sprouts",
        "_roots",
        "_fungus",
        "_bud",
        "_cluster",
        "_lantern",
        "_chain",
        "_rod",
    ];
    for suffix in bad_suffixes {
        if path.ends_with(suffix) {
            return false;
        }
    }
    true
}

/// Checks whether a block is solid support we can click against.
fn is_solid_support(block: &Block) -> bool {
    !is_air(&block.name) && !block.replaceable && !block.liquid
}

/// Checks whether a cell can be replaced by a newly placed scaffold block.
fn is_placeable_gap(block: &Block) -> bool {
    is_air(&block.name) || block.replaceable || block.liquid
}

/// Checks whether placing a full unit block at `pos` would overlap the player's body AABB.
/// Permits towering directly below feet (top of block <= feet Y + tiny epsilon).
fn intersects_player(pos: [i32; 3], player_aabb: Aabb) -> bool {
    let bx0 = f64::from(pos[0]);
    let by0 = f64::from(pos[1]);
    let bz0 = f64::from(pos[2]);
    let bx1 = bx0 + 1.0;
    let by1 = by0 + 1.0;
    let bz1 = bz0 + 1.0;

    // If the top of the placed block is at or below the player's feet, allow it (supports towering).
    if by1 <= player_aabb.min[1] + 0.05 {
        return false;
    }

    let eps = 1e-4;
    bx0 < player_aabb.max[0] - eps
        && bx1 > player_aabb.min[0] + eps
        && by0 < player_aabb.max[1] - eps
        && by1 > player_aabb.min[1] + eps
        && bz0 < player_aabb.max[2] - eps
        && bz1 > player_aabb.min[2] + eps
}

/// Attempts to find a valid support block directly adjacent to `target`.
fn direct_support(world: &dyn World, target: [i32; 3]) -> Option<ScaffoldPlacement> {
    for dir in SUPPORT_DIRS {
        let off = dir.offset();
        let support = [target[0] + off[0], target[1] + off[1], target[2] + off[2]];
        if let Some(block) = world.block(support)
            && is_solid_support(&block)
        {
            return Some(ScaffoldPlacement {
                support_pos: support,
                face: dir.opposite(),
                target_pos: target,
            });
        }
    }
    None
}

/// Solves the next block placement under the player for Scaffold.
///
/// 1. Computes target cell `[floor(feet_x), target_y, floor(feet_z)]`.
/// 2. If already solid (player is standing on solid ground), returns `None`.
/// 3. Checks direct neighbors of `target` (`Down`, `N/S/E/W`).
/// 4. If none are solid (player stepped diagonally past a corner), checks the 4 horizontal
///    neighbors of `target` as intermediate stepping stones so diagonal bridging never stalls.
pub fn find_placement(
    world: &dyn World,
    feet_pos: [f64; 3],
    target_y: i32,
    player_aabb: Aabb,
) -> Option<ScaffoldPlacement> {
    let target = [
        feet_pos[0].floor() as i32,
        target_y,
        feet_pos[2].floor() as i32,
    ];
    let current = world.block(target)?;
    if !is_placeable_gap(&current) {
        return None;
    }
    if intersects_player(target, player_aabb) {
        return None;
    }

    if let Some(hit) = direct_support(world, target) {
        return Some(hit);
    }

    // Diagonal / corner bridge fallback: place a connecting horizontal block adjacent to `target`
    // that itself has a solid neighbor (picks the candidate closest to player feet).
    let mut best: Option<(f64, ScaffoldPlacement)> = None;
    for dir in HORIZ_FACES {
        let off = dir.offset();
        let intermediate = [target[0] + off[0], target[1], target[2] + off[2]];
        let Some(blk) = world.block(intermediate) else {
            continue;
        };
        if !is_placeable_gap(&blk) || intersects_player(intermediate, player_aabb) {
            continue;
        }
        if let Some(hit) = direct_support(world, intermediate) {
            let cx = f64::from(intermediate[0]) + 0.5 - feet_pos[0];
            let cz = f64::from(intermediate[2]) + 0.5 - feet_pos[2];
            let d2 = cx * cx + cz * cz;
            if best.is_none_or(|(bd, _)| d2 < bd) {
                best = Some((d2, hit));
            }
        }
    }
    best.map(|(_, p)| p)
}

/// Returns `true` when the player is walking toward an air drop-off and `safe_walk` should engage sneak.
pub fn should_safe_walk(
    world: &dyn World,
    feet_pos: [f64; 3],
    yaw_deg: f32,
    forward_input: f32,
    strafe_input: f32,
) -> bool {
    if forward_input.abs() < 1e-3 && strafe_input.abs() < 1e-3 {
        return false;
    }
    let yaw_rad = f64::from(yaw_deg).to_radians();
    let f = f64::from(forward_input);
    let s = f64::from(strafe_input);
    let dx = s * yaw_rad.cos() - f * yaw_rad.sin();
    let dz = f * yaw_rad.cos() + s * yaw_rad.sin();
    let len = dx.hypot(dz);
    if len < 1e-6 {
        return false;
    }
    // Probe 0.32 blocks ahead along movement direction right beneath feet.
    let probe = [
        (feet_pos[0] + (dx / len) * 0.32).floor() as i32,
        (feet_pos[1] - 0.05).floor() as i32,
        (feet_pos[2] + (dz / len) * 0.32).floor() as i32,
    ];
    let current = [
        feet_pos[0].floor() as i32,
        (feet_pos[1] - 0.05).floor() as i32,
        feet_pos[2].floor() as i32,
    ];
    // Only sneak if we are currently supported and stepping out over air.
    let standing_supported = world
        .block(current)
        .is_some_and(|b| is_solid_support(&b));
    let next_is_gap = world.block(probe).is_some_and(|b| is_placeable_gap(&b));
    standing_supported && next_is_gap
}

/// Encodes a vanilla MC 26.3 `minecraft:set_carried_item` serverbound play packet body (i16 big-endian).
pub fn encode_set_carried_item(slot: u8) -> Vec<u8> {
    i16::from(slot.min(8)).to_be_bytes().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct FakeWorld {
        blocks: HashMap<[i32; 3], Block>,
    }

    impl FakeWorld {
        fn new() -> Self {
            Self {
                blocks: HashMap::new(),
            }
        }
        fn set_solid(&mut self, pos: [i32; 3]) {
            self.blocks
                .insert(pos, Block::new("minecraft:cobblestone", false, false));
        }
    }

    impl World for FakeWorld {
        fn block(&self, pos: [i32; 3]) -> Option<Block> {
            Some(
                self.blocks
                    .get(&pos)
                    .cloned()
                    .unwrap_or_else(|| Block::new("minecraft:air", true, false)),
            )
        }
    }

    fn player_box(feet: [f64; 3]) -> Aabb {
        Aabb::new(
            [feet[0] - 0.3, feet[1], feet[2] - 0.3],
            [feet[0] + 0.3, feet[1] + 1.8, feet[2] + 0.3],
        )
    }

    #[test]
    fn places_block_bridging_out_over_void() {
        let mut world = FakeWorld::new();
        world.set_solid([0, 63, 0]);
        let feet = [1.2, 64.0, 0.5]; // stepped onto X=1 over air, solid at (0, 63, 0)
        let mut ctrl = ScaffoldController::default();
        let settings = ScaffoldSettings {
            enabled: true,
            ..Default::default()
        };
        let ty = ctrl.target_y(settings, feet[1], false, false);
        assert_eq!(ty, 63);

        let hit = find_placement(&world, feet, ty, player_box(feet)).expect("should bridge");
        assert_eq!(hit.target_pos, [1, 63, 0]);
        assert_eq!(hit.support_pos, [0, 63, 0]);
        assert_eq!(hit.face, Face::East);
    }

    #[test]
    fn places_block_directly_below_when_towering() {
        let mut world = FakeWorld::new();
        world.set_solid([0, 63, 0]);
        let feet = [0.5, 65.1, 0.5]; // jumped up above (0, 63, 0)
        let mut ctrl = ScaffoldController::default();
        let settings = ScaffoldSettings {
            enabled: true,
            tower: true,
            ..Default::default()
        };
        let ty = ctrl.target_y(settings, feet[1], false, true);
        assert_eq!(ty, 64);

        let hit = find_placement(&world, feet, ty, player_box(feet)).expect("should tower");
        assert_eq!(hit.target_pos, [0, 64, 0]);
        assert_eq!(hit.support_pos, [0, 63, 0]);
        assert_eq!(hit.face, Face::Up);
    }

    #[test]
    fn diagonal_bridge_finds_intermediate_connecting_block() {
        let mut world = FakeWorld::new();
        world.set_solid([0, 63, 0]);
        // Player stepped diagonally to (1, 64, 1) where no direct neighbor of (1, 63, 1) is solid
        let feet = [1.1, 64.0, 1.1];
        let hit = find_placement(&world, feet, 63, player_box(feet)).expect("should find bridge");
        assert!(hit.target_pos == [1, 63, 0] || hit.target_pos == [0, 63, 1]);
        assert_eq!(hit.support_pos, [0, 63, 0]);
    }

    #[test]
    fn keep_y_locks_height_while_jumping_horizontally() {
        let mut ctrl = ScaffoldController::default();
        let settings = ScaffoldSettings {
            enabled: true,
            keep_y: true,
            tower: false,
            ..Default::default()
        };
        assert_eq!(ctrl.target_y(settings, 64.0, true, false), 63);
        assert_eq!(ctrl.target_y(settings, 65.2, false, true), 63);
        // Stepping down unlocks to lower height
        assert_eq!(ctrl.target_y(settings, 63.0, true, false), 62);
    }

    #[test]
    fn filters_unsafe_and_non_full_blocks() {
        assert!(is_scaffold_block("minecraft:cobblestone"));
        assert!(is_scaffold_block("minecraft:netherrack"));
        assert!(is_scaffold_block("minecraft:oak_planks"));
        assert!(is_scaffold_block("minecraft:stone_bricks"));
        assert!(!is_scaffold_block("minecraft:sand"));
        assert!(!is_scaffold_block("minecraft:gravel"));
        assert!(!is_scaffold_block("minecraft:white_concrete_powder"));
        assert!(!is_scaffold_block("minecraft:torch"));
        assert!(!is_scaffold_block("minecraft:oak_slab"));
        assert!(!is_scaffold_block("minecraft:tnt"));
        assert!(!is_scaffold_block("minecraft:chest"));
    }

    #[test]
    fn safe_walk_engages_only_when_stepping_off_solid_edge() {
        let mut world = FakeWorld::new();
        world.set_solid([0, 63, 0]);
        // Standing near +Z edge of (0,63,0), facing South (yaw=0 -> +Z) and pressing forward
        assert!(should_safe_walk(&world, [0.5, 64.0, 0.85], 0.0, 1.0, 0.0));
        // Walking back toward center of solid block -> no sneak needed
        assert!(!should_safe_walk(&world, [0.5, 64.0, 0.85], 0.0, -1.0, 0.0));
        // Standing still -> no sneak
        assert!(!should_safe_walk(&world, [0.5, 64.0, 0.85], 0.0, 0.0, 0.0));
    }
}
