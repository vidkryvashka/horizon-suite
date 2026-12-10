//! Horizon Suite — unified client-side native utility and render mod for Horizon 26.3 (`f1bb66f`).
//!
//! Combines:
//! - **Freecam** (`freecam`): detached flying camera with mouse-wheel speed & noclip.
//! - **AutoFish** (`autofish`): automatic bite detection, reeling, recasting, and rod protection.
//! - **X-Ray** (`xray`): chunk-mesher block filtering with live category toggles.
//! - **Bridging** (`bridging`): client-side reach-around block placement (multiplayer & singleplayer).
//! - **Gamma** (`render`): configurable render-only fullbright (coordinated with X-Ray).
//! - **NoFog** (`render`): configurable fog removal per fog type (atmospheric, water, lava, snow).
//! - **Player ESP** (`render`): 3D wireframe boxes, translucent fills, crosshair tracers, and
//!   optional forced name tags with configurable colors, range, thickness, and depth mode.

mod autofish;
mod bridging;
mod freecam;
mod render;
mod xray;

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use autofish::{
    Action as FishAction, BobberSnapshot, Controller as FishController,
    DEFAULT_MIN_DURABILITY, DEFAULT_RECAST_DELAY, DEFAULT_REEL_DELAY, MAX_DURABILITY_LIMIT,
    MAX_RECAST_DELAY, MAX_REEL_DELAY, MIN_DURABILITY_LIMIT, MIN_RECAST_DELAY, MIN_REEL_DELAY,
    RodInfo, Settings as FishSettings, SoundCue, TickInput as FishTickInput, classify_sound,
};
use mod_api::{
    self, BlockPart, BlockRenderVisibilityEvent, CameraPoseEvent, CameraType,
    ClientDisconnectingEvent, ClientHost, ClientLevelUnloadEvent, ClientTickPostEvent, Flow,
    FogType, Hand, Hooks, HostSide, InputKeyEvent, InteractionAttempt, InteractionKey,
    InteractionKeyMappingTriggeredEvent, KeyAction, KeyRegistration, LoopContext,
    MouseScrollingEvent, MovementInputEvent, PlaySoundEvent, PlayerRef, Registrar,
    RegistrationContext, RenderFogEvent, RenderLevelStage, RenderLevelStageEvent,
    RenderNameTagEvent, RenderPlayerPreEvent, RightClickItemEvent, SettingSpec, Text, WorldDepth,
    WorldLine, WorldQuad,
};
use render::{
    ESP_DEFAULT_COLOR, ESP_DEFAULT_FILL_ALPHA, ESP_DEFAULT_LINE_WIDTH, ESP_DEFAULT_RANGE,
    ESP_DEFAULT_SNEAK_COLOR, ESP_FILL_ALPHA_STEP, ESP_LINE_WIDTH_STEP, ESP_MAX_FILL_ALPHA,
    ESP_MAX_LINE_WIDTH, ESP_MAX_RANGE, ESP_MIN_FILL_ALPHA, ESP_MIN_LINE_WIDTH, ESP_MIN_RANGE,
    ESP_RANGE_STEP, EspSettings, FogKind, GAMMA_DEFAULT_LEVEL, GAMMA_MAX, GAMMA_MIN, GAMMA_STEP,
    GammaController, GammaSettings, NOFOG_END, NOFOG_START, NoFogSettings, box_center, box_edges,
    box_faces, desired_gamma_boost, fallback_player_box, pack_argb, tracer_origin, within_range,
};
use xray::{Settings as XraySettings, should_hide};

pub use freecam::turn;

const ID: &str = "horizon_suite";

const KEY_FREECAM: &str = "freecam_toggle";
const KEY_AUTOFISH: &str = "autofish_toggle";
const KEY_XRAY: &str = "xray_toggle";
const KEY_BRIDGING: &str = "bridging_toggle";
const KEY_GAMMA: &str = "gamma_toggle";
const KEY_NOFOG: &str = "nofog_toggle";
const KEY_ESP: &str = "esp_toggle";

const MOVES: [&str; 7] = [
    "key.keyboard.w",
    "key.keyboard.s",
    "key.keyboard.a",
    "key.keyboard.d",
    "key.keyboard.space",
    "key.keyboard.left.shift",
    "key.keyboard.left.control",
];
const VIEWS: [CameraType; 3] = [
    CameraType::FirstPerson,
    CameraType::ThirdPersonBack,
    CameraType::ThirdPersonFront,
];

const FISHING_ROD_ID: &str = "minecraft:fishing_rod";
const FISHING_BOBBER_ID: &str = "minecraft:fishing_bobber";
const PLAYER_KIND_ID: &str = "minecraft:player";
const BOBBER_SCAN_RADIUS: f64 = 36.0;
const MAX_QUEUED_SOUNDS: usize = 32;

/// Broad vanilla block tags covering terrain, foliage, fluids, wood, stone, and surface blocks.
const XRAY_BLOCK_TAGS: &[&str] = &[
    "minecraft:mineable/pickaxe",
    "minecraft:mineable/shovel",
    "minecraft:mineable/axe",
    "minecraft:mineable/hoe",
    "minecraft:replaceable",
    "minecraft:base_stone_overworld",
    "minecraft:base_stone_nether",
    "minecraft:overworld_carver_replaceables",
    "minecraft:nether_carver_replaceables",
    "minecraft:dirt",
    "minecraft:sand",
    "minecraft:terracotta",
    "minecraft:ice",
    "minecraft:snow",
    "minecraft:leaves",
    "minecraft:logs",
    "minecraft:planks",
    "minecraft:wool",
    "minecraft:wool_carpets",
    "minecraft:flowers",
    "minecraft:saplings",
    "minecraft:corals",
    "minecraft:coral_blocks",
    "minecraft:wall_corals",
    "minecraft:impermeable",
    "minecraft:climbable",
    "minecraft:crops",
    "minecraft:cave_vines",
];

/// Vanilla blocks that may not belong to the tags above.
const XRAY_EXTRA_BLOCKS: &[&str] = &[
    "minecraft:bedrock",
    "minecraft:water",
    "minecraft:lava",
    "minecraft:kelp",
    "minecraft:kelp_plant",
    "minecraft:seagrass",
    "minecraft:tall_seagrass",
    "minecraft:bubble_column",
    "minecraft:glass",
    "minecraft:tinted_glass",
    "minecraft:glass_pane",
    "minecraft:cobweb",
    "minecraft:sugar_cane",
    "minecraft:cactus",
    "minecraft:lily_pad",
    "minecraft:brown_mushroom",
    "minecraft:red_mushroom",
    "minecraft:crimson_fungus",
    "minecraft:warped_fungus",
    "minecraft:crimson_roots",
    "minecraft:warped_roots",
    "minecraft:nether_sprouts",
    "minecraft:glowstone",
    "minecraft:sea_lantern",
    "minecraft:slime_block",
    "minecraft:honey_block",
    "minecraft:amethyst_cluster",
    "minecraft:small_amethyst_bud",
    "minecraft:medium_amethyst_bud",
    "minecraft:large_amethyst_bud",
    "minecraft:budding_amethyst",
    "minecraft:reinforced_deepslate",
    "minecraft:barrier",
];

struct SharedState {
    in_world: bool,
    xray: XraySettings,
    gamma_settings: GammaSettings,
    gamma_ctrl: GammaController,
    nofog: NoFogSettings,
    esp: EspSettings,
    seen_players: HashSet<u32>,
    fish: FishController,
    sounds: Vec<SoundCue>,
}

impl Default for SharedState {
    fn default() -> Self {
        Self {
            in_world: false,
            xray: XraySettings::default(),
            gamma_settings: GammaSettings::default(),
            gamma_ctrl: GammaController::default(),
            nofog: NoFogSettings::default(),
            esp: EspSettings::default(),
            seen_players: HashSet::new(),
            fish: FishController::default(),
            sounds: Vec::new(),
        }
    }
}

static STATE: OnceLock<Mutex<SharedState>> = OnceLock::new();
static BRIDGING_ENABLED: AtomicBool = AtomicBool::new(true);

fn state() -> &'static Mutex<SharedState> {
    STATE.get_or_init(|| Mutex::new(SharedState::default()))
}

/// Mixin entrypoint called from `src/mixins/fullbright.rs` after `Game::hold_fullbright`.
pub fn take_gamma_target(
    fullbright_held: bool,
    settings_gamma: f32,
    renderer_gamma: Option<f32>,
) -> Option<f32> {
    let mut guard = state().lock().ok()?;
    let target = desired_gamma_boost(
        guard.in_world,
        guard.gamma_settings,
        guard.xray.wants_fullbright(),
    );
    guard
        .gamma_ctrl
        .next_gamma(target, fullbright_held, settings_gamma, renderer_gamma)
}

#[derive(Clone, Copy, Default)]
struct XrayPart;

#[mod_api::horizon_part]
impl BlockPart for XrayPart {
    fn block_render_visibility(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockRenderVisibilityEvent,
    ) {
        let settings = state()
            .lock()
            .map(|g| g.xray)
            .unwrap_or_else(|_| read_xray_settings(host));
        if !settings.enabled {
            event.hidden = false;
            return;
        }
        let block_id = event.state.block().id(host);
        event.hidden = should_hide(&block_id, settings);
    }
}

#[derive(Default)]
struct Mod;

fn read_chat_feedback(host: &dyn ClientHost) -> bool {
    host.setting_bool("chat_feedback").unwrap_or(true)
}

fn read_freecam_settings(host: &dyn ClientHost) -> freecam::Settings {
    freecam::Settings::new(
        host.setting_bool("freecam.noclip").unwrap_or(true),
        host.setting_f64("freecam.speed")
            .unwrap_or(freecam::DEFAULT_SPEED),
    )
}

fn read_autofish_settings(host: &dyn ClientHost, chat_feedback: bool) -> FishSettings {
    FishSettings {
        enabled: host.setting_bool("autofish.enabled").unwrap_or(true),
        recast: host.setting_bool("autofish.recast").unwrap_or(true),
        reel_delay: FishSettings::clamp_ticks(
            host.setting_f64("autofish.reel_delay")
                .unwrap_or(DEFAULT_REEL_DELAY),
            MIN_REEL_DELAY,
            MAX_REEL_DELAY,
            DEFAULT_REEL_DELAY,
        ),
        recast_delay: FishSettings::clamp_ticks(
            host.setting_f64("autofish.recast_delay")
                .unwrap_or(DEFAULT_RECAST_DELAY),
            MIN_RECAST_DELAY,
            MAX_RECAST_DELAY,
            DEFAULT_RECAST_DELAY,
        ),
        protect_rod: host.setting_bool("autofish.protect_rod").unwrap_or(true),
        min_durability: FishSettings::clamp_ticks(
            host.setting_f64("autofish.min_durability")
                .unwrap_or(DEFAULT_MIN_DURABILITY),
            MIN_DURABILITY_LIMIT,
            MAX_DURABILITY_LIMIT,
            DEFAULT_MIN_DURABILITY,
        ),
        detect_motion: host.setting_bool("autofish.detect_motion").unwrap_or(true),
        chat_feedback,
    }
}

fn read_xray_settings(host: &dyn ClientHost) -> XraySettings {
    XraySettings {
        enabled: host.setting_bool("xray.enabled").unwrap_or(false),
        fullbright: host.setting_bool("xray.fullbright").unwrap_or(true),
        show_valuable_ores: host.setting_bool("xray.valuable_ores").unwrap_or(true),
        show_common_ores: host.setting_bool("xray.common_ores").unwrap_or(true),
        show_spawners: host.setting_bool("xray.spawners").unwrap_or(true),
        show_containers: host.setting_bool("xray.containers").unwrap_or(true),
        show_portals: host.setting_bool("xray.portals").unwrap_or(true),
        show_fluids: host.setting_bool("xray.fluids").unwrap_or(false),
        show_redstone: host.setting_bool("xray.redstone").unwrap_or(false),
        show_structures: host.setting_bool("xray.structures").unwrap_or(false),
    }
}

fn read_gamma_settings(host: &dyn ClientHost) -> GammaSettings {
    GammaSettings {
        enabled: host.setting_bool("gamma.enabled").unwrap_or(false),
        level: GammaSettings::clamp_level(
            host.setting_f64("gamma.level")
                .unwrap_or(GAMMA_DEFAULT_LEVEL),
        ),
    }
}

fn read_nofog_settings(host: &dyn ClientHost) -> NoFogSettings {
    NoFogSettings {
        enabled: host.setting_bool("nofog.enabled").unwrap_or(false),
        atmospheric: host.setting_bool("nofog.atmospheric").unwrap_or(true),
        water: host.setting_bool("nofog.water").unwrap_or(true),
        lava: host.setting_bool("nofog.lava").unwrap_or(true),
        powder_snow: host.setting_bool("nofog.powder_snow").unwrap_or(true),
    }
}

fn read_esp_settings(host: &dyn ClientHost) -> EspSettings {
    EspSettings {
        enabled: host.setting_bool("esp.enabled").unwrap_or(false),
        show_box: host.setting_bool("esp.box").unwrap_or(true),
        show_fill: host.setting_bool("esp.fill").unwrap_or(true),
        show_tracers: host.setting_bool("esp.tracers").unwrap_or(false),
        through_walls: host.setting_bool("esp.through_walls").unwrap_or(true),
        force_nametags: host.setting_bool("esp.nametags").unwrap_or(true),
        show_self: host.setting_bool("esp.show_self").unwrap_or(false),
        range: EspSettings::clamp_range(host.setting_f64("esp.range").unwrap_or(ESP_DEFAULT_RANGE)),
        line_width: EspSettings::clamp_line_width(
            host.setting_f64("esp.line_width")
                .unwrap_or(ESP_DEFAULT_LINE_WIDTH),
        ),
        fill_alpha: EspSettings::clamp_fill_alpha(
            host.setting_f64("esp.fill_alpha")
                .unwrap_or(ESP_DEFAULT_FILL_ALPHA),
        ),
        color: host.setting_color("esp.color").unwrap_or(ESP_DEFAULT_COLOR),
        sneak_color: host
            .setting_color("esp.sneak_color")
            .unwrap_or(ESP_DEFAULT_SNEAK_COLOR),
    }
}

fn notify(host: &mut dyn ClientHost, enabled: bool, message: &str) {
    if enabled {
        let _ = host.chat_line(Text::literal(message));
    }
}

fn enter_freecam(host: &mut dyn ClientHost) {
    let Some(camera) = host.camera() else { return };
    let view = VIEWS
        .iter()
        .position(|v| *v == host.camera_type())
        .unwrap_or(0) as u8;
    freecam::set_settings(read_freecam_settings(host));
    freecam::start(camera.position, camera.yaw, camera.pitch, view);
    host.set_camera_type(CameraType::ThirdPersonBack);
}

fn exit_freecam(host: &mut dyn ClientHost) {
    if let Some(view) = freecam::stop() {
        host.set_camera_type(VIEWS[usize::from(view).min(VIEWS.len() - 1)]);
    }
}

fn held_fishing_rod(host: &dyn ClientHost, player: PlayerRef) -> Option<RodInfo> {
    let living = host.living(player.entity())?;
    for hand in [Hand::Main, Hand::Off] {
        let Some(stack) = living.hand_item(host, hand) else {
            continue;
        };
        let item_key = stack.item();
        if item_key.id(host) == FISHING_ROD_ID {
            let remaining = host
                .max_damage(item_key)
                .filter(|&max| max > 0)
                .map(|max| max.saturating_sub(stack.damage()));
            return Some(RodInfo {
                remaining_durability: remaining,
            });
        }
    }
    None
}

fn is_bobber_entity(host: &dyn ClientHost, entity: mod_api::EntityRef) -> bool {
    if entity
        .kind(host)
        .is_some_and(|kind| kind.id(host) == FISHING_BOBBER_ID)
    {
        return true;
    }
    entity.name(host).is_some_and(|name| {
        name.eq_ignore_ascii_case("fishing bobber") || name == FISHING_BOBBER_ID
    })
}

fn scan_bobbers(host: &dyn ClientHost, player: PlayerRef, center: [f64; 3]) -> Vec<BobberSnapshot> {
    let Some(level) = player.level(host) else {
        return Vec::new();
    };
    let min = [
        center[0] - BOBBER_SCAN_RADIUS,
        center[1] - BOBBER_SCAN_RADIUS,
        center[2] - BOBBER_SCAN_RADIUS,
    ];
    let max = [
        center[0] + BOBBER_SCAN_RADIUS,
        center[1] + BOBBER_SCAN_RADIUS,
        center[2] + BOBBER_SCAN_RADIUS,
    ];
    let Some(entities) = level.entities_in(host, min, max) else {
        return Vec::new();
    };
    let mut bobbers = Vec::new();
    for entity in entities {
        if !is_bobber_entity(host, entity) {
            continue;
        }
        let Some(pos) = entity.position(host) else {
            continue;
        };
        let vel = entity.velocity(host).unwrap_or([0.0; 3]);
        bobbers.push(BobberSnapshot {
            id: entity.id(),
            pos,
            vel,
        });
    }
    bobbers
}

fn reset_world_state() {
    let _ = freecam::stop();
    if let Ok(mut guard) = state().lock() {
        guard.in_world = false;
        guard.seen_players.clear();
        guard.fish.reset();
        guard.sounds.clear();
    }
}

fn map_fog_kind(fog_type: FogType) -> FogKind {
    match fog_type {
        FogType::Atmospheric => FogKind::Atmospheric,
        FogType::Water => FogKind::Water,
        FogType::Lava => FogKind::Lava,
        FogType::PowderSnow => FogKind::PowderSnow,
    }
}

fn draw_player_esp(
    host: &dyn ClientHost,
    event: &mut RenderLevelStageEvent<'_>,
    esp: EspSettings,
    seen_players: &HashSet<u32>,
) {
    if !esp.enabled || (!esp.show_box && !esp.show_fill && !esp.show_tracers) {
        return;
    }
    let Some(local_player) = host.local_player() else {
        return;
    };
    let Some(level) = local_player.level(host) else {
        return;
    };
    let local_entity = local_player.entity();
    let cam_pos = event.view.camera;

    let mut tab_names = HashSet::new();
    let mut tab_player_ids = HashSet::new();
    if let Some(tab) = host.client_session().client_tab_list() {
        for entry in tab.entries {
            tab_names.insert(entry.name);
            if let Some(p) = host.player(entry.uuid) {
                tab_player_ids.insert(p.entity().id());
            }
        }
    }

    let r = esp.range;
    let scan_min = [cam_pos[0] - r, cam_pos[1] - r, cam_pos[2] - r];
    let scan_max = [cam_pos[0] + r, cam_pos[1] + r, cam_pos[2] + r];
    let Some(entities) = level.entities_in(host, scan_min, scan_max) else {
        return;
    };

    let depth = if esp.through_walls {
        WorldDepth::ThroughWalls
    } else {
        WorldDepth::Tested
    };

    let tracer_from = if esp.show_tracers {
        host.camera()
            .map(|c| tracer_origin(cam_pos, c.yaw, c.pitch))
    } else {
        None
    };

    let usage = event.draw.usage();
    let mut line_budget = usage.line_capacity.saturating_sub(usage.lines) as usize;
    let mut quad_budget = usage.quad_capacity.saturating_sub(usage.quads) as usize;

    let mut lines: Vec<WorldLine> = Vec::new();
    let mut quads: Vec<WorldQuad> = Vec::new();
    let mut drawn_ids: HashSet<u32> = HashSet::new();

    for entity in entities {
        let eid = entity.id();
        if !drawn_ids.insert(eid) {
            continue;
        }
        let is_local = entity == local_entity;
        if is_local && !esp.show_self {
            continue;
        }
        let is_player = is_local
            || tab_player_ids.contains(&eid)
            || seen_players.contains(&eid)
            || entity
                .kind(host)
                .is_some_and(|k| k.id(host) == PLAYER_KIND_ID)
            || entity
                .name(host)
                .is_some_and(|name| tab_names.contains(&name));
        if !is_player {
            continue;
        }

        let Some([bmin, bmax]) = entity
            .bounding_box(host)
            .or_else(|| entity.position(host).map(fallback_player_box))
        else {
            continue;
        };

        let center = box_center(bmin, bmax);
        if !within_range(cam_pos, center, r) {
            continue;
        }

        let sneaking = entity.is_shift_key_down(host) == Some(true);
        let rgb = esp.rgb_for_player(sneaking);

        if esp.show_fill && esp.fill_alpha > 0.0 && quad_budget >= 6 {
            let fill_color = pack_argb(rgb, esp.fill_alpha);
            for corners in box_faces(bmin, bmax) {
                quads.push(WorldQuad::new(corners, fill_color, depth));
            }
            quad_budget -= 6;
        }

        if esp.show_box && line_budget >= 12 {
            let edge_color = pack_argb(rgb, 1.0);
            for (from, to) in box_edges(bmin, bmax) {
                lines.push(WorldLine::new(from, to, edge_color, esp.line_width, depth));
            }
            line_budget -= 12;
        }

        if let Some(origin) = tracer_from
            && !is_local
            && line_budget >= 1
        {
            let tracer_color = pack_argb(rgb, 0.9);
            lines.push(WorldLine::new(
                origin,
                center,
                tracer_color,
                esp.line_width,
                depth,
            ));
            line_budget -= 1;
        }
    }

    if !quads.is_empty() {
        let _ = event.draw.quads(&quads);
    }
    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let keys = [
            KeyRegistration::new(KEY_FREECAM, "key.keyboard.u")
                .label("key.horizon_suite.freecam_toggle"),
            KeyRegistration::new(KEY_AUTOFISH, "key.keyboard.k")
                .label("key.horizon_suite.autofish_toggle"),
            KeyRegistration::new(KEY_XRAY, "key.keyboard.x")
                .label("key.horizon_suite.xray_toggle"),
            KeyRegistration::new(KEY_BRIDGING, "key.keyboard.b")
                .label("key.horizon_suite.bridging_toggle"),
            KeyRegistration::new(KEY_GAMMA, "key.keyboard.g")
                .label("key.horizon_suite.gamma_toggle"),
            KeyRegistration::new(KEY_NOFOG, "key.keyboard.n")
                .label("key.horizon_suite.nofog_toggle"),
            KeyRegistration::new(KEY_ESP, "key.keyboard.j")
                .label("key.horizon_suite.esp_toggle"),
        ];
        for key in keys {
            r.register_key_mapping(key);
        }

        let specs = [
            // General
            SettingSpec::toggle("chat_feedback", "horizon_suite.setting.chat_feedback", true),
            // Freecam
            SettingSpec::toggle("freecam.noclip", "horizon_suite.setting.freecam.noclip", true),
            SettingSpec::range(
                "freecam.speed",
                "horizon_suite.setting.freecam.speed",
                freecam::MIN_SPEED,
                freecam::MAX_SPEED,
                freecam::SPEED_STEP,
                freecam::DEFAULT_SPEED,
            ),
            // AutoFish
            SettingSpec::toggle(
                "autofish.enabled",
                "horizon_suite.setting.autofish.enabled",
                true,
            ),
            SettingSpec::toggle(
                "autofish.recast",
                "horizon_suite.setting.autofish.recast",
                true,
            ),
            SettingSpec::range(
                "autofish.reel_delay",
                "horizon_suite.setting.autofish.reel_delay",
                MIN_REEL_DELAY,
                MAX_REEL_DELAY,
                1.0,
                DEFAULT_REEL_DELAY,
            ),
            SettingSpec::range(
                "autofish.recast_delay",
                "horizon_suite.setting.autofish.recast_delay",
                MIN_RECAST_DELAY,
                MAX_RECAST_DELAY,
                1.0,
                DEFAULT_RECAST_DELAY,
            ),
            SettingSpec::toggle(
                "autofish.protect_rod",
                "horizon_suite.setting.autofish.protect_rod",
                true,
            ),
            SettingSpec::range(
                "autofish.min_durability",
                "horizon_suite.setting.autofish.min_durability",
                MIN_DURABILITY_LIMIT,
                MAX_DURABILITY_LIMIT,
                1.0,
                DEFAULT_MIN_DURABILITY,
            ),
            SettingSpec::toggle(
                "autofish.detect_motion",
                "horizon_suite.setting.autofish.detect_motion",
                true,
            ),
            // X-Ray
            SettingSpec::toggle("xray.enabled", "horizon_suite.setting.xray.enabled", false),
            SettingSpec::toggle(
                "xray.fullbright",
                "horizon_suite.setting.xray.fullbright",
                true,
            ),
            SettingSpec::toggle(
                "xray.valuable_ores",
                "horizon_suite.setting.xray.valuable_ores",
                true,
            ),
            SettingSpec::toggle(
                "xray.common_ores",
                "horizon_suite.setting.xray.common_ores",
                true,
            ),
            SettingSpec::toggle(
                "xray.spawners",
                "horizon_suite.setting.xray.spawners",
                true,
            ),
            SettingSpec::toggle(
                "xray.containers",
                "horizon_suite.setting.xray.containers",
                true,
            ),
            SettingSpec::toggle(
                "xray.portals",
                "horizon_suite.setting.xray.portals",
                true,
            ),
            SettingSpec::toggle(
                "xray.fluids",
                "horizon_suite.setting.xray.fluids",
                false,
            ),
            SettingSpec::toggle(
                "xray.redstone",
                "horizon_suite.setting.xray.redstone",
                false,
            ),
            SettingSpec::toggle(
                "xray.structures",
                "horizon_suite.setting.xray.structures",
                false,
            ),
            // Bridging
            SettingSpec::toggle(
                "bridging.enabled",
                "horizon_suite.setting.bridging.enabled",
                true,
            ),
            // Gamma
            SettingSpec::toggle(
                "gamma.enabled",
                "horizon_suite.setting.gamma.enabled",
                false,
            ),
            SettingSpec::range(
                "gamma.level",
                "horizon_suite.setting.gamma.level",
                GAMMA_MIN,
                GAMMA_MAX,
                GAMMA_STEP,
                GAMMA_DEFAULT_LEVEL,
            ),
            // NoFog
            SettingSpec::toggle(
                "nofog.enabled",
                "horizon_suite.setting.nofog.enabled",
                false,
            ),
            SettingSpec::toggle(
                "nofog.atmospheric",
                "horizon_suite.setting.nofog.atmospheric",
                true,
            ),
            SettingSpec::toggle("nofog.water", "horizon_suite.setting.nofog.water", true),
            SettingSpec::toggle("nofog.lava", "horizon_suite.setting.nofog.lava", true),
            SettingSpec::toggle(
                "nofog.powder_snow",
                "horizon_suite.setting.nofog.powder_snow",
                true,
            ),
            // Player ESP
            SettingSpec::toggle("esp.enabled", "horizon_suite.setting.esp.enabled", false),
            SettingSpec::toggle("esp.box", "horizon_suite.setting.esp.box", true),
            SettingSpec::toggle("esp.fill", "horizon_suite.setting.esp.fill", true),
            SettingSpec::toggle("esp.tracers", "horizon_suite.setting.esp.tracers", false),
            SettingSpec::toggle(
                "esp.through_walls",
                "horizon_suite.setting.esp.through_walls",
                true,
            ),
            SettingSpec::toggle("esp.nametags", "horizon_suite.setting.esp.nametags", true),
            SettingSpec::toggle(
                "esp.show_self",
                "horizon_suite.setting.esp.show_self",
                false,
            ),
            SettingSpec::range(
                "esp.range",
                "horizon_suite.setting.esp.range",
                ESP_MIN_RANGE,
                ESP_MAX_RANGE,
                ESP_RANGE_STEP,
                ESP_DEFAULT_RANGE,
            ),
            SettingSpec::range(
                "esp.line_width",
                "horizon_suite.setting.esp.line_width",
                ESP_MIN_LINE_WIDTH,
                ESP_MAX_LINE_WIDTH,
                ESP_LINE_WIDTH_STEP,
                ESP_DEFAULT_LINE_WIDTH,
            ),
            SettingSpec::range(
                "esp.fill_alpha",
                "horizon_suite.setting.esp.fill_alpha",
                ESP_MIN_FILL_ALPHA,
                ESP_MAX_FILL_ALPHA,
                ESP_FILL_ALPHA_STEP,
                ESP_DEFAULT_FILL_ALPHA,
            ),
            SettingSpec::color(
                "esp.color",
                "horizon_suite.setting.esp.color",
                ESP_DEFAULT_COLOR,
            ),
            SettingSpec::color(
                "esp.sneak_color",
                "horizon_suite.setting.esp.sneak_color",
                ESP_DEFAULT_SNEAK_COLOR,
            ),
        ];

        for spec in specs {
            if let Err(error) = r.register_setting(spec) {
                eprintln!("[{ID}] setting refused: {error:?}");
            }
        }

        for tag in XRAY_BLOCK_TAGS {
            r.block_part_tag(tag, XrayPart);
        }
        for block_id in XRAY_EXTRA_BLOCKS {
            let key = r.block_key(block_id);
            r.block_part(key, XrayPart);
        }
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        if !BRIDGING_ENABLED.load(Ordering::Relaxed) {
            return Flow::Continue;
        }
        let Some(result) = bridging::support::on_right_click(host, event.click) else {
            return Flow::Continue;
        };
        *event.cancellation_result = result;
        Flow::Cancel
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        let pressed = match event.action {
            KeyAction::Press => true,
            KeyAction::Release => false,
            _ => return,
        };
        if freecam::active()
            && let Some(input) = MOVES.iter().position(|m| *m == event.key)
            && (!pressed || host.playing())
        {
            freecam::hold(input, pressed);
        }
    }

    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        if freecam::active() {
            event.forward = 0.0;
            event.strafe = 0.0;
            event.jump = false;
            event.sneak = false;
            event.forward_key = false;
            event.backward_key = false;
            event.left_key = false;
            event.right_key = false;
            event.sprint = false;
        }
    }

    fn camera_pose(&self, _: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        if let Some((at, yaw, pitch)) = freecam::view(event.partial) {
            *event.position = at;
            event.yaw = yaw;
            event.pitch = pitch;
        }
    }

    fn mouse_scrolling(&self, host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) -> Flow {
        let steps = event.accumulated[1];
        if steps == 0 {
            return Flow::Continue;
        }
        match freecam::wheel(steps as f32) {
            Some(changed) => {
                host.set_setting(ID, "freecam.speed", &changed.speed.to_string());
                Flow::Cancel
            }
            None => Flow::Continue,
        }
    }

    fn play_sound(&self, _: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        if !event.starting {
            return;
        }
        let Some(kind) = classify_sound(&event.original.identifier) else {
            return;
        };
        if let Ok(mut guard) = state().lock()
            && guard.sounds.len() < MAX_QUEUED_SOUNDS
        {
            guard.sounds.push(SoundCue {
                kind,
                pos: event.original.position,
            });
        }
    }

    fn interaction_key_mapping_triggered(
        &self,
        host: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        if event.cancelled || event.key != InteractionKey::Use {
            return Flow::Continue;
        }

        // Client-side bridging assist (works on multiplayer servers without a server mod).
        if BRIDGING_ENABLED.load(Ordering::Relaxed)
            && matches!(event.attempt, InteractionAttempt::Press | InteractionAttempt::Held)
            && bridging::support::on_client_use(host)
        {
            return Flow::Cancel;
        }

        if event.attempt != InteractionAttempt::Press {
            return Flow::Continue;
        }

        let ro: &dyn ClientHost = &*host;
        let Some(player) = ro.local_player() else {
            return Flow::Continue;
        };
        if player.is_spectator(ro).unwrap_or(false) {
            return Flow::Continue;
        }
        if held_fishing_rod(ro, player).is_none() {
            return Flow::Continue;
        }
        let player_pos = player.entity().position(ro).unwrap_or([0.0; 3]);
        let bobbers = scan_bobbers(ro, player, player_pos);
        if let Ok(mut guard) = state().lock() {
            guard.fish.on_manual_use(true, &bobbers);
        }
        Flow::Continue
    }

    fn render_fog(&self, host: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        let nofog = state()
            .lock()
            .map(|g| g.nofog)
            .unwrap_or_else(|_| read_nofog_settings(host));
        if nofog.clears(map_fog_kind(event.fog_type)) {
            event.fog.environmental_start = NOFOG_START;
            event.fog.environmental_end = NOFOG_END;
            event.fog.render_distance_start = NOFOG_START;
            event.fog.render_distance_end = NOFOG_END;
            event.fog.sky_end = NOFOG_END;
            event.fog.cloud_end = NOFOG_END;
        }
    }

    fn render_player_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut RenderPlayerPreEvent<'_>,
    ) -> Flow {
        if !event.who.local
            && let Ok(mut guard) = state().lock()
        {
            guard.seen_players.insert(event.player.id);
        }
        Flow::Continue
    }

    fn render_name_tag(&self, host: &dyn ClientHost, event: &mut RenderNameTagEvent<'_>) {
        let (esp, is_seen) = state()
            .lock()
            .map(|g| (g.esp, g.seen_players.contains(&event.entity_id)))
            .unwrap_or_else(|_| (read_esp_settings(host), false));
        if esp.enabled && esp.force_nametags && (event.kind == PLAYER_KIND_ID || is_seen) {
            event.visible = true;
        }
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage != RenderLevelStage::AfterLevel {
            return;
        }
        let (esp, seen_players) = match state().lock() {
            Ok(g) => (g.esp, g.seen_players.clone()),
            Err(_) => (read_esp_settings(host), HashSet::new()),
        };
        draw_player_esp(host, event, esp, &seen_players);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let chat_feedback = read_chat_feedback(&*host);
        let mut fish_settings = read_autofish_settings(&*host, chat_feedback);
        let mut xray_settings = read_xray_settings(&*host);
        let mut bridging_enabled = host.setting_bool("bridging.enabled").unwrap_or(true);
        let mut gamma_settings = read_gamma_settings(&*host);
        let mut nofog_settings = read_nofog_settings(&*host);
        let mut esp_settings = read_esp_settings(&*host);

        // 1. Handle toggle hotkeys
        while host.consume_click(ID, KEY_FREECAM) {
            if freecam::active() {
                exit_freecam(host);
                notify(host, chat_feedback, "[Suite] Freecam: OFF");
            } else {
                enter_freecam(host);
                if freecam::active() {
                    notify(host, chat_feedback, "[Suite] Freecam: ON");
                }
            }
        }

        while host.consume_click(ID, KEY_AUTOFISH) {
            fish_settings.enabled = !fish_settings.enabled;
            host.set_setting(
                ID,
                "autofish.enabled",
                if fish_settings.enabled { "true" } else { "false" },
            );
            notify(
                host,
                chat_feedback,
                if fish_settings.enabled {
                    "[Suite] AutoFish: ON"
                } else {
                    "[Suite] AutoFish: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_XRAY) {
            xray_settings.enabled = !xray_settings.enabled;
            host.set_setting(
                ID,
                "xray.enabled",
                if xray_settings.enabled { "true" } else { "false" },
            );
            notify(
                host,
                chat_feedback,
                if xray_settings.enabled {
                    "[Suite] X-Ray: ON"
                } else {
                    "[Suite] X-Ray: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_BRIDGING) {
            bridging_enabled = !bridging_enabled;
            host.set_setting(
                ID,
                "bridging.enabled",
                if bridging_enabled { "true" } else { "false" },
            );
            notify(
                host,
                chat_feedback,
                if bridging_enabled {
                    "[Suite] Bridging: ON"
                } else {
                    "[Suite] Bridging: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_GAMMA) {
            gamma_settings.enabled = !gamma_settings.enabled;
            host.set_setting(
                ID,
                "gamma.enabled",
                if gamma_settings.enabled { "true" } else { "false" },
            );
            let msg = if gamma_settings.enabled {
                format!("[Suite] Gamma: ON ({:.0}%)", gamma_settings.level * 100.0)
            } else {
                "[Suite] Gamma: OFF".to_owned()
            };
            notify(host, chat_feedback, &msg);
        }

        while host.consume_click(ID, KEY_NOFOG) {
            nofog_settings.enabled = !nofog_settings.enabled;
            host.set_setting(
                ID,
                "nofog.enabled",
                if nofog_settings.enabled { "true" } else { "false" },
            );
            notify(
                host,
                chat_feedback,
                if nofog_settings.enabled {
                    "[Suite] NoFog: ON"
                } else {
                    "[Suite] NoFog: OFF"
                },
            );
        }

        while host.consume_click(ID, KEY_ESP) {
            esp_settings.enabled = !esp_settings.enabled;
            host.set_setting(
                ID,
                "esp.enabled",
                if esp_settings.enabled { "true" } else { "false" },
            );
            notify(
                host,
                chat_feedback,
                if esp_settings.enabled {
                    "[Suite] Player ESP: ON"
                } else {
                    "[Suite] Player ESP: OFF"
                },
            );
        }

        BRIDGING_ENABLED.store(bridging_enabled, Ordering::Relaxed);

        // 2. Sync render & X-Ray settings, refreshing chunk visibility when needed
        let in_world = host.local_player().is_some();
        let needs_xray_refresh = if let Ok(mut guard) = state().lock() {
            let prev_xray = guard.xray;
            let was_in_world = guard.in_world;
            guard.in_world = in_world;
            guard.xray = xray_settings;
            guard.gamma_settings = gamma_settings;
            guard.nofog = nofog_settings;
            guard.esp = esp_settings;

            if !in_world {
                false
            } else if !was_in_world {
                xray_settings.enabled
            } else {
                prev_xray.visibility_changed(xray_settings)
            }
        } else {
            false
        };

        if needs_xray_refresh {
            host.refresh_render_visibility();
        }

        // 3. Drive Freecam tick
        if freecam::active() {
            if host.camera_entity().is_none() {
                exit_freecam(host);
            } else {
                host.set_camera_type(CameraType::ThirdPersonBack);
                let fc = read_freecam_settings(&*host);
                freecam::set_settings(fc);
                let ro: &dyn ClientHost = &*host;
                freecam::tick(|block| !fc.noclip && !ro.block_collision(block).is_empty());
            }
        }

        // 4. Drive AutoFish tick
        if host.is_paused() {
            return;
        }
        let ro: &dyn ClientHost = &*host;
        let Some(player) = ro.local_player() else {
            if let Ok(mut guard) = state().lock() {
                guard.fish.reset();
                guard.sounds.clear();
            }
            return;
        };
        if player.is_spectator(ro).unwrap_or(false) {
            if let Ok(mut guard) = state().lock() {
                guard.fish.reset();
                guard.sounds.clear();
            }
            return;
        }

        let rod = held_fishing_rod(ro, player);
        let player_pos = player.entity().position(ro).unwrap_or([0.0; 3]);
        let playing = ro.playing();
        let bobbers = if rod.is_some() {
            scan_bobbers(ro, player, player_pos)
        } else {
            Vec::new()
        };

        let action = if let Ok(mut guard) = state().lock() {
            let sounds = std::mem::take(&mut guard.sounds);
            guard.fish.tick(
                fish_settings,
                FishTickInput {
                    playing,
                    player_pos,
                    rod,
                    bobbers: &bobbers,
                    sounds: &sounds,
                },
            )
        } else {
            FishAction::None
        };

        match action {
            FishAction::None => {}
            FishAction::UseRod => {
                let _ = host.click_mapping("key.use");
            }
            FishAction::UseRodAndWarnLowDurability(rem) => {
                let _ = host.click_mapping("key.use");
                notify(
                    host,
                    chat_feedback,
                    &format!(
                        "[Suite] AutoFish stopped recasting: rod durability low ({rem} left)."
                    ),
                );
            }
            FishAction::WarnLowDurability(rem) => {
                notify(
                    host,
                    chat_feedback,
                    &format!(
                        "[Suite] AutoFish stopped recasting: rod durability low ({rem} left)."
                    ),
                );
            }
        }
    }

    fn client_disconnecting(&self, _: &dyn ClientHost, _: &mut ClientDisconnectingEvent) {
        reset_world_state();
    }

    fn client_level_unload(&self, _: &mut dyn ClientHost, _: &mut ClientLevelUnloadEvent<'_>) {
        reset_world_state();
    }
}
