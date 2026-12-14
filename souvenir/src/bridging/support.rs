//! Game-side glue for Bridging Mod: recompute upstream's reach-around target from the acting
//! player's eye ray, then place the held block.
//!
//! Supports both:
//! - Client-side packet placement (`on_client_use`) via `minecraft:use_item_on` + `minecraft:swing`
//!   so bridging works on external multiplayer servers with `side = "client"`.
//! - Server-side placement (`on_right_click`) when invoked on an integrated server.

use mod_api::{
    BlockFace, BlockKey, BlockMetadata, BlockState, ClientHost, ClipBlock, ClipFluid, Hand, Host,
    HostBlockStates, HostTransaction, Identifier, InteractionResult, ItemClick, ItemPlace,
    ItemResource, ItemStack, LevelRef, ServerHost, ServerboundPlayPacket, SoundSource, StatType,
    StateConstraint, Tag,
};

use super::runtime::{
    Aabb, AxisMode, Block, Face, MIN_BRIDGE_FRACTION, REACH_FALLBACK, SNAP_STRENGTH, Settings,
    View, World, assist_target, is_torch,
};

/// The upstream defaults this slice keeps (see `BridgingConfig`).
const SETTINGS: Settings = Settings {
    min_fraction: MIN_BRIDGE_FRACTION,
    adjacency: true,
    snap: SNAP_STRENGTH,
    axis: AxisMode::Both,
    replace_non_solid: true,
};

/// A player's block interaction range (`Player.blockInteractionRange`, the
/// `minecraft:block_interaction_range` attribute).
const REACH_ATTRIBUTE: &str = "minecraft:block_interaction_range";
/// The item component naming the placed state's properties (vanilla applies it on top of the
/// block's own placement state).
const BLOCK_STATE_COMPONENT: &str = "minecraft:block_state";
/// The item component carrying a block entity's own saved data onto the placed block.
const BLOCK_ENTITY_DATA: &str = "minecraft:block_entity_data";

/// The unit view vector of a vanilla look (`Entity.getViewVector`).
fn view_vector(yaw: f32, pitch: f32) -> [f64; 3] {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}

/// The state properties an item's `minecraft:block_state` component names, in the component's
/// own order. Anything but a string value is ignored: the component's codec is a map of property
/// names to serialized values.
fn placement_constraints(tag: Option<&Tag>) -> Vec<(String, String)> {
    let Some(Tag::Compound(entries)) = tag else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|(name, value)| match value {
            Tag::String(text) => Some((name.to_string_lossy(), text.to_string_lossy())),
            _ => None,
        })
        .collect()
}

/// The volume and pitch vanilla plays a place sound at (`BlockItem.place`):
/// `(volume + 1) / 2` and `pitch * 0.8`.
fn place_sound_levels(volume: f32, pitch: f32) -> (f32, f32) {
    ((volume + 1.0) / 2.0, pitch * 0.8)
}

/// A runtime face as the game's `BlockFace`.
const fn block_face(face: Face) -> BlockFace {
    match face {
        Face::Down => BlockFace::Down,
        Face::Up => BlockFace::Up,
        Face::North => BlockFace::North,
        Face::South => BlockFace::South,
        Face::West => BlockFace::West,
        Face::East => BlockFace::East,
    }
}

/// Vanilla protocol direction ordinal (`Direction.get3DDataValue`).
const fn face_protocol_id(face: Face) -> i32 {
    match face {
        Face::Down => 0,
        Face::Up => 1,
        Face::North => 2,
        Face::South => 3,
        Face::West => 4,
        Face::East => 5,
    }
}

/// Sub-block hit coordinates on the clicked face of the support block.
const fn face_cursor(face: Face) -> [f32; 3] {
    match face {
        Face::Down => [0.5, 0.0, 0.5],
        Face::Up => [0.5, 1.0, 0.5],
        Face::North => [0.5, 0.5, 0.0],
        Face::South => [0.5, 0.5, 1.0],
        Face::West => [0.0, 0.5, 0.5],
        Face::East => [1.0, 0.5, 0.5],
    }
}

fn write_varint(buf: &mut Vec<u8>, value: i32) {
    let mut v = value as u32;
    loop {
        let mut byte = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            byte |= 0x80;
        }
        buf.push(byte);
        if v == 0 {
            break;
        }
    }
}

/// Encodes a vanilla 64-bit packed `BlockPos` (`BlockPos.asLong`).
fn pack_block_pos(pos: [i32; 3]) -> i64 {
    let x = i64::from(pos[0]) & 0x03FF_FFFF;
    let z = i64::from(pos[2]) & 0x03FF_FFFF;
    let y = i64::from(pos[1]) & 0x0FFF;
    (x << 38) | (z << 12) | y
}

/// Encodes a vanilla MC 26.3 `minecraft:use_item_on` serverbound play packet body.
pub fn encode_use_item_on(hand: Hand, support_pos: [i32; 3], face: Face, sequence: i32) -> Vec<u8> {
    let mut body = Vec::with_capacity(28);
    let hand_id = match hand {
        Hand::Main => 0,
        Hand::Off => 1,
    };
    write_varint(&mut body, hand_id);
    body.extend_from_slice(&pack_block_pos(support_pos).to_be_bytes());
    write_varint(&mut body, face_protocol_id(face));
    let [cx, cy, cz] = face_cursor(face);
    body.extend_from_slice(&cx.to_be_bytes());
    body.extend_from_slice(&cy.to_be_bytes());
    body.extend_from_slice(&cz.to_be_bytes());
    body.push(0); // inside = false
    body.push(0); // world_border = false
    write_varint(&mut body, sequence);
    body
}

/// Encodes a vanilla MC 26.3 `minecraft:swing` serverbound play packet body.
pub fn encode_swing(hand: Hand) -> Vec<u8> {
    let mut body = Vec::with_capacity(2);
    let hand_id = match hand {
        Hand::Main => 0,
        Hand::Off => 1,
    };
    write_varint(&mut body, hand_id);
    body
}

fn is_liquid_name(name: &str) -> bool {
    matches!(
        name,
        "minecraft:water" | "minecraft:lava" | "minecraft:bubble_column"
    )
}

/// Block reads for the target search: works on both client and server levels.
struct GameWorld<'a> {
    host: &'a dyn Host,
    level: LevelRef,
}

impl World for GameWorld<'_> {
    fn block(&self, pos: [i32; 3]) -> Option<Block> {
        if !self.level.is_loaded(self.host, pos)
            || self.level.in_world_bounds(self.host, pos) != Some(true)
        {
            return None;
        }
        let state = self.level.block_state(self.host, pos)?;
        let states = self.host.block_states();
        let name = states.name(state.block()).ok()?.to_string();
        let replaceable = states.replaceable(state).unwrap_or(false);
        let liquid = self
            .level
            .fluid_state(self.host, pos)
            .map(|fluid| !fluid.is_empty())
            .unwrap_or_else(|| is_liquid_name(&name));
        Some(Block::new(name, replaceable, liquid))
    }
}

/// Client-side reach-around assist: computes the bridging target from the local player's eye ray
/// and sends a vanilla `minecraft:use_item_on` + `minecraft:swing` packet to the server.
///
/// Returns `true` when a placement packet was accepted by the server connection (caller should
/// cancel the raw air click). Returns `false` if not applicable or when not connected to a remote
/// server (e.g. singleplayer, where server-side handling or vanilla takes over).
pub fn on_client_use(host: &mut dyn ClientHost) -> bool {
    if host.is_paused() || !host.playing() {
        return false;
    }
    let ro: &dyn ClientHost = &*host;
    let Some(player) = ro.local_player() else {
        return false;
    };
    if player.is_spectator(ro) == Some(true) {
        return false;
    }
    let Some(level) = player.level(ro) else {
        return false;
    };
    let entity = player.entity();
    let Some(living) = ro.living(entity) else {
        return false;
    };

    // Pick the first hand holding a placeable non-torch block item.
    let mut chosen_hand = None;
    for hand in [Hand::Main, Hand::Off] {
        let Some(stack) = living.hand_item(ro, hand) else {
            continue;
        };
        let Some(block) = ro.item_block(stack.item()) else {
            continue;
        };
        if ro.block_states().name(block).is_ok_and(is_torch) {
            continue;
        }
        chosen_hand = Some(hand);
        break;
    }
    let Some(hand) = chosen_hand else {
        return false;
    };

    let Some(eye) = entity.eye_position(ro) else {
        return false;
    };
    let Some([yaw, pitch]) = entity.rotation(ro) else {
        return false;
    };
    let look = view_vector(yaw, pitch);
    let reach = living
        .attribute_value(ro, REACH_ATTRIBUTE)
        .unwrap_or(REACH_FALLBACK);
    let far = [
        eye[0] + look[0] * reach,
        eye[1] + look[1] * reach,
        eye[2] + look[2] * reach,
    ];
    let Some(hit) = level.clip(ro, eye, far, ClipBlock::Outline, ClipFluid::None) else {
        return false;
    };
    if !hit.miss {
        return false;
    }
    let Some([min, max]) = entity.bounding_box(ro) else {
        return false;
    };

    let view = View { eye, look, reach };
    let world = GameWorld { host: ro, level };
    let Some(assist) = assist_target(&world, &view, Aabb::new(min, max), &SETTINGS) else {
        return false;
    };

    let off = assist.face.opposite().offset();
    let support_pos = [
        assist.pos[0] + off[0],
        assist.pos[1] + off[1],
        assist.pos[2] + off[2],
    ];

    let Ok(use_id) = Identifier::parse("minecraft:use_item_on") else {
        return false;
    };
    let packet = ServerboundPlayPacket::new(
        use_id,
        encode_use_item_on(hand, support_pos, assist.face, 0),
    );
    if host.send_packet(packet).is_err() {
        return false;
    }
    if let Ok(swing_id) = Identifier::parse("minecraft:swing") {
        let _ = host.send_packet(ServerboundPlayPacket::new(swing_id, encode_swing(hand)));
    }
    true
}

/// The state the held item places: its block's default with the item's `minecraft:block_state`
/// component applied.
fn placement_state(host: &dyn Host, block: BlockKey, stack: &ItemStack) -> Option<BlockState> {
    let states = host.block_states();
    let default = BlockState::of(&states, block, &[]).ok()?;
    let properties: Vec<StateConstraint> = placement_constraints(
        stack
            .components()
            .and_then(|patch| patch.as_nbt().get(&BLOCK_STATE_COMPONENT.into())),
    )
    .into_iter()
    .map(|(name, value)| StateConstraint::new(name, value))
    .collect();
    if properties.is_empty() {
        return Some(default);
    }
    Some(BlockState::of(&states, block, &properties).unwrap_or(default))
}

/// The `minecraft:block_entity_data` compound of a stack, if it carries one.
fn block_entity_data(stack: &ItemStack) -> Option<&Tag> {
    stack
        .components()
        .and_then(|patch| patch.as_nbt().get(&BLOCK_ENTITY_DATA.into()))
}

const VANILLA_SPAWN_PROTECTION: i32 = 16;
const LEVEL_ADMINS: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
struct EditRights {
    may_build: bool,
    may_use_at: bool,
    border: Option<[f64; 4]>,
    dedicated: bool,
    op: bool,
    spawn_protection: i32,
    spawn: Option<[i32; 3]>,
    in_overworld: bool,
    obstructed: bool,
}

fn may_edit(pos: [i32; 3], rights: &EditRights) -> bool {
    rights.may_build
        && rights.may_use_at
        && !rights.obstructed
        && inside_border(pos, rights.border)
        && !spawn_protected(pos, rights)
}

fn inside_border(pos: [i32; 3], border: Option<[f64; 4]>) -> bool {
    let Some([min_x, min_z, max_x, max_z]) = border else {
        return true;
    };
    let x = f64::from(pos[0]);
    let z = f64::from(pos[2]);
    x >= min_x && x <= max_x && z >= min_z && z <= max_z
}

fn spawn_protected(pos: [i32; 3], rights: &EditRights) -> bool {
    if !rights.dedicated || rights.op || rights.spawn_protection <= 0 || !rights.in_overworld {
        return false;
    }
    let Some(spawn) = rights.spawn else {
        return false;
    };
    let radius = rights.spawn_protection.max(1);
    (pos[0] - spawn[0]).abs() <= radius && (pos[2] - spawn[2]).abs() <= radius
}

fn spawn_protection_from(properties: &str) -> i32 {
    properties
        .lines()
        .filter_map(|line| line.trim().split_once('='))
        .find(|(key, _)| key.trim() == "spawn-protection")
        .and_then(|(_, value)| value.trim().parse::<i32>().ok())
        .unwrap_or(VANILLA_SPAWN_PROTECTION)
}

const fn block_entity_data_allowed(can_use_game_master: bool) -> bool {
    can_use_game_master
}

fn edit_rights(
    host: &dyn ServerHost,
    player: mod_api::PlayerRef,
    level: LevelRef,
    stack: &ItemStack,
    face: BlockFace,
    pos: [i32; 3],
) -> EditRights {
    let dedicated = host.dist() == mod_api::Dist::DedicatedServer;
    let view: &dyn Host = host;
    let obstructed = obstructed(host, level, player, pos);
    EditRights {
        may_build: player.may_build(view).unwrap_or(false),
        may_use_at: player
            .may_use_item_at(view, pos, face, stack)
            .unwrap_or(false),
        border: level.world_border(view),
        dedicated,
        op: player.permission_level(view).unwrap_or(0) >= LEVEL_ADMINS,
        spawn_protection: if dedicated {
            spawn_protection_radius(host)
        } else {
            0
        },
        spawn: level.respawn_data(view).map(|data| data.pos),
        in_overworld: level
            .dimension()
            .id(view)
            .is_some_and(|id| id == "minecraft:overworld"),
        obstructed,
    }
}

/// World-space `[min, max]` AABB corners for the unit block cell at `pos`.
fn cell_bounds(pos: [i32; 3]) -> ([f64; 3], [f64; 3]) {
    let min = [f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2])];
    let max = [min[0] + 1.0, min[1] + 1.0, min[2] + 1.0];
    (min, max)
}

fn obstructed(
    host: &dyn ServerHost,
    level: LevelRef,
    player: mod_api::PlayerRef,
    pos: [i32; 3],
) -> bool {
    let (min, max) = cell_bounds(pos);
    let Some(entities) = level.entities_in(host, min, max) else {
        return false;
    };
    let placer = player.entity();
    entities.into_iter().any(|entity| {
        entity != placer && entity.is_passenger_of_same_vehicle(host, placer) != Some(true)
    })
}

fn spawn_protection_radius(host: &dyn ServerHost) -> i32 {
    let Some(root) = host
        .world_dir()
        .and_then(|dir| dir.parent().map(std::path::Path::to_path_buf))
    else {
        return VANILLA_SPAWN_PROTECTION;
    };
    match std::fs::read_to_string(root.join("server.properties")) {
        Ok(text) => spawn_protection_from(&text),
        Err(_) => VANILLA_SPAWN_PROTECTION,
    }
}

/// Server-side fallback for singleplayer integrated server when `right_click_item` fires there.
pub fn on_right_click(
    host: &mut dyn ServerHost,
    click: &ItemClick<'_>,
) -> Option<InteractionResult> {
    let stack = click.stack;
    let player = host.player(click.player)?;
    if player.is_spectator(host) == Some(true) {
        return None;
    }
    let level = player.level(host)?;
    let entity = player.entity();
    let eye = entity.eye_position(host)?;
    let [yaw, pitch] = entity.rotation(host)?;
    let look = view_vector(yaw, pitch);
    let reach = host
        .living(entity)
        .and_then(|living| living.attribute_value(host, REACH_ATTRIBUTE))
        .unwrap_or(REACH_FALLBACK);
    let far = [
        eye[0] + look[0] * reach,
        eye[1] + look[1] * reach,
        eye[2] + look[2] * reach,
    ];
    if !level
        .clip(host, eye, far, ClipBlock::Outline, ClipFluid::None)?
        .miss
    {
        return None;
    }
    let block = host.item_block(stack.item())?;
    if host.block_states().name(block).is_ok_and(is_torch) {
        return None;
    }
    let [min, max] = entity.bounding_box(host)?;
    let view = View { eye, look, reach };
    let assist = {
        let world = GameWorld {
            host: &*host,
            level,
        };
        assist_target(&world, &view, Aabb::new(min, max), &SETTINGS)
    }?;
    let pos = assist.pos;
    let state = placement_state(host, block, stack)?;
    let rights = edit_rights(host, player, level, stack, block_face(assist.face), pos);
    if !may_edit(pos, &rights) {
        return None;
    }
    if player.place_block(host, level, pos, state, true).is_err() {
        return None;
    }
    if let Some(sound) = host.block_states().sound(state) {
        let (volume, pitch) = place_sound_levels(sound.volume, sound.pitch);
        level.play_sound(
            host,
            sound.place.as_ref(),
            [
                f64::from(pos[0]) + 0.5,
                f64::from(pos[1]) + 0.5,
                f64::from(pos[2]) + 0.5,
            ],
            SoundSource::Blocks,
            volume,
            pitch,
        );
    }
    let may_use_game_master = player.can_use_game_master_blocks(host).unwrap_or(false);
    if block_entity_data_allowed(may_use_game_master)
        && host.block_states().has_block_entity(state) == Some(true)
        && let Some(Tag::Compound(data)) = block_entity_data(stack)
        && let Some(entity) = host.block_entity(level, pos)
    {
        let _ = entity.merge_data(host, data.clone());
    }
    let item_id = stack.item().id(host).to_string();
    player.award_stat(host, StatType::Used, &item_id, 1);
    let resource = ItemResource::of(stack);
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let _ = host.transaction(|host, tx| {
        hand.extract(host, tx, &resource, 1);
        Ok::<(), ()>(())
    });
    Some(InteractionResult::SuccessServer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(got: [f64; 3], want: [f64; 3]) -> bool {
        (0..3).all(|i| (got[i] - want[i]).abs() < 1e-9)
    }

    #[test]
    fn cell_bounds_span_the_unit_block_volume() {
        assert_eq!(
            cell_bounds([10, 64, -5]),
            ([10.0, 64.0, -5.0], [11.0, 65.0, -4.0])
        );
    }

    #[test]
    fn encodes_use_item_on_and_swing_packets() {
        let body = encode_use_item_on(Hand::Main, [1, 64, -1], Face::Up, 0);
        // 1 (hand) + 8 (pos) + 1 (face) + 12 (cursor) + 1 (inside) + 1 (border) + 1 (seq) = 25
        assert_eq!(body.len(), 25);
        assert_eq!(body[0], 0); // Main hand
        assert_eq!(body[9], 1); // Face::Up
        assert_eq!(body[22], 0); // inside = false
        assert_eq!(body[23], 0); // world_border = false
        assert_eq!(body[24], 0); // sequence = 0

        assert_eq!(encode_swing(Hand::Main), vec![0]);
        assert_eq!(encode_swing(Hand::Off), vec![1]);
    }

    #[test]
    fn view_vector_faces_south_at_zero_angles() {
        assert!(near(view_vector(0.0, 0.0), [0.0, 0.0, 1.0]));
    }

    #[test]
    fn view_vector_turns_with_yaw_and_pitch() {
        assert!(near(view_vector(90.0, 0.0), [-1.0, 0.0, 0.0]));
        assert!(near(view_vector(0.0, 90.0), [0.0, -1.0, 0.0]));
    }

    #[test]
    fn place_sound_levels_are_vanillas_volume_and_pitch() {
        assert_eq!(place_sound_levels(1.0, 1.0), (1.0, 0.8));
        assert_eq!(place_sound_levels(0.0, 0.5), (0.5, 0.4));
    }

    #[test]
    fn only_a_game_master_may_apply_a_stacks_block_entity_data() {
        assert!(!block_entity_data_allowed(false));
        assert!(block_entity_data_allowed(true));
    }
}
