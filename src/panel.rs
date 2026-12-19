//! In-game Souvenir ClickGUI (SalHack / Meteor-style draggable, collapsible category plates
//! with a dedicated Meteor-style module settings modal, Safe Mode trigger, and live keybind badges).
//! Pure layout, hit-testing, interaction, and rendering via [`PanelCanvas`] so it can be
//! thoroughly unit-tested without game state.

use crate::autoclicker::{
    AUTOCLICK_CPS_STEP, AUTOCLICK_MAX_CPS, AUTOCLICK_MIN_CPS,
};
use crate::autofish::{
    AFK_INTERVAL_STEP_SECS, MAX_AFK_INTERVAL_SECS, MAX_DURABILITY_LIMIT, MAX_RECAST_DELAY,
    MAX_REEL_DELAY, MIN_AFK_INTERVAL_SECS, MIN_DURABILITY_LIMIT, MIN_RECAST_DELAY, MIN_REEL_DELAY,
};
use crate::block_esp::{
    BLOCK_ESP_FILL_ALPHA_STEP, BLOCK_ESP_LINE_WIDTH_STEP, BLOCK_ESP_MAX_FILL_ALPHA,
    BLOCK_ESP_MAX_LINE_WIDTH, BLOCK_ESP_MAX_RANGE, BLOCK_ESP_MIN_FILL_ALPHA,
    BLOCK_ESP_MIN_LINE_WIDTH, BLOCK_ESP_MIN_RANGE, BLOCK_ESP_RANGE_STEP,
};
use crate::boatfly::{
    BOATFLY_GLIDE_STEP, BOATFLY_H_SPEED_STEP, BOATFLY_MAX_GLIDE, BOATFLY_MAX_H_SPEED,
    BOATFLY_MAX_V_SPEED, BOATFLY_MIN_GLIDE, BOATFLY_MIN_H_SPEED, BOATFLY_MIN_V_SPEED,
    BOATFLY_V_SPEED_STEP,
};
use crate::chunk_borders::{
    CHUNK_BORDERS_LINE_WIDTH_STEP, CHUNK_BORDERS_MAX_LINE_WIDTH, CHUNK_BORDERS_MAX_RADIUS,
    CHUNK_BORDERS_MIN_LINE_WIDTH, CHUNK_BORDERS_MIN_RADIUS,
};
use crate::config::{CONFIG_FILE_NAME, SuiteConfig};
use crate::elytra::{
    ELYTRA_LINE_WIDTH_STEP, ELYTRA_MAX_LINE_WIDTH, ELYTRA_MAX_RANGE, ELYTRA_MIN_LINE_WIDTH,
    ELYTRA_MIN_RANGE, ELYTRA_RANGE_STEP,
};
use crate::freecam;
use crate::keybinds::SuiteKeybinds;
use crate::mob_esp::{
    MOB_ESP_FILL_ALPHA_STEP, MOB_ESP_LINE_WIDTH_STEP, MOB_ESP_MAX_FILL_ALPHA,
    MOB_ESP_MAX_LINE_WIDTH, MOB_ESP_MAX_RANGE, MOB_ESP_MIN_FILL_ALPHA, MOB_ESP_MIN_LINE_WIDTH,
    MOB_ESP_MIN_RANGE, MOB_ESP_RANGE_STEP,
};
use crate::newchunks::{
    NEWCHUNKS_FILL_ALPHA_STEP, NEWCHUNKS_LINE_WIDTH_STEP, NEWCHUNKS_MAX_FILL_ALPHA,
    NEWCHUNKS_MAX_LINE_WIDTH, NEWCHUNKS_MAX_RANGE, NEWCHUNKS_MAX_Y, NEWCHUNKS_MIN_FILL_ALPHA,
    NEWCHUNKS_MIN_LINE_WIDTH, NEWCHUNKS_MIN_RANGE, NEWCHUNKS_MIN_Y, NEWCHUNKS_RANGE_STEP,
    NEWCHUNKS_Y_STEP,
};
use crate::render::{
    ESP_FILL_ALPHA_STEP, ESP_LINE_WIDTH_STEP, ESP_MAX_FILL_ALPHA, ESP_MAX_LINE_WIDTH,
    ESP_MAX_RANGE, ESP_MIN_FILL_ALPHA, ESP_MIN_LINE_WIDTH, ESP_MIN_RANGE, ESP_RANGE_STEP,
    GAMMA_MAX, GAMMA_MIN, GAMMA_STEP,
};
use crate::scaffold::{SCAFFOLD_MAX_DELAY, SCAFFOLD_MIN_DELAY};
use crate::timer::{TIMER_MAX_SPEED, TIMER_MIN_SPEED, TIMER_SPEED_STEP};
use crate::waypoints::{
    COORDS_BACKUP_FILE, MAX_LINE_WIDTH as WP_MAX_LINE_WIDTH,
    MAX_MAX_DISTANCE as WP_MAX_DISTANCE, MAX_WAYPOINT_NAME_LEN,
    MIN_LINE_WIDTH as WP_MIN_LINE_WIDTH, MIN_MAX_DISTANCE as WP_MIN_DISTANCE, PanelWaypointEntry,
    WAYPOINTS_FILE,
};
use crate::zoom::{ZOOM_FACTOR_STEP, ZOOM_MAX_FACTOR, ZOOM_MIN_FACTOR};

pub const SUITE_VERSION: &str = "1.9.0";

// Palette (ARGB) — Meteor / SalHack inspired dark glass with crisp category accents
const BACKDROP_DIM: u32 = 0x5200_0000;
const MODAL_DIM: u32 = 0x7A00_0000;
const TOPBAR_BG_TOP: u32 = 0xF014_1B27;
const TOPBAR_BG_BOT: u32 = 0xF00E_131D;
const PLATE_BG: u32 = 0xE60F_141E;
const PLATE_HEADER_TOP: u32 = 0xF518_2130;
const PLATE_HEADER_BOT: u32 = 0xF512_1926;
const PLATE_BORDER: u32 = 0xFF28_3548;
const PANEL_BG: u32 = 0xF210_151E;
const PANEL_BORDER: u32 = 0xFF30_4057;
const HEADER_BG_TOP: u32 = 0xFF17_2030;
const HEADER_BG_BOT: u32 = 0xFF12_1824;
const INPUT_BG: u32 = 0xFF0C_1018;
const FOOTER_BG: u32 = 0xEB0B_0F16;
const DIVIDER: u32 = 0xFF21_2C3E;

const ACCENT: u32 = 0xFF38_BDF8;
const ACCENT_SOFT: u32 = 0x3338_BDF8;
const SECTION_RENDER: u32 = 0xFF38_BDF8;
const SECTION_MOVEMENT: u32 = 0xFF22_C55E;
const SECTION_INTERACTION: u32 = 0xFFF5_9E0B;
const SECTION_CLIENT: u32 = 0xFFA8_55F7;
const SAFE_ON_BG: u32 = 0xFF15_803D;
const SAFE_ON_HOVER: u32 = 0xFF16_A34A;
const SAFE_LOCK_COLOR: u32 = 0xFFF5_9E0B;

const ROW_BG: u32 = 0xFF15_1C28;
const ROW_HOVER: u32 = 0xFF1D_2738;
const PLATE_ROW_HOVER: u32 = 0x3094_A3B8;
const BTN_BG: u32 = 0xFF1D_2636;
const BTN_HOVER: u32 = 0xFF28_354B;
const CLOSE_HOVER: u32 = 0xFFDC_2626;

const TEXT_PRIMARY: u32 = 0xFFF8_FAFC;
const TEXT_MUTED: u32 = 0xFFA3_B3C8;
const TEXT_DIM: u32 = 0xFF64_748B;
const TEXT_LOCKED: u32 = 0xFF47_5569;

const STATUS_ON: u32 = 0xFF22_C55E;
const TRACK_BG: u32 = 0xFF26_3144;
const SCROLL_TRACK: u32 = 0x551E_293B;
const SCROLL_THUMB: u32 = 0xBB47_5569;

// Layout metrics
const TOPBAR_H: f32 = 26.0;
const BOTTOMBAR_H: f32 = 18.0;
const PLATE_HEADER_H: f32 = 22.0;
const PLATE_ROW_H: f32 = 20.0;
const PLATE_GAP: f32 = 10.0;
const PLATE_SETTINGS_BTN_W: f32 = 16.0;
const PLATE_COLLAPSE_BTN_W: f32 = 16.0;

const MODAL_HEADER_H: f32 = 34.0;
const CONTENT_PAD: f32 = 10.0;
const ROW_GAP: f32 = 5.0;
const TOGGLE_ROW_H: f32 = 24.0;
const SLIDER_ROW_H: f32 = 34.0;
const COLOR_ROW_H: f32 = 66.0;
const ACTION_ROW_H: f32 = 24.0;
const TEXT_INPUT_ROW_H: f32 = 36.0;
const WAYPOINT_ROW_H: f32 = 30.0;
const INFO_ROW_H: f32 = 20.0;

const COLOR_PRESETS: [u32; 8] = [
    0x00FF_5555, // Red
    0x00FF_AA00, // Orange / Gold
    0x00FA_CC15, // Yellow
    0x0022_C55E, // Green
    0x0000_F5FF, // Aqua / Cyan
    0x0060_A5FA, // Blue
    0x00D9_46EF, // Magenta / Purple
    0x00F8_FAFC, // White
];

/// Abstract 2D drawing surface implemented by Horizon's `DrawContext` and by unit-test mocks.
pub trait PanelCanvas {
    fn size(&self) -> [f32; 2];
    fn fill(&mut self, rect: [f32; 4], argb: u32);
    fn fill_gradient(&mut self, rect: [f32; 4], top_argb: u32, bottom_argb: u32);
    fn text(&mut self, text: &str, at: [f32; 2], argb: u32, shadow: bool);
    fn text_width(&self, text: &str) -> f32;
    fn push_clip(&mut self, rect: [f32; 4]);
    fn pop_clip(&mut self);
}

/// Live runtime state read by the panel for rendering labels, badges, and status info.
#[derive(Clone, Copy, Debug)]
pub struct PanelContext<'a> {
    pub freecam_active: bool,
    pub keybinds: &'a SuiteKeybinds,
    pub elytra_seed_status: &'static str,
    pub newchunks_counts: (usize, usize),
    pub block_esp_count: usize,
    pub waypoints: &'a [PanelWaypointEntry],
    pub waypoint_world_label: &'a str,
    pub waypoint_total_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabCategory {
    Render,
    Movement,
    Interaction,
    General,
}

const PLATE_ORDER_DEFAULT: [TabCategory; 4] = [
    TabCategory::Render,
    TabCategory::Movement,
    TabCategory::Interaction,
    TabCategory::General,
];

impl TabCategory {
    pub fn label(self) -> &'static str {
        match self {
            TabCategory::Render => "RENDER",
            TabCategory::Movement => "MOVEMENT",
            TabCategory::Interaction => "INTERACTION",
            TabCategory::General => "CLIENT",
        }
    }

    fn accent(self) -> u32 {
        match self {
            TabCategory::Render => SECTION_RENDER,
            TabCategory::Movement => SECTION_MOVEMENT,
            TabCategory::Interaction => SECTION_INTERACTION,
            TabCategory::General => SECTION_CLIENT,
        }
    }

    fn index(self) -> usize {
        match self {
            TabCategory::Render => 0,
            TabCategory::Movement => 1,
            TabCategory::Interaction => 2,
            TabCategory::General => 3,
        }
    }

    /// Whether this category contains gameplay/non-render features disabled by Safe Mode.
    pub fn is_non_render(self) -> bool {
        matches!(self, TabCategory::Movement | TabCategory::Interaction)
    }

    fn entries(self) -> &'static [PlateEntry] {
        match self {
            TabCategory::Render => &[
                PlateEntry::Module(Tab::XRay),
                PlateEntry::Module(Tab::Gamma),
                PlateEntry::Module(Tab::NoFog),
                PlateEntry::Module(Tab::Esp),
                PlateEntry::Module(Tab::MobEsp),
                PlateEntry::Module(Tab::BlockEsp),
                PlateEntry::Module(Tab::ChunkBorders),
                PlateEntry::Module(Tab::Waypoints),
                PlateEntry::Module(Tab::Elytra),
                PlateEntry::Module(Tab::NewChunks),
                PlateEntry::Module(Tab::Freecam),
                PlateEntry::Module(Tab::Zoom),
                PlateEntry::Module(Tab::ShulkerView),
                PlateEntry::Module(Tab::BetterTooltips),
            ],
            TabCategory::Movement => &[
                PlateEntry::Module(Tab::Timer),
                PlateEntry::Module(Tab::Scaffold),
                PlateEntry::Module(Tab::BoatFly),
            ],
            TabCategory::Interaction => &[
                PlateEntry::Module(Tab::AutoClicker),
                PlateEntry::Module(Tab::AutoFish),
                PlateEntry::Module(Tab::Bridging),
            ],
            TabCategory::General => &[
                PlateEntry::SafeMode,
                PlateEntry::SmoothMonoFont,
                PlateEntry::ChatFeedback,
                PlateEntry::OpenClientInfo,
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlateEntry {
    Module(Tab),
    SafeMode,
    SmoothMonoFont,
    ChatFeedback,
    OpenClientInfo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    General,
    // Render modules (includes Freecam, Zoom, Mob ESP, Chunk Borders, Shulker View, Better Tooltips)
    XRay,
    Gamma,
    NoFog,
    Esp,
    MobEsp,
    BlockEsp,
    ChunkBorders,
    Waypoints,
    Elytra,
    NewChunks,
    Freecam,
    Zoom,
    ShulkerView,
    BetterTooltips,
    // Movement modules
    Timer,
    Scaffold,
    BoatFly,
    // Interaction modules
    AutoClicker,
    AutoFish,
    Bridging,
}

impl Tab {
    #[cfg(test)]
    pub const ALL: [Tab; 21] = [
        Tab::General,
        Tab::XRay,
        Tab::Gamma,
        Tab::NoFog,
        Tab::Esp,
        Tab::MobEsp,
        Tab::BlockEsp,
        Tab::ChunkBorders,
        Tab::Waypoints,
        Tab::Elytra,
        Tab::NewChunks,
        Tab::Freecam,
        Tab::Zoom,
        Tab::ShulkerView,
        Tab::BetterTooltips,
        Tab::Timer,
        Tab::Scaffold,
        Tab::BoatFly,
        Tab::AutoClicker,
        Tab::AutoFish,
        Tab::Bridging,
    ];

    pub fn category(self) -> TabCategory {
        match self {
            Tab::General => TabCategory::General,
            Tab::XRay
            | Tab::Gamma
            | Tab::NoFog
            | Tab::Esp
            | Tab::MobEsp
            | Tab::BlockEsp
            | Tab::ChunkBorders
            | Tab::Waypoints
            | Tab::Elytra
            | Tab::NewChunks
            | Tab::Freecam
            | Tab::Zoom
            | Tab::ShulkerView
            | Tab::BetterTooltips => TabCategory::Render,
            Tab::Timer | Tab::Scaffold | Tab::BoatFly => TabCategory::Movement,
            Tab::AutoClicker | Tab::AutoFish | Tab::Bridging => TabCategory::Interaction,
        }
    }

    pub fn is_blocked_by_safe_mode(self, safe_mode: bool) -> bool {
        safe_mode && self.category().is_non_render()
    }

    pub fn label(self) -> &'static str {
        match self {
            Tab::General => "Client & Keybinds",
            Tab::XRay => "X-Ray",
            Tab::Gamma => "Gamma",
            Tab::NoFog => "NoFog",
            Tab::Esp => "Player ESP",
            Tab::MobEsp => "Mob ESP",
            Tab::BlockEsp => "Block ESP",
            Tab::ChunkBorders => "Chunk Borders",
            Tab::Waypoints => "Waypoints",
            Tab::Elytra => "Elytra Finder",
            Tab::NewChunks => "NewChunks",
            Tab::Freecam => "Freecam",
            Tab::Zoom => "Zoom",
            Tab::ShulkerView => "Shulker View",
            Tab::BetterTooltips => "Better Tooltips",
            Tab::Timer => "Timer",
            Tab::Scaffold => "Scaffold",
            Tab::BoatFly => "Boat Fly",
            Tab::AutoClicker => "AutoClicker",
            Tab::AutoFish => "AutoFish",
            Tab::Bridging => "Bridging",
        }
    }

    pub fn hotkey_badge(self, kb: &SuiteKeybinds) -> Option<String> {
        let badge = match self {
            Tab::General | Tab::ShulkerView | Tab::BetterTooltips => return None,
            Tab::XRay => kb.xray.badge(),
            Tab::Gamma => kb.gamma.badge(),
            Tab::NoFog => kb.nofog.badge(),
            Tab::Esp => kb.esp.badge(),
            Tab::MobEsp => kb.mob_esp.badge(),
            Tab::BlockEsp => kb.block_esp.badge(),
            Tab::ChunkBorders => kb.chunk_borders.badge(),
            Tab::Waypoints => kb.waypoints.badge(),
            Tab::Elytra => kb.elytra.badge(),
            Tab::NewChunks => kb.newchunks.badge(),
            Tab::Freecam => kb.freecam.badge(),
            Tab::Zoom => kb.zoom.badge(),
            Tab::Timer => kb.timer.badge(),
            Tab::Scaffold => kb.scaffold.badge(),
            Tab::BoatFly => kb.boatfly.badge(),
            Tab::AutoClicker => kb.autoclicker.badge(),
            Tab::AutoFish => kb.autofish.badge(),
            Tab::Bridging => kb.bridging.badge(),
        };
        if badge == "---" { None } else { Some(badge) }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Tab::General => "Safe Mode, GUI font, live keybinds & file locations",
            Tab::XRay => "Fast chunk-mesher ore & block filters (LOD-free)",
            Tab::Gamma => "Fullbright & brightness boost (works on all servers)",
            Tab::NoFog => "Independent fog removal by environment type",
            Tab::Esp => "Glowing player outlines, self view, optional boxes & tracers",
            Tab::MobEsp => "Glowing outlines, 3D boxes & tracers for bosses, hostiles, passives & items",
            Tab::BlockEsp => "3D highlights for spawners, chests, portals, sculk & rare blocks",
            Tab::ChunkBorders => "F3+G style 3D chunk boundaries, section rings & sub-grid",
            Tab::Waypoints => "3D beacons, floating labels, Nether sync & coordinate backups",
            Tab::Elytra => "Long-range End Ship / Elytra / End City scanner & seed radar",
            Tab::NewChunks => "Highlight newly generated vs previously visited chunks",
            Tab::Freecam => "Detached client camera with mouse-wheel speed (render tweak)",
            Tab::Zoom => "Smooth FOV zoom (default C), scroll-zoom & sensitivity scaling",
            Tab::ShulkerView => "9x3 Shulker Box contents preview when hovering in inventory",
            Tab::BetterTooltips => "Durability %, food/saturation, fuel time, compost & stack info",
            Tab::Timer => "Adjust client game tick speed multiplier (0.10x - 5.00x)",
            Tab::Scaffold => "Auto-place solid blocks beneath your feet while moving",
            Tab::BoatFly => "3D flight while riding a boat (WASD, Space up, Ctrl down)",
            Tab::AutoClicker => "Configurable CPS left/right auto-clicker with 1.9+ cooldown sync",
            Tab::AutoFish => "Bite detection, auto-recast, rod protection & Anti-AFK",
            Tab::Bridging => "Client-side reach-around edge block placement",
        }
    }

    pub fn enabled_indicator(self, cfg: &SuiteConfig, freecam_active: bool) -> Option<bool> {
        match self {
            Tab::General => None,
            Tab::XRay => Some(cfg.xray.enabled),
            Tab::Gamma => Some(cfg.gamma.enabled),
            Tab::NoFog => Some(cfg.nofog.enabled),
            Tab::Esp => Some(cfg.esp.enabled),
            Tab::MobEsp => Some(cfg.mob_esp.enabled),
            Tab::BlockEsp => Some(cfg.block_esp.enabled),
            Tab::ChunkBorders => Some(cfg.chunk_borders.enabled),
            Tab::Waypoints => Some(cfg.waypoints.enabled),
            Tab::Elytra => Some(cfg.elytra.enabled),
            Tab::NewChunks => Some(cfg.newchunks.enabled),
            Tab::Freecam => Some(freecam_active),
            Tab::Zoom => Some(cfg.zoom.enabled),
            Tab::ShulkerView => Some(cfg.shulker_view.enabled),
            Tab::BetterTooltips => Some(cfg.better_tooltips.enabled),
            Tab::Timer => Some(!cfg.safe_mode && cfg.timer.enabled),
            Tab::Scaffold => Some(!cfg.safe_mode && cfg.scaffold.enabled),
            Tab::BoatFly => Some(!cfg.safe_mode && cfg.boatfly.enabled),
            Tab::AutoClicker => Some(!cfg.safe_mode && cfg.autoclicker.enabled),
            Tab::AutoFish => Some(!cfg.safe_mode && cfg.autofish.enabled),
            Tab::Bridging => Some(!cfg.safe_mode && cfg.bridging_enabled),
        }
    }

    fn enable_control_id(self) -> Option<ControlId> {
        match self {
            Tab::General => None,
            Tab::XRay => Some(ControlId::XRayEnabled),
            Tab::Gamma => Some(ControlId::GammaEnabled),
            Tab::NoFog => Some(ControlId::NoFogEnabled),
            Tab::Esp => Some(ControlId::EspEnabled),
            Tab::MobEsp => Some(ControlId::MobEspEnabled),
            Tab::BlockEsp => Some(ControlId::BlockEspEnabled),
            Tab::ChunkBorders => Some(ControlId::ChunkBordersEnabled),
            Tab::Waypoints => Some(ControlId::WaypointsEnabled),
            Tab::Elytra => Some(ControlId::ElytraEnabled),
            Tab::NewChunks => Some(ControlId::NewChunksEnabled),
            Tab::Freecam => Some(ControlId::FreecamActive),
            Tab::Zoom => Some(ControlId::ZoomEnabled),
            Tab::ShulkerView => Some(ControlId::ShulkerViewEnabled),
            Tab::BetterTooltips => Some(ControlId::BetterTooltipsEnabled),
            Tab::Timer => Some(ControlId::TimerEnabled),
            Tab::Scaffold => Some(ControlId::ScaffoldEnabled),
            Tab::BoatFly => Some(ControlId::BoatFlyEnabled),
            Tab::AutoClicker => Some(ControlId::AutoClickerEnabled),
            Tab::AutoFish => Some(ControlId::AutoFishEnabled),
            Tab::Bridging => Some(ControlId::BridgingEnabled),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlId {
    // Client / General
    SafeMode,
    SmoothMonoFont,
    ChatFeedback,
    // Render: X-Ray (no gamma/fullbright!)
    XRayEnabled,
    XRayValuableOres,
    XRayCommonOres,
    XRaySpawners,
    XRayContainers,
    XRayPortals,
    XRayFluids,
    XRayRedstone,
    XRayStructures,
    // Render: Gamma
    GammaEnabled,
    GammaFullbright,
    GammaLevel,
    // Render: NoFog
    NoFogEnabled,
    NoFogAtmospheric,
    NoFogWater,
    NoFogLava,
    NoFogPowderSnow,
    // Render: Player ESP
    EspEnabled,
    EspOutline,
    EspBox,
    EspFill,
    EspTracers,
    EspThroughWalls,
    EspNameTags,
    EspShowSelf,
    EspInheritNickColor,
    EspRange,
    EspLineWidth,
    EspFillAlpha,
    EspColor,
    EspSneakColor,
    // Render: Block ESP
    BlockEspEnabled,
    BlockEspSpawners,
    BlockEspChests,
    BlockEspPortals,
    BlockEspSculk,
    BlockEspSpecial,
    BlockEspOres,
    BlockEspBox,
    BlockEspFill,
    BlockEspTracers,
    BlockEspThroughWalls,
    BlockEspRange,
    BlockEspLineWidth,
    BlockEspFillAlpha,
    BlockEspSpawnerColor,
    BlockEspChestColor,
    BlockEspPortalColor,
    BlockEspSculkColor,
    BlockEspSpecialColor,
    BlockEspOreColor,
    BlockEspClearRescan,
    // Render: Waypoints
    WaypointsEnabled,
    WaypointNameInput,
    WaypointAddHere,
    WaypointBackupNow,
    WaypointRestoreBackup,
    WaypointsLabels,
    WaypointsCoords,
    WaypointsBeacon,
    WaypointsBox,
    WaypointsTracers,
    WaypointsThroughWalls,
    WaypointsCurrentWorldOnly,
    WaypointsNetherSync,
    WaypointsAutoDeath,
    WaypointsMaxDistance,
    WaypointsLineWidth,
    WaypointsDefaultColor,
    // Render: Elytra Dungeon Finder
    ElytraEnabled,
    ElytraEndOnly,
    ElytraShowElytra,
    ElytraShowShips,
    ElytraShowCities,
    ElytraShowPredicted,
    ElytraBox,
    ElytraBeacon,
    ElytraTracers,
    ElytraHud,
    ElytraChatAlerts,
    ElytraThroughWalls,
    ElytraRange,
    ElytraLineWidth,
    ElytraColor,
    ElytraShipColor,
    ElytraCityColor,
    ElytraClearRescan,
    // Render: NewChunks
    NewChunksEnabled,
    NewChunksShowNew,
    NewChunksShowOld,
    NewChunksFollowPlayerY,
    NewChunksRenderY,
    NewChunksFill,
    NewChunksOutline,
    NewChunksThroughWalls,
    NewChunksRange,
    NewChunksFillAlpha,
    NewChunksLineWidth,
    NewChunksNewColor,
    NewChunksOldColor,
    NewChunksClearCache,
    // Render: Freecam
    FreecamActive,
    FreecamNoclip,
    FreecamSpeed,
    // Render: Mob ESP
    MobEspEnabled,
    MobEspHostile,
    MobEspPassive,
    MobEspBosses,
    MobEspItems,
    MobEspOutline,
    MobEspBox,
    MobEspFill,
    MobEspTracers,
    MobEspThroughWalls,
    MobEspRange,
    MobEspLineWidth,
    MobEspFillAlpha,
    MobEspHostileColor,
    MobEspPassiveColor,
    MobEspBossColor,
    MobEspItemColor,
    // Render: Chunk Borders
    ChunkBordersEnabled,
    ChunkBordersRadius,
    ChunkBordersSections,
    ChunkBordersSubgrid,
    ChunkBordersThroughWalls,
    ChunkBordersLineWidth,
    ChunkBordersCornerColor,
    ChunkBordersBorderColor,
    ChunkBordersSubgridColor,
    // Render: Zoom
    ZoomEnabled,
    ZoomFactor,
    ZoomSmooth,
    ZoomScrollZoom,
    ZoomToggleMode,
    ZoomScaleSens,
    // Render: Shulker View
    ShulkerViewEnabled,
    ShulkerViewShowEmpty,
    ShulkerViewDecorations,
    ShulkerViewColorTint,
    // Render: Better Tooltips
    BetterTooltipsEnabled,
    BetterTooltipsDurability,
    BetterTooltipsFood,
    BetterTooltipsBurnTime,
    BetterTooltipsCompost,
    BetterTooltipsRepairCost,
    BetterTooltipsStackInfo,
    // Movement: Timer
    TimerEnabled,
    TimerSpeed,
    // Movement: Scaffold
    ScaffoldEnabled,
    ScaffoldAutoSwitch,
    ScaffoldSafeWalk,
    ScaffoldTower,
    ScaffoldKeepY,
    ScaffoldSwingHand,
    ScaffoldPlaceDelay,
    // Movement: Boat Fly
    BoatFlyEnabled,
    BoatFlyHSpeed,
    BoatFlyVSpeed,
    BoatFlyHover,
    BoatFlyGlide,
    BoatFlyLockYaw,
    BoatFlyAntiKick,
    BoatFlyCancelFall,
    // Interaction: AutoClicker
    AutoClickerEnabled,
    AutoClickerLeft,
    AutoClickerRight,
    AutoClickerHoldOnly,
    AutoClickerWeaponCooldown,
    AutoClickerMinCps,
    AutoClickerMaxCps,
    // Interaction: AutoFish
    AutoFishEnabled,
    AutoFishRecast,
    AutoFishDetectMotion,
    AutoFishProtectRod,
    AutoFishAntiAfk,
    AutoFishAfkInterval,
    AutoFishReelDelay,
    AutoFishRecastDelay,
    AutoFishMinDurability,
    // Interaction: Bridging
    BridgingEnabled,
}

impl ControlId {
    fn is_non_render_enable(self) -> bool {
        matches!(
            self,
            ControlId::TimerEnabled
                | ControlId::ScaffoldEnabled
                | ControlId::BoatFlyEnabled
                | ControlId::AutoClickerEnabled
                | ControlId::AutoFishEnabled
                | ControlId::BridgingEnabled
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum DragTarget {
    Plate {
        category: TabCategory,
        grab_offset: [f32; 2],
    },
    Slider(ControlId),
    ColorChannel(ControlId, u8), // 0 = R, 1 = G, 2 = B
}

#[derive(Clone, Debug, PartialEq)]
enum RowKind {
    Toggle {
        id: ControlId,
        label: String,
        value: bool,
        locked: bool,
    },
    Slider {
        id: ControlId,
        label: &'static str,
        min: f64,
        max: f64,
        step: f64,
        value: f64,
        format: SliderFormat,
    },
    Color {
        id: ControlId,
        label: &'static str,
        rgb: u32,
    },
    Action {
        id: ControlId,
        label: &'static str,
        button_text: &'static str,
    },
    TextInput {
        id: ControlId,
        label: &'static str,
        value: String,
        placeholder: &'static str,
        focused: bool,
    },
    WaypointItem {
        id: u64,
        name: String,
        dim_tag: &'static str,
        coords: String,
        dist: String,
        color: u32,
        visible: bool,
    },
    Info {
        label: &'static str,
        value: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SliderFormat {
    Multiplier,
    Ticks,
    Seconds,
    Durability,
    Blocks,
    MaxDistance,
    LineWidth,
    Percent,
    Speed,
    YLevel,
    Cps,
    Chunks,
}

impl SliderFormat {
    fn format(self, value: f64) -> String {
        match self {
            SliderFormat::Multiplier => format!("{value:.2}x"),
            SliderFormat::Ticks => format!("{} ticks", value.round() as i32),
            SliderFormat::Seconds => format!("{} s", value.round() as i32),
            SliderFormat::Durability => format!("{} left", value.round() as i32),
            SliderFormat::Blocks => format!("{} blk", value.round() as i32),
            SliderFormat::MaxDistance => {
                let d = value.round() as i32;
                if d <= 0 {
                    "Unlimited".to_owned()
                } else {
                    format!("{d} blk")
                }
            }
            SliderFormat::LineWidth => format!("{value:.1} px"),
            SliderFormat::Percent => format!("{}%", (value * 100.0).round() as i32),
            SliderFormat::Speed => format!("{value:.2} b/t"),
            SliderFormat::YLevel => format!("Y = {}", value.round() as i32),
            SliderFormat::Cps => format!("{value:.1} CPS"),
            SliderFormat::Chunks => {
                let c = value.round() as i32;
                if c == 0 {
                    "Current only".to_owned()
                } else {
                    format!("+/-{c} chunks")
                }
            }
        }
    }
}

impl RowKind {
    fn height(&self) -> f32 {
        match self {
            RowKind::Toggle { .. } => TOGGLE_ROW_H,
            RowKind::Slider { .. } => SLIDER_ROW_H,
            RowKind::Color { .. } => COLOR_ROW_H,
            RowKind::Action { .. } => ACTION_ROW_H,
            RowKind::TextInput { .. } => TEXT_INPUT_ROW_H,
            RowKind::WaypointItem { .. } => WAYPOINT_ROW_H,
            RowKind::Info { .. } => INFO_ROW_H,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanelAction {
    pub config_changed: bool,
    pub save_now: bool,
    pub reload_now: bool,
    pub reset_defaults: bool,
    pub close_panel: bool,
    pub toggle_freecam: bool,
    pub clear_elytra_cache: bool,
    pub clear_newchunks_cache: bool,
    pub clear_block_esp_cache: bool,
    pub add_waypoint_here: bool,
    pub backup_waypoints_now: bool,
    pub restore_waypoints_backup: bool,
    pub toggle_waypoint_id: Option<u64>,
    pub delete_waypoint_id: Option<u64>,
    pub consumed: bool,
}

#[derive(Clone, Copy, Debug)]
struct PlateState {
    pos: [f32; 2],
    collapsed: bool,
    scroll: f32,
}

impl Default for PlateState {
    fn default() -> Self {
        Self {
            pos: [0.0, 0.0],
            collapsed: false,
            scroll: 0.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PanelState {
    /// Currently open Meteor-style module settings window, if any (`None` = viewing category plates).
    pub open_settings: Option<Tab>,
    pub settings_scroll: f32,
    pub last_screen_size: [f32; 2],
    plates: [PlateState; 4],
    z_order: [TabCategory; 4],
    layout_initialized: bool,
    drag: Option<DragTarget>,
    focused_input: Option<ControlId>,
    waypoint_name_draft: String,
    status_text: Option<&'static str>,
    status_ticks: u16,
}

impl Default for PanelState {
    fn default() -> Self {
        Self {
            open_settings: None,
            settings_scroll: 0.0,
            last_screen_size: [640.0, 360.0],
            plates: [PlateState::default(); 4],
            z_order: PLATE_ORDER_DEFAULT,
            layout_initialized: false,
            drag: None,
            focused_input: None,
            waypoint_name_draft: String::new(),
            status_text: None,
            status_ticks: 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct TopBarRects {
    bar: [f32; 4],
    btn_safe_mode: [f32; 4],
    btn_layout: [f32; 4],
    btn_save: [f32; 4],
    btn_reload: [f32; 4],
    btn_reset: [f32; 4],
    btn_close: [f32; 4],
}

impl TopBarRects {
    fn compute(screen: [f32; 2]) -> Self {
        let sw = screen[0].max(320.0);
        let bar = [0.0, 0.0, sw, TOPBAR_H];
        let btn_y = 4.0;
        let btn_h = 18.0;
        let btn_close = [sw - 24.0, btn_y, 18.0, btn_h];
        let btn_reset = [btn_close[0] - 42.0, btn_y, 38.0, btn_h];
        let btn_reload = [btn_reset[0] - 46.0, btn_y, 42.0, btn_h];
        let btn_save = [btn_reload[0] - 38.0, btn_y, 34.0, btn_h];
        let btn_layout = [btn_save[0] - 46.0, btn_y, 42.0, btn_h];
        let safe_w = 88.0;
        let btn_safe_mode = [btn_layout[0] - safe_w - 6.0, btn_y, safe_w, btn_h];
        Self {
            bar,
            btn_safe_mode,
            btn_layout,
            btn_save,
            btn_reload,
            btn_reset,
            btn_close,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct ModalRects {
    panel: [f32; 4],
    header: [f32; 4],
    viewport: [f32; 4],
    btn_back: [f32; 4],
    btn_close: [f32; 4],
    content_x: f32,
    content_w: f32,
}

impl ModalRects {
    fn compute(screen: [f32; 2]) -> Self {
        let sw = screen[0].max(320.0);
        let sh = screen[1].max(240.0);
        let pw = (sw - 40.0).clamp(280.0, 404.0);
        let ph = (sh - TOPBAR_H - BOTTOMBAR_H - 24.0).clamp(180.0, 326.0);
        let px = ((sw - pw) * 0.5).floor();
        let py = (TOPBAR_H + ((sh - TOPBAR_H - BOTTOMBAR_H - ph) * 0.5)).floor();

        let header = [px, py, pw, MODAL_HEADER_H];
        let btn_y = py + 8.0;
        let btn_h = 18.0;
        let btn_close = [px + pw - 24.0, btn_y, 18.0, btn_h];
        let btn_back = [btn_close[0] - 44.0, btn_y, 40.0, btn_h];
        let view_y = py + MODAL_HEADER_H + 6.0;
        let view_h = (ph - MODAL_HEADER_H - 12.0).max(40.0);
        let viewport = [px, view_y, pw, view_h];
        let content_x = px + CONTENT_PAD;
        let content_w = (pw - CONTENT_PAD * 2.0 - 6.0).max(80.0);
        Self {
            panel: [px, py, pw, ph],
            header,
            viewport,
            btn_back,
            btn_close,
            content_x,
            content_w,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct PlateGeom {
    outer: [f32; 4],
    header: [f32; 4],
    collapse_btn: [f32; 4],
    body: [f32; 4],
    total_body_h: f32,
    max_scroll: f32,
}

fn plate_width_for_screen(screen: [f32; 2]) -> f32 {
    let sw = screen[0].max(320.0);
    let max_total = (sw - 24.0).max(260.0);
    ((max_total - PLATE_GAP * 3.0) / 4.0).clamp(96.0, 142.0).floor()
}

impl PanelState {
    pub fn on_open(&mut self) {
        self.drag = None;
        self.focused_input = None;
    }

    pub fn on_close(&mut self) {
        self.drag = None;
        self.focused_input = None;
    }

    pub fn is_text_focused(&self) -> bool {
        self.focused_input.is_some()
    }

    pub fn has_open_settings(&self) -> bool {
        self.open_settings.is_some()
    }

    pub fn open_module_settings(&mut self, tab: Tab) {
        self.open_settings = Some(tab);
        self.settings_scroll = 0.0;
        self.drag = None;
        self.focused_input = None;
    }

    pub fn close_module_settings(&mut self) {
        self.open_settings = None;
        self.settings_scroll = 0.0;
        self.drag = None;
        self.focused_input = None;
    }

    pub fn reset_plate_layout(&mut self, screen: [f32; 2]) {
        let sw = screen[0].max(320.0);
        let pw = plate_width_for_screen(screen);
        let total_w = pw * 4.0 + PLATE_GAP * 3.0;
        let start_x = ((sw - total_w) * 0.5).max(8.0).floor();
        let start_y = (TOPBAR_H + 14.0).floor();
        for (i, cat) in PLATE_ORDER_DEFAULT.iter().enumerate() {
            let plate = &mut self.plates[cat.index()];
            plate.pos = [start_x + (i as f32) * (pw + PLATE_GAP), start_y];
            plate.collapsed = false;
            plate.scroll = 0.0;
        }
        self.z_order = PLATE_ORDER_DEFAULT;
        self.layout_initialized = true;
    }

    fn ensure_layout(&mut self, screen: [f32; 2]) {
        if !self.layout_initialized {
            self.reset_plate_layout(screen);
        } else {
            // Keep plates reachable if the game window shrinks.
            let sw = screen[0].max(320.0);
            let sh = screen[1].max(240.0);
            let pw = plate_width_for_screen(screen);
            for plate in &mut self.plates {
                plate.pos[0] = plate.pos[0].clamp(4.0, (sw - pw - 4.0).max(4.0));
                plate.pos[1] = plate.pos[1].clamp(
                    TOPBAR_H + 4.0,
                    (sh - BOTTOMBAR_H - PLATE_HEADER_H - 4.0).max(TOPBAR_H + 4.0),
                );
            }
        }
    }

    fn bring_plate_to_front(&mut self, category: TabCategory) {
        if let Some(pos) = self.z_order.iter().position(|&c| c == category) {
            let item = self.z_order[pos];
            for i in pos..3 {
                self.z_order[i] = self.z_order[i + 1];
            }
            self.z_order[3] = item;
        }
    }

    fn plate_geom(&self, category: TabCategory, screen: [f32; 2]) -> PlateGeom {
        let plate = self.plates[category.index()];
        let pw = plate_width_for_screen(screen);
        let sh = screen[1].max(240.0);
        let x = plate.pos[0];
        let y = plate.pos[1];
        let header = [x, y, pw, PLATE_HEADER_H];
        let collapse_btn = [
            x + pw - PLATE_COLLAPSE_BTN_W - 2.0,
            y + 2.0,
            PLATE_COLLAPSE_BTN_W,
            PLATE_HEADER_H - 4.0,
        ];
        if plate.collapsed {
            return PlateGeom {
                outer: header,
                header,
                collapse_btn,
                body: [x, y + PLATE_HEADER_H, pw, 0.0],
                total_body_h: 0.0,
                max_scroll: 0.0,
            };
        }
        let entries = category.entries();
        let total_body_h = (entries.len() as f32) * PLATE_ROW_H + 4.0;
        let avail_h = (sh - BOTTOMBAR_H - 8.0 - (y + PLATE_HEADER_H)).max(PLATE_ROW_H + 4.0);
        let visible_body_h = total_body_h.min(avail_h);
        let max_scroll = (total_body_h - visible_body_h).max(0.0);
        PlateGeom {
            outer: [x, y, pw, PLATE_HEADER_H + visible_body_h],
            header,
            collapse_btn,
            body: [x, y + PLATE_HEADER_H, pw, visible_body_h],
            total_body_h,
            max_scroll,
        }
    }

    pub fn take_waypoint_name_draft(&mut self) -> String {
        std::mem::take(&mut self.waypoint_name_draft)
    }

    pub fn char_typed(&mut self, c: char) -> bool {
        if self.focused_input != Some(ControlId::WaypointNameInput) {
            return false;
        }
        if c.is_control() {
            return true;
        }
        if self.waypoint_name_draft.chars().count() < MAX_WAYPOINT_NAME_LEN {
            self.waypoint_name_draft.push(c);
        }
        true
    }

    pub fn key_pressed(&mut self, key: &str) -> PanelAction {
        let mut action = PanelAction::default();
        if self.focused_input == Some(ControlId::WaypointNameInput) {
            action.consumed = true;
            match key {
                "key.keyboard.backspace" => {
                    self.waypoint_name_draft.pop();
                }
                "key.keyboard.enter" | "key.keyboard.keypad.enter" => {
                    action.add_waypoint_here = true;
                    self.focused_input = None;
                }
                "key.keyboard.escape" => {
                    self.focused_input = None;
                }
                _ => {}
            }
            return action;
        }
        if key == "key.keyboard.escape" && self.open_settings.is_some() {
            self.close_module_settings();
            action.consumed = true;
        }
        action
    }

    pub fn set_status(&mut self, text: &'static str) {
        self.status_text = Some(text);
        self.status_ticks = 60;
    }

    pub fn tick(&mut self) {
        if self.status_ticks > 0 {
            self.status_ticks -= 1;
            if self.status_ticks == 0 {
                self.status_text = None;
            }
        }
    }

    pub fn render(
        &mut self,
        canvas: &mut dyn PanelCanvas,
        mouse: [f32; 2],
        cfg: &SuiteConfig,
        ctx: PanelContext<'_>,
    ) {
        let size = canvas.size();
        self.last_screen_size = size;
        self.ensure_layout(size);

        // Soft backdrop dim (keeps world visible like Meteor / SalHack)
        canvas.fill([0.0, 0.0, size[0], size[1]], BACKDROP_DIM);

        // Top toolbar
        let top = TopBarRects::compute(size);
        canvas.fill_gradient(top.bar, TOPBAR_BG_TOP, TOPBAR_BG_BOT);
        canvas.fill([0.0, TOPBAR_H - 1.0, size[0], 1.0], DIVIDER);
        canvas.fill([0.0, 0.0, 3.0, TOPBAR_H], ACCENT);

        canvas.text("SOUVENIR", [10.0, 9.0], TEXT_PRIMARY, true);
        let title_w = canvas.text_width("SOUVENIR");
        let ver_text = format!("v{SUITE_VERSION}");
        canvas.text(&ver_text, [16.0 + title_w, 9.0], ACCENT, false);

        if let Some(status) = self.status_text {
            let sx = 24.0 + title_w + canvas.text_width(&ver_text);
            if sx + 40.0 < top.btn_safe_mode[0] {
                let col = if cfg.safe_mode {
                    SAFE_LOCK_COLOR
                } else {
                    STATUS_ON
                };
                canvas.text(status, [sx, 9.0], col, false);
            }
        }

        // Safe Mode trigger pill in top bar
        let safe_hovered = self.open_settings.is_none() && hit(mouse, top.btn_safe_mode);
        let safe_label = if cfg.safe_mode {
            "SAFE MODE: ON"
        } else {
            "SAFE MODE: OFF"
        };
        let safe_bg = if cfg.safe_mode {
            if safe_hovered {
                SAFE_ON_HOVER
            } else {
                SAFE_ON_BG
            }
        } else if safe_hovered {
            BTN_HOVER
        } else {
            BTN_BG
        };
        canvas.fill(
            [
                top.btn_safe_mode[0] - 1.0,
                top.btn_safe_mode[1] - 1.0,
                top.btn_safe_mode[2] + 2.0,
                top.btn_safe_mode[3] + 2.0,
            ],
            if cfg.safe_mode {
                STATUS_ON
            } else {
                PLATE_BORDER
            },
        );
        canvas.fill(top.btn_safe_mode, safe_bg);
        let stw = canvas.text_width(safe_label);
        canvas.text(
            safe_label,
            [
                top.btn_safe_mode[0] + ((top.btn_safe_mode[2] - stw) * 0.5).floor(),
                top.btn_safe_mode[1] + 5.0,
            ],
            if cfg.safe_mode {
                TEXT_PRIMARY
            } else {
                TEXT_MUTED
            },
            cfg.safe_mode,
        );

        let bar_interactive = self.open_settings.is_none();
        draw_button(
            canvas,
            top.btn_layout,
            "Layout",
            bar_interactive && hit(mouse, top.btn_layout),
            BTN_HOVER,
        );
        draw_button(
            canvas,
            top.btn_save,
            "Save",
            bar_interactive && hit(mouse, top.btn_save),
            BTN_HOVER,
        );
        draw_button(
            canvas,
            top.btn_reload,
            "Reload",
            bar_interactive && hit(mouse, top.btn_reload),
            BTN_HOVER,
        );
        draw_button(
            canvas,
            top.btn_reset,
            "Reset",
            bar_interactive && hit(mouse, top.btn_reset),
            BTN_HOVER,
        );
        draw_button(
            canvas,
            top.btn_close,
            "X",
            hit(mouse, top.btn_close),
            CLOSE_HOVER,
        );

        // Draw floating category plates in z-order (back to front)
        let plates_interactive = self.open_settings.is_none();
        let z_order = self.z_order;
        for category in z_order {
            self.render_plate(canvas, category, mouse, cfg, ctx, plates_interactive);
        }

        // Bottom hint bar
        let by = size[1] - BOTTOMBAR_H;
        canvas.fill([0.0, by, size[0], BOTTOMBAR_H], FOOTER_BG);
        canvas.fill([0.0, by, size[0], 1.0], DIVIDER);
        let left_hint = if cfg.safe_mode {
            "SAFE MODE ACTIVE (Render tweaks only)  |  LMB: Toggle  RMB/>: Settings"
        } else {
            "LMB: Toggle  |  RMB / >: Settings  |  Drag Header: Move Plate"
        };
        canvas.text(
            left_hint,
            [8.0, by + 5.0],
            if cfg.safe_mode {
                SAFE_LOCK_COLOR
            } else {
                TEXT_DIM
            },
            false,
        );
        let close_hint = format!("{} / ESC to close", ctx.keybinds.menu.full_name());
        let chw = canvas.text_width(&close_hint);
        canvas.text(&close_hint, [size[0] - chw - 8.0, by + 5.0], TEXT_DIM, false);

        // Meteor-style module settings modal overlay (if open)
        if let Some(tab) = self.open_settings {
            self.render_settings_modal(canvas, tab, mouse, cfg, ctx);
        }
    }

    fn render_plate(
        &mut self,
        canvas: &mut dyn PanelCanvas,
        category: TabCategory,
        mouse: [f32; 2],
        cfg: &SuiteConfig,
        ctx: PanelContext<'_>,
        interactive: bool,
    ) {
        let geom = self.plate_geom(category, self.last_screen_size);
        let idx = category.index();
        self.plates[idx].scroll = self.plates[idx].scroll.clamp(0.0, geom.max_scroll);
        let scroll = self.plates[idx].scroll;
        let collapsed = self.plates[idx].collapsed;
        let locked_cat = cfg.safe_mode && category.is_non_render();
        let accent = if locked_cat {
            SAFE_LOCK_COLOR
        } else {
            category.accent()
        };

        // Subtle drop shadow + crisp border
        let o = geom.outer;
        canvas.fill([o[0] + 2.0, o[1] + 2.0, o[2], o[3]], 0x5500_0000);
        canvas.fill(
            [o[0] - 1.0, o[1] - 1.0, o[2] + 2.0, o[3] + 2.0],
            PLATE_BORDER,
        );
        canvas.fill(o, PLATE_BG);

        // Header bar with colored top strip
        let h = geom.header;
        canvas.fill_gradient(h, PLATE_HEADER_TOP, PLATE_HEADER_BOT);
        canvas.fill([h[0], h[1], h[2], 2.0], accent);
        canvas.fill([h[0], h[1] + h[3] - 1.0, h[2], 1.0], DIVIDER);

        let title_y = h[1] + ((h[3] - 8.0) * 0.5).floor();
        canvas.text(
            category.label(),
            [h[0] + 7.0, title_y],
            if locked_cat { SAFE_LOCK_COLOR } else { TEXT_PRIMARY },
            true,
        );

        // Collapse chevron button
        let chev = if collapsed { ">" } else { "v" };
        let chev_hovered = interactive && hit(mouse, geom.collapse_btn);
        let chev_w = canvas.text_width(chev);
        canvas.text(
            chev,
            [
                geom.collapse_btn[0] + ((geom.collapse_btn[2] - chev_w) * 0.5).floor(),
                title_y,
            ],
            if chev_hovered { TEXT_PRIMARY } else { TEXT_MUTED },
            false,
        );

        // Active count or LOCK tag to the left of chevron
        let entries = category.entries();
        let meta = if locked_cat {
            "SAFE".to_owned()
        } else if category == TabCategory::General {
            if cfg.safe_mode {
                "SAFE".to_owned()
            } else {
                String::new()
            }
        } else {
            let active = entries
                .iter()
                .filter(|e| entry_active(**e, cfg, ctx.freecam_active))
                .count();
            format!("{active}/{}", entries.len())
        };
        if !meta.is_empty() {
            let mw = canvas.text_width(&meta);
            canvas.text(
                &meta,
                [geom.collapse_btn[0] - mw - 3.0, title_y],
                if locked_cat || (category == TabCategory::General && cfg.safe_mode) {
                    SAFE_LOCK_COLOR
                } else {
                    TEXT_DIM
                },
                false,
            );
        }

        if collapsed {
            return;
        }

        // Scrollable module list inside plate body
        let body = geom.body;
        canvas.push_clip(body);
        let mouse_in_body = interactive && hit(mouse, body);
        let mut ry = body[1] + 2.0 - scroll;

        for (row_idx, &entry) in entries.iter().enumerate() {
            let rr = [body[0], ry, body[2], PLATE_ROW_H];
            if ry + PLATE_ROW_H >= body[1] - 2.0 && ry <= body[1] + body[3] + 2.0 {
                let is_on = entry_active(entry, cfg, ctx.freecam_active);
                let is_locked = entry_locked(entry, cfg.safe_mode);
                let row_hovered = mouse_in_body && hit(mouse, rr);
                let has_settings = entry_settings_tab(entry).is_some();
                let gear_rect = [
                    rr[0] + rr[2] - PLATE_SETTINGS_BTN_W - 2.0,
                    rr[1] + 1.0,
                    PLATE_SETTINGS_BTN_W,
                    rr[3] - 2.0,
                ];
                let gear_hovered = row_hovered && has_settings && hit(mouse, gear_rect);

                if is_on {
                    let on_accent = match entry {
                        PlateEntry::SafeMode => STATUS_ON,
                        _ => accent,
                    };
                    canvas.fill(rr, (on_accent & 0x00FF_FFFF) | 0x2E00_0000);
                    canvas.fill([rr[0], rr[1], 2.5, rr[3]], on_accent);
                }
                if row_hovered {
                    canvas.fill(rr, PLATE_ROW_HOVER);
                }

                // Bottom hairline separator between rows
                if row_idx + 1 < entries.len() {
                    canvas.fill([rr[0] + 4.0, rr[1] + rr[3] - 1.0, rr[2] - 8.0, 1.0], 0x4420_2A3B);
                }

                let text_y = rr[1] + ((rr[3] - 8.0) * 0.5).floor();
                let label_color = if is_locked {
                    TEXT_LOCKED
                } else if is_on {
                    TEXT_PRIMARY
                } else if row_hovered {
                    TEXT_PRIMARY
                } else {
                    TEXT_MUTED
                };
                canvas.text(entry_label(entry), [rr[0] + 7.0, text_y], label_color, is_on);

                // Right-side settings '>' indicator + hotkey badge / lock tag
                let mut right_x = rr[0] + rr[2] - 4.0;
                if has_settings {
                    let sym = ">";
                    let sw = canvas.text_width(sym);
                    let sym_x = gear_rect[0] + ((gear_rect[2] - sw) * 0.5).floor();
                    if gear_hovered {
                        canvas.fill(gear_rect, (accent & 0x00FF_FFFF) | 0x3300_0000);
                    }
                    canvas.text(
                        sym,
                        [sym_x, text_y],
                        if gear_hovered { accent } else { TEXT_DIM },
                        false,
                    );
                    right_x = gear_rect[0] - 2.0;
                }

                if is_locked {
                    let tag = "LOCK";
                    let tw = canvas.text_width(tag);
                    canvas.text(tag, [right_x - tw, text_y], SAFE_LOCK_COLOR, false);
                } else if let Some(hk) = entry_hotkey_badge(entry, ctx.keybinds) {
                    let hkw = canvas.text_width(&hk);
                    canvas.text(&hk, [right_x - hkw, text_y], TEXT_DIM, false);
                }
            }
            ry += PLATE_ROW_H;
        }
        canvas.pop_clip();

        // Thin scrollbar if plate overflows vertically
        if geom.max_scroll > 0.5 {
            let sb_x = body[0] + body[2] - 3.0;
            canvas.fill([sb_x, body[1] + 2.0, 2.0, body[3] - 4.0], SCROLL_TRACK);
            let track_h = body[3] - 4.0;
            let thumb_h = (track_h * (body[3] / geom.total_body_h)).clamp(14.0, track_h);
            let thumb_y =
                body[1] + 2.0 + (scroll / geom.max_scroll) * (track_h - thumb_h);
            canvas.fill([sb_x, thumb_y, 2.0, thumb_h], SCROLL_THUMB);
        }
    }

    fn render_settings_modal(
        &mut self,
        canvas: &mut dyn PanelCanvas,
        tab: Tab,
        mouse: [f32; 2],
        cfg: &SuiteConfig,
        ctx: PanelContext<'_>,
    ) {
        let size = self.last_screen_size;
        // Dim behind modal
        canvas.fill([0.0, TOPBAR_H, size[0], size[1] - TOPBAR_H], MODAL_DIM);

        let m = ModalRects::compute(size);
        let p = m.panel;
        let cat = tab.category();
        let accent = if tab.is_blocked_by_safe_mode(cfg.safe_mode) {
            SAFE_LOCK_COLOR
        } else {
            cat.accent()
        };

        // Modal shadow, border & body
        canvas.fill([p[0] + 3.0, p[1] + 3.0, p[2], p[3]], 0x6600_0000);
        canvas.fill(
            [p[0] - 1.0, p[1] - 1.0, p[2] + 2.0, p[3] + 2.0],
            PANEL_BORDER,
        );
        canvas.fill(p, PANEL_BG);

        // Modal header
        canvas.fill_gradient(m.header, HEADER_BG_TOP, HEADER_BG_BOT);
        canvas.fill([p[0], p[1], p[2], 2.0], accent);
        canvas.fill([p[0], p[1] + MODAL_HEADER_H - 1.0, p[2], 1.0], DIVIDER);

        canvas.text(tab.label(), [p[0] + 10.0, p[1] + 7.0], TEXT_PRIMARY, true);
        let cat_label = if tab.is_blocked_by_safe_mode(cfg.safe_mode) {
            "SAFE LOCKED"
        } else {
            cat.label()
        };
        let label_w = canvas.text_width(tab.label());
        let pill_x = p[0] + 16.0 + label_w;
        let pill_w = canvas.text_width(cat_label) + 8.0;
        if pill_x + pill_w < m.btn_back[0] - 6.0 {
            canvas.fill(
                [pill_x, p[1] + 6.0, pill_w, 11.0],
                (accent & 0x00FF_FFFF) | 0x2800_0000,
            );
            canvas.text(cat_label, [pill_x + 4.0, p[1] + 8.0], accent, false);
        }
        canvas.text(tab.subtitle(), [p[0] + 10.0, p[1] + 20.0], TEXT_DIM, false);

        draw_button(canvas, m.btn_back, "< Back", hit(mouse, m.btn_back), BTN_HOVER);
        draw_button(canvas, m.btn_close, "X", hit(mouse, m.btn_close), CLOSE_HOVER);

        // Scrollable settings rows
        let rows = build_rows(tab, cfg, ctx, &self.waypoint_name_draft, self.focused_input);
        let total_h = rows_total_height(&rows);
        let max_scroll = (total_h - m.viewport[3]).max(0.0);
        self.settings_scroll = self.settings_scroll.clamp(0.0, max_scroll);

        canvas.push_clip(m.viewport);
        let mouse_in_view = hit(mouse, m.viewport);
        let mut row_y = m.viewport[1] - self.settings_scroll;
        for row in &rows {
            let rh = row.height();
            if row_y + rh >= m.viewport[1] - 2.0 && row_y <= m.viewport[1] + m.viewport[3] + 2.0 {
                let rr = [m.content_x, row_y, m.content_w, rh];
                let hovered = mouse_in_view && hit(mouse, rr);
                draw_row(canvas, rr, row, mouse, hovered);
            }
            row_y += rh + ROW_GAP;
        }
        canvas.pop_clip();

        if max_scroll > 0.5 {
            let sb_x = p[0] + p[2] - 6.0;
            canvas.fill([sb_x, m.viewport[1], 3.0, m.viewport[3]], SCROLL_TRACK);
            let thumb_h = (m.viewport[3] * (m.viewport[3] / total_h)).clamp(18.0, m.viewport[3]);
            let thumb_y =
                m.viewport[1] + (self.settings_scroll / max_scroll) * (m.viewport[3] - thumb_h);
            canvas.fill([sb_x, thumb_y, 3.0, thumb_h], SCROLL_THUMB);
        }
    }

    pub fn mouse_pressed(
        &mut self,
        mouse: [f32; 2],
        button: i32,
        cfg: &mut SuiteConfig,
        ctx: PanelContext<'_>,
    ) -> PanelAction {
        let mut action = PanelAction {
            consumed: true,
            ..PanelAction::default()
        };
        self.ensure_layout(self.last_screen_size);

        // Top bar close button works anytime
        let top = TopBarRects::compute(self.last_screen_size);
        if button == 0 && hit(mouse, top.btn_close) {
            self.focused_input = None;
            action.close_panel = true;
            return action;
        }

        // If a Meteor-style module settings modal is open, route input to it first.
        if let Some(tab) = self.open_settings {
            return self.mouse_pressed_modal(tab, mouse, button, cfg, ctx);
        }

        // Top toolbar actions (left click)
        if button == 0 && hit(mouse, top.bar) {
            if hit(mouse, top.btn_safe_mode) {
                cfg.safe_mode = !cfg.safe_mode;
                cfg.enforce_safe_mode();
                action.config_changed = true;
                self.set_status(if cfg.safe_mode {
                    "Safe Mode ON (render tweaks only)"
                } else {
                    "Safe Mode OFF"
                });
                return action;
            }
            if hit(mouse, top.btn_layout) {
                self.reset_plate_layout(self.last_screen_size);
                self.set_status("Reset plate layout");
                return action;
            }
            if hit(mouse, top.btn_save) {
                action.save_now = true;
                self.set_status("Saved!");
                return action;
            }
            if hit(mouse, top.btn_reload) {
                action.reload_now = true;
                self.set_status("Reloaded!");
                return action;
            }
            if hit(mouse, top.btn_reset) {
                action.reset_defaults = true;
                self.set_status("Reset to defaults");
                return action;
            }
            return action;
        }

        // Hit-test floating category plates top-most first (reverse z-order)
        let z_rev = [
            self.z_order[3],
            self.z_order[2],
            self.z_order[1],
            self.z_order[0],
        ];
        for category in z_rev {
            let geom = self.plate_geom(category, self.last_screen_size);
            if !hit(mouse, geom.outer) {
                continue;
            }
            self.bring_plate_to_front(category);

            // Header interaction: drag (LMB), collapse (RMB or LMB on chevron)
            if hit(mouse, geom.header) {
                if button == 1 || (button == 0 && hit(mouse, geom.collapse_btn)) {
                    let plate = &mut self.plates[category.index()];
                    plate.collapsed = !plate.collapsed;
                    return action;
                }
                if button == 0 {
                    let pos = self.plates[category.index()].pos;
                    self.drag = Some(DragTarget::Plate {
                        category,
                        grab_offset: [mouse[0] - pos[0], mouse[1] - pos[1]],
                    });
                }
                return action;
            }

            // Body module rows
            let plate = self.plates[category.index()];
            if plate.collapsed || !hit(mouse, geom.body) {
                return action;
            }
            let entries = category.entries();
            let mut ry = geom.body[1] + 2.0 - plate.scroll;
            for &entry in entries {
                let rr = [geom.body[0], ry, geom.body[2], PLATE_ROW_H];
                if hit(mouse, rr) {
                    let gear_rect = [
                        rr[0] + rr[2] - PLATE_SETTINGS_BTN_W - 2.0,
                        rr[1] + 1.0,
                        PLATE_SETTINGS_BTN_W,
                        rr[3] - 2.0,
                    ];
                    let settings_tab = entry_settings_tab(entry);

                    // Right-click OR clicking '>' button opens module settings window
                    if button == 1 || (button == 0 && settings_tab.is_some() && hit(mouse, gear_rect))
                    {
                        if let Some(tab) = settings_tab {
                            self.open_module_settings(tab);
                        }
                        return action;
                    }

                    // Left-click toggles the module directly (SalHack / Meteor behavior)
                    if button == 0 {
                        match entry {
                            PlateEntry::SafeMode => {
                                cfg.safe_mode = !cfg.safe_mode;
                                cfg.enforce_safe_mode();
                                action.config_changed = true;
                                self.set_status(if cfg.safe_mode {
                                    "Safe Mode ON (render tweaks only)"
                                } else {
                                    "Safe Mode OFF"
                                });
                            }
                            PlateEntry::SmoothMonoFont => {
                                cfg.smooth_mono_font = !cfg.smooth_mono_font;
                                action.config_changed = true;
                            }
                            PlateEntry::ChatFeedback => {
                                cfg.chat_feedback = !cfg.chat_feedback;
                                cfg.autofish.chat_feedback = cfg.chat_feedback;
                                action.config_changed = true;
                            }
                            PlateEntry::OpenClientInfo => {
                                self.open_module_settings(Tab::General);
                            }
                            PlateEntry::Module(Tab::Freecam) => {
                                action.toggle_freecam = true;
                            }
                            PlateEntry::Module(tab) => {
                                if tab.is_blocked_by_safe_mode(cfg.safe_mode) {
                                    self.set_status("Blocked by Safe Mode (render only)");
                                } else if let Some(ctrl_id) = tab.enable_control_id()
                                    && toggle_control(cfg, ctrl_id)
                                {
                                    action.config_changed = true;
                                }
                            }
                        }
                    }
                    return action;
                }
                ry += PLATE_ROW_H;
            }
            return action;
        }

        action
    }

    fn mouse_pressed_modal(
        &mut self,
        tab: Tab,
        mouse: [f32; 2],
        button: i32,
        cfg: &mut SuiteConfig,
        ctx: PanelContext<'_>,
    ) -> PanelAction {
        let mut action = PanelAction {
            consumed: true,
            ..PanelAction::default()
        };
        if button != 0 {
            return action;
        }
        let m = ModalRects::compute(self.last_screen_size);
        if !hit(mouse, m.panel) || hit(mouse, m.btn_back) || hit(mouse, m.btn_close) {
            self.close_module_settings();
            return action;
        }
        if !hit(mouse, m.viewport) {
            self.focused_input = None;
            return action;
        }

        let rows = build_rows(tab, cfg, ctx, &self.waypoint_name_draft, self.focused_input);
        self.focused_input = None;
        let mut row_y = m.viewport[1] - self.settings_scroll;
        for row in rows {
            let rh = row.height();
            let rr = [m.content_x, row_y, m.content_w, rh];
            if hit(mouse, rr) {
                match row {
                    RowKind::Toggle { id, locked, .. } => {
                        if locked {
                            self.set_status("Blocked by Safe Mode (render only)");
                        } else if id == ControlId::FreecamActive {
                            action.toggle_freecam = true;
                        } else if toggle_control(cfg, id) {
                            if id == ControlId::SafeMode {
                                cfg.enforce_safe_mode();
                                self.set_status(if cfg.safe_mode {
                                    "Safe Mode ON (render tweaks only)"
                                } else {
                                    "Safe Mode OFF"
                                });
                            }
                            action.config_changed = true;
                        }
                    }
                    RowKind::Slider { id, .. } => {
                        let track = slider_track_rect(rr);
                        if apply_slider_at_x(cfg, id, mouse[0], track) {
                            action.config_changed = true;
                        }
                        self.drag = Some(DragTarget::Slider(id));
                    }
                    RowKind::Color { id, .. } => {
                        for (i, &preset) in COLOR_PRESETS.iter().enumerate() {
                            if hit(mouse, color_preset_rect(rr, i)) {
                                if set_color(cfg, id, preset) {
                                    action.config_changed = true;
                                }
                                return action;
                            }
                        }
                        for ch in 0..3u8 {
                            let bar = color_channel_rect(rr, ch);
                            let hit_bar = [bar[0] - 4.0, bar[1] - 3.0, bar[2] + 8.0, bar[3] + 6.0];
                            if hit(mouse, hit_bar) {
                                if apply_color_channel_at_x(cfg, id, ch, mouse[0], bar) {
                                    action.config_changed = true;
                                }
                                self.drag = Some(DragTarget::ColorChannel(id, ch));
                                return action;
                            }
                        }
                    }
                    RowKind::Action { id, .. } => {
                        if id == ControlId::ElytraClearRescan {
                            action.clear_elytra_cache = true;
                            self.set_status("Rescanning chunks...");
                        } else if id == ControlId::NewChunksClearCache {
                            action.clear_newchunks_cache = true;
                            self.set_status("NewChunks cache cleared");
                        } else if id == ControlId::BlockEspClearRescan {
                            action.clear_block_esp_cache = true;
                            self.set_status("Rescanning blocks...");
                        } else if id == ControlId::WaypointAddHere {
                            action.add_waypoint_here = true;
                        } else if id == ControlId::WaypointBackupNow {
                            action.backup_waypoints_now = true;
                        } else if id == ControlId::WaypointRestoreBackup {
                            action.restore_waypoints_backup = true;
                        }
                    }
                    RowKind::TextInput { id, .. } => {
                        self.focused_input = Some(id);
                    }
                    RowKind::WaypointItem { id, .. } => {
                        let (vis_btn, del_btn) = waypoint_item_buttons(rr);
                        if hit(mouse, del_btn) {
                            action.delete_waypoint_id = Some(id);
                        } else if hit(mouse, vis_btn) {
                            action.toggle_waypoint_id = Some(id);
                        }
                    }
                    RowKind::Info { .. } => {}
                }
                return action;
            }
            row_y += rh + ROW_GAP;
        }
        action
    }

    pub fn mouse_dragged(
        &mut self,
        mouse: [f32; 2],
        cfg: &mut SuiteConfig,
        ctx: PanelContext<'_>,
    ) -> PanelAction {
        let mut action = PanelAction {
            consumed: true,
            ..PanelAction::default()
        };
        let Some(drag) = self.drag else {
            return action;
        };

        match drag {
            DragTarget::Plate {
                category,
                grab_offset,
            } => {
                let sw = self.last_screen_size[0].max(320.0);
                let sh = self.last_screen_size[1].max(240.0);
                let pw = plate_width_for_screen(self.last_screen_size);
                let nx = (mouse[0] - grab_offset[0]).clamp(4.0, (sw - pw - 4.0).max(4.0));
                let ny = (mouse[1] - grab_offset[1]).clamp(
                    TOPBAR_H + 4.0,
                    (sh - BOTTOMBAR_H - PLATE_HEADER_H - 4.0).max(TOPBAR_H + 4.0),
                );
                self.plates[category.index()].pos = [nx.floor(), ny.floor()];
                return action;
            }
            DragTarget::Slider(_) | DragTarget::ColorChannel(_, _) => {}
        }

        let Some(tab) = self.open_settings else {
            return action;
        };
        let m = ModalRects::compute(self.last_screen_size);
        let rows = build_rows(tab, cfg, ctx, &self.waypoint_name_draft, self.focused_input);
        let mut row_y = m.viewport[1] - self.settings_scroll;
        for row in rows {
            let rh = row.height();
            let rr = [m.content_x, row_y, m.content_w, rh];
            match (drag, &row) {
                (DragTarget::Slider(target), RowKind::Slider { id, .. }) if target == *id => {
                    let track = slider_track_rect(rr);
                    if apply_slider_at_x(cfg, *id, mouse[0], track) {
                        action.config_changed = true;
                    }
                    return action;
                }
                (DragTarget::ColorChannel(target, ch), RowKind::Color { id, .. })
                    if target == *id =>
                {
                    let bar = color_channel_rect(rr, ch);
                    if apply_color_channel_at_x(cfg, *id, ch, mouse[0], bar) {
                        action.config_changed = true;
                    }
                    return action;
                }
                _ => {}
            }
            row_y += rh + ROW_GAP;
        }
        action
    }

    pub fn mouse_released(&mut self) -> PanelAction {
        self.drag = None;
        PanelAction {
            consumed: true,
            ..PanelAction::default()
        }
    }

    pub fn mouse_scrolled(
        &mut self,
        mouse: [f32; 2],
        scroll_y: f64,
        cfg: &SuiteConfig,
        ctx: PanelContext<'_>,
    ) -> PanelAction {
        if let Some(tab) = self.open_settings {
            let m = ModalRects::compute(self.last_screen_size);
            let total_h = rows_total_height(&build_rows(
                tab,
                cfg,
                ctx,
                &self.waypoint_name_draft,
                self.focused_input,
            ));
            let max_scroll = (total_h - m.viewport[3]).max(0.0);
            self.settings_scroll =
                (self.settings_scroll - (scroll_y as f32) * 18.0).clamp(0.0, max_scroll);
        } else {
            let z_rev = [
                self.z_order[3],
                self.z_order[2],
                self.z_order[1],
                self.z_order[0],
            ];
            for category in z_rev {
                let geom = self.plate_geom(category, self.last_screen_size);
                if hit(mouse, geom.outer) {
                    let plate = &mut self.plates[category.index()];
                    plate.scroll =
                        (plate.scroll - (scroll_y as f32) * 16.0).clamp(0.0, geom.max_scroll);
                    break;
                }
            }
        }
        PanelAction {
            consumed: true,
            ..PanelAction::default()
        }
    }
}

fn entry_label(entry: PlateEntry) -> &'static str {
    match entry {
        PlateEntry::Module(tab) => tab.label(),
        PlateEntry::SafeMode => "Safe Mode",
        PlateEntry::SmoothMonoFont => "Mono Font",
        PlateEntry::ChatFeedback => "Chat Feedback",
        PlateEntry::OpenClientInfo => "Keybinds & Info",
    }
}

fn entry_active(entry: PlateEntry, cfg: &SuiteConfig, freecam_active: bool) -> bool {
    match entry {
        PlateEntry::Module(tab) => tab.enabled_indicator(cfg, freecam_active).unwrap_or(false),
        PlateEntry::SafeMode => cfg.safe_mode,
        PlateEntry::SmoothMonoFont => cfg.smooth_mono_font,
        PlateEntry::ChatFeedback => cfg.chat_feedback,
        PlateEntry::OpenClientInfo => false,
    }
}

fn entry_locked(entry: PlateEntry, safe_mode: bool) -> bool {
    match entry {
        PlateEntry::Module(tab) => tab.is_blocked_by_safe_mode(safe_mode),
        PlateEntry::SafeMode
        | PlateEntry::SmoothMonoFont
        | PlateEntry::ChatFeedback
        | PlateEntry::OpenClientInfo => false,
    }
}

fn entry_settings_tab(entry: PlateEntry) -> Option<Tab> {
    match entry {
        PlateEntry::Module(tab) => Some(tab),
        PlateEntry::OpenClientInfo
        | PlateEntry::SafeMode
        | PlateEntry::SmoothMonoFont
        | PlateEntry::ChatFeedback => Some(Tab::General),
    }
}

fn entry_hotkey_badge(entry: PlateEntry, kb: &SuiteKeybinds) -> Option<String> {
    match entry {
        PlateEntry::Module(tab) => tab.hotkey_badge(kb),
        PlateEntry::SafeMode => {
            let b = kb.safe_mode.badge();
            if b == "---" { None } else { Some(b) }
        }
        PlateEntry::SmoothMonoFont | PlateEntry::ChatFeedback | PlateEntry::OpenClientInfo => None,
    }
}

fn toggle_row(id: ControlId, label: impl Into<String>, value: bool, safe_mode: bool) -> RowKind {
    let locked = safe_mode && id.is_non_render_enable();
    RowKind::Toggle {
        id,
        label: if locked {
            format!("{} [SAFE]", label.into())
        } else {
            label.into()
        },
        value: if locked { false } else { value },
        locked,
    }
}

fn build_rows(
    tab: Tab,
    cfg: &SuiteConfig,
    ctx: PanelContext<'_>,
    wp_draft: &str,
    focused_input: Option<ControlId>,
) -> Vec<RowKind> {
    let kb = ctx.keybinds;
    let safe = cfg.safe_mode;
    match tab {
        Tab::General => vec![
            toggle_row(
                ControlId::SafeMode,
                format!("Safe Mode (Render Tweaks Only) [{}]", kb.safe_mode.badge()),
                cfg.safe_mode,
                false,
            ),
            toggle_row(
                ControlId::SmoothMonoFont,
                "Smooth Monospace GUI Font",
                cfg.smooth_mono_font,
                false,
            ),
            toggle_row(
                ControlId::ChatFeedback,
                "Chat Toggle Messages",
                cfg.chat_feedback,
                false,
            ),
            RowKind::Info {
                label: "ClickGUI Key",
                value: kb.menu.full_name(),
            },
            RowKind::Info {
                label: "Zoom Key",
                value: kb.zoom.full_name(),
            },
            RowKind::Info {
                label: "Safe Mode Key",
                value: kb.safe_mode.full_name(),
            },
            RowKind::Info {
                label: "Render Hotkeys",
                value: format!(
                    "{} / {} / {} / {} / {} / {} / {} / {} / {} / {} / {}",
                    kb.xray.badge(),
                    kb.gamma.badge(),
                    kb.nofog.badge(),
                    kb.esp.badge(),
                    kb.mob_esp.badge(),
                    kb.block_esp.badge(),
                    kb.chunk_borders.badge(),
                    kb.waypoints.badge(),
                    kb.elytra.badge(),
                    kb.newchunks.badge(),
                    kb.freecam.badge(),
                ),
            },
            RowKind::Info {
                label: "Quick Add Waypoint",
                value: kb.waypoint_add.full_name(),
            },
            RowKind::Info {
                label: "Movement Hotkeys",
                value: format!(
                    "{} / {} / {}",
                    kb.timer.badge(),
                    kb.scaffold.badge(),
                    kb.boatfly.badge(),
                ),
            },
            RowKind::Info {
                label: "Interaction Hotkeys",
                value: format!(
                    "{} / {} / {}",
                    kb.autoclicker.badge(),
                    kb.autofish.badge(),
                    kb.bridging.badge(),
                ),
            },
            RowKind::Info {
                label: "Rebind Keys",
                value: "Options -> Controls -> Souvenir".to_owned(),
            },
            RowKind::Info {
                label: "Config File",
                value: format!("config/{CONFIG_FILE_NAME}"),
            },
            RowKind::Info {
                label: "Waypoints File",
                value: format!("config/{WAYPOINTS_FILE}"),
            },
            RowKind::Info {
                label: "Coords Backup",
                value: format!("config/{COORDS_BACKUP_FILE}"),
            },
        ],
        Tab::XRay => vec![
            toggle_row(
                ControlId::XRayEnabled,
                format!("Enable X-Ray [{}]", kb.xray.badge()),
                cfg.xray.enabled,
                safe,
            ),
            toggle_row(
                ControlId::XRayValuableOres,
                "Valuable Ores (Diamond/Gold/Debris)",
                cfg.xray.show_valuable_ores,
                safe,
            ),
            toggle_row(
                ControlId::XRayCommonOres,
                "Common Ores (Iron/Coal/Copper)",
                cfg.xray.show_common_ores,
                safe,
            ),
            toggle_row(
                ControlId::XRaySpawners,
                "Spawners, Vaults & Sculk Shriekers",
                cfg.xray.show_spawners,
                safe,
            ),
            toggle_row(
                ControlId::XRayContainers,
                "Containers & Loot",
                cfg.xray.show_containers,
                safe,
            ),
            toggle_row(
                ControlId::XRayPortals,
                "Portals & Rare Utility",
                cfg.xray.show_portals,
                safe,
            ),
            toggle_row(
                ControlId::XRayFluids,
                "Fluids (Water / Lava)",
                cfg.xray.show_fluids,
                safe,
            ),
            toggle_row(
                ControlId::XRayRedstone,
                "Redstone & Rails",
                cfg.xray.show_redstone,
                safe,
            ),
            toggle_row(
                ControlId::XRayStructures,
                "Structure Hints",
                cfg.xray.show_structures,
                safe,
            ),
        ],
        Tab::Gamma => vec![
            toggle_row(
                ControlId::GammaEnabled,
                format!("Enable Gamma [{}]", kb.gamma.badge()),
                cfg.gamma.enabled,
                safe,
            ),
            toggle_row(
                ControlId::GammaFullbright,
                "Pure Fullbright Lightmap",
                cfg.gamma.fullbright,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::GammaLevel,
                label: "Brightness Multiplier",
                min: GAMMA_MIN,
                max: GAMMA_MAX,
                step: GAMMA_STEP,
                value: f64::from(cfg.gamma.level),
                format: SliderFormat::Multiplier,
            },
        ],
        Tab::NoFog => vec![
            toggle_row(
                ControlId::NoFogEnabled,
                format!("Enable NoFog [{}]", kb.nofog.badge()),
                cfg.nofog.enabled,
                safe,
            ),
            toggle_row(
                ControlId::NoFogAtmospheric,
                "Clear Atmospheric / Distance Fog",
                cfg.nofog.atmospheric,
                safe,
            ),
            toggle_row(
                ControlId::NoFogWater,
                "Clear Underwater Fog",
                cfg.nofog.water,
                safe,
            ),
            toggle_row(
                ControlId::NoFogLava,
                "Clear Lava Fog",
                cfg.nofog.lava,
                safe,
            ),
            toggle_row(
                ControlId::NoFogPowderSnow,
                "Clear Powder Snow Fog",
                cfg.nofog.powder_snow,
                safe,
            ),
        ],
        Tab::Esp => vec![
            toggle_row(
                ControlId::EspEnabled,
                format!("Enable Player ESP [{}]", kb.esp.badge()),
                cfg.esp.enabled,
                safe,
            ),
            toggle_row(
                ControlId::EspOutline,
                "Glowing Player Outlines",
                cfg.esp.show_outline,
                safe,
            ),
            toggle_row(
                ControlId::EspShowSelf,
                "Show Self (F5 / Freecam)",
                cfg.esp.show_self,
                safe,
            ),
            toggle_row(
                ControlId::EspInheritNickColor,
                "Inherit Nickname / Team Color",
                cfg.esp.inherit_nick_color,
                safe,
            ),
            toggle_row(
                ControlId::EspNameTags,
                "Force Player Name Tags",
                cfg.esp.force_nametags,
                safe,
            ),
            toggle_row(
                ControlId::EspTracers,
                "Crosshair Tracers",
                cfg.esp.show_tracers,
                safe,
            ),
            toggle_row(
                ControlId::EspBox,
                "3D Bounding Boxes (Optional)",
                cfg.esp.show_box,
                safe,
            ),
            toggle_row(
                ControlId::EspFill,
                "Translucent Box Fill (Optional)",
                cfg.esp.show_fill,
                safe,
            ),
            toggle_row(
                ControlId::EspThroughWalls,
                "Render Boxes/Tracers Through Walls",
                cfg.esp.through_walls,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::EspRange,
                label: "Max Range",
                min: ESP_MIN_RANGE,
                max: ESP_MAX_RANGE,
                step: ESP_RANGE_STEP,
                value: cfg.esp.range,
                format: SliderFormat::Blocks,
            },
            RowKind::Slider {
                id: ControlId::EspLineWidth,
                label: "Line Width",
                min: ESP_MIN_LINE_WIDTH,
                max: ESP_MAX_LINE_WIDTH,
                step: ESP_LINE_WIDTH_STEP,
                value: f64::from(cfg.esp.line_width),
                format: SliderFormat::LineWidth,
            },
            RowKind::Slider {
                id: ControlId::EspFillAlpha,
                label: "Fill Opacity",
                min: ESP_MIN_FILL_ALPHA,
                max: ESP_MAX_FILL_ALPHA,
                step: ESP_FILL_ALPHA_STEP,
                value: f64::from(cfg.esp.fill_alpha),
                format: SliderFormat::Percent,
            },
            RowKind::Color {
                id: ControlId::EspColor,
                label: "Fallback Player Color",
                rgb: cfg.esp.color,
            },
            RowKind::Color {
                id: ControlId::EspSneakColor,
                label: "Fallback Sneaking Color",
                rgb: cfg.esp.sneak_color,
            },
        ],
        Tab::BlockEsp => vec![
            toggle_row(
                ControlId::BlockEspEnabled,
                format!("Enable Block ESP [{}]", kb.block_esp.badge()),
                cfg.block_esp.enabled,
                safe,
            ),
            toggle_row(
                ControlId::BlockEspSpawners,
                "Spawners, Trial Spawners & Vaults",
                cfg.block_esp.show_spawners,
                safe,
            ),
            toggle_row(
                ControlId::BlockEspChests,
                "Chests, Ender Chests, Barrels & Shulkers",
                cfg.block_esp.show_chests,
                safe,
            ),
            toggle_row(
                ControlId::BlockEspPortals,
                "End Portals, Gateways & Nether Portals",
                cfg.block_esp.show_portals,
                safe,
            ),
            toggle_row(
                ControlId::BlockEspSculk,
                "Sculk Shriekers & Ancient City",
                cfg.block_esp.show_sculk,
                safe,
            ),
            toggle_row(
                ControlId::BlockEspSpecial,
                "Rare (Beacons, Amethyst, Sus Sand, Creaking)",
                cfg.block_esp.show_special,
                safe,
            ),
            toggle_row(
                ControlId::BlockEspOres,
                "Valuable Ores (Diamond, Emerald, Debris)",
                cfg.block_esp.show_ores,
                safe,
            ),
            toggle_row(
                ControlId::BlockEspBox,
                "3D Wireframe Boxes",
                cfg.block_esp.show_box,
                safe,
            ),
            toggle_row(
                ControlId::BlockEspFill,
                "Translucent Box Fill",
                cfg.block_esp.show_fill,
                safe,
            ),
            toggle_row(
                ControlId::BlockEspTracers,
                "Crosshair Tracers (Nearest 24)",
                cfg.block_esp.show_tracers,
                safe,
            ),
            toggle_row(
                ControlId::BlockEspThroughWalls,
                "Render Through Walls",
                cfg.block_esp.through_walls,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::BlockEspRange,
                label: "Render Range",
                min: BLOCK_ESP_MIN_RANGE,
                max: BLOCK_ESP_MAX_RANGE,
                step: BLOCK_ESP_RANGE_STEP,
                value: cfg.block_esp.range,
                format: SliderFormat::Blocks,
            },
            RowKind::Slider {
                id: ControlId::BlockEspLineWidth,
                label: "Line Width",
                min: BLOCK_ESP_MIN_LINE_WIDTH,
                max: BLOCK_ESP_MAX_LINE_WIDTH,
                step: BLOCK_ESP_LINE_WIDTH_STEP,
                value: f64::from(cfg.block_esp.line_width),
                format: SliderFormat::LineWidth,
            },
            RowKind::Slider {
                id: ControlId::BlockEspFillAlpha,
                label: "Fill Opacity",
                min: BLOCK_ESP_MIN_FILL_ALPHA,
                max: BLOCK_ESP_MAX_FILL_ALPHA,
                step: BLOCK_ESP_FILL_ALPHA_STEP,
                value: f64::from(cfg.block_esp.fill_alpha),
                format: SliderFormat::Percent,
            },
            RowKind::Color {
                id: ControlId::BlockEspSpawnerColor,
                label: "Spawner / Vault Color",
                rgb: cfg.block_esp.spawner_color,
            },
            RowKind::Color {
                id: ControlId::BlockEspChestColor,
                label: "Chest / Storage Color",
                rgb: cfg.block_esp.chest_color,
            },
            RowKind::Color {
                id: ControlId::BlockEspPortalColor,
                label: "Portal Color",
                rgb: cfg.block_esp.portal_color,
            },
            RowKind::Color {
                id: ControlId::BlockEspSculkColor,
                label: "Sculk / Ancient City Color",
                rgb: cfg.block_esp.sculk_color,
            },
            RowKind::Color {
                id: ControlId::BlockEspSpecialColor,
                label: "Rare / Special Color",
                rgb: cfg.block_esp.special_color,
            },
            RowKind::Color {
                id: ControlId::BlockEspOreColor,
                label: "Valuable Ore Color",
                rgb: cfg.block_esp.ore_color,
            },
            RowKind::Action {
                id: ControlId::BlockEspClearRescan,
                label: "Scanned Block Cache",
                button_text: "Clear & Rescan",
            },
            RowKind::Info {
                label: "Tracked Blocks",
                value: format!("{} active", ctx.block_esp_count),
            },
        ],
        Tab::Waypoints => {
            let mut rows = vec![
                toggle_row(
                    ControlId::WaypointsEnabled,
                    format!("Enable Waypoints [{}]", kb.waypoints.badge()),
                    cfg.waypoints.enabled,
                    safe,
                ),
                RowKind::TextInput {
                    id: ControlId::WaypointNameInput,
                    label: "New Waypoint Name (Enter to add)",
                    value: wp_draft.to_owned(),
                    placeholder: "Click to type name (or auto-number)...",
                    focused: focused_input == Some(ControlId::WaypointNameInput),
                },
                RowKind::Action {
                    id: ControlId::WaypointAddHere,
                    label: "Save Current Coordinates",
                    button_text: "Add Here",
                },
                RowKind::Action {
                    id: ControlId::WaypointBackupNow,
                    label: "Snapshot Coords Backup",
                    button_text: "Backup Now",
                },
                RowKind::Action {
                    id: ControlId::WaypointRestoreBackup,
                    label: "Recover From Backup File",
                    button_text: "Restore",
                },
                RowKind::Info {
                    label: "Active World",
                    value: ctx.waypoint_world_label.to_owned(),
                },
                RowKind::Info {
                    label: "Saved Waypoints",
                    value: format!(
                        "{} shown / {} total",
                        ctx.waypoints.len(),
                        ctx.waypoint_total_count
                    ),
                },
            ];

            if ctx.waypoints.is_empty() {
                rows.push(RowKind::Info {
                    label: "List",
                    value: format!(
                        "Empty - press [{}] or type .wp add <name>",
                        kb.waypoint_add.badge()
                    ),
                });
            } else {
                for wp in ctx.waypoints {
                    rows.push(RowKind::WaypointItem {
                        id: wp.id,
                        name: wp.name.clone(),
                        dim_tag: wp.dim_tag,
                        coords: wp.coords.clone(),
                        dist: wp.dist.clone(),
                        color: wp.color,
                        visible: wp.visible,
                    });
                }
            }

            rows.extend([
                toggle_row(
                    ControlId::WaypointsLabels,
                    "3D Floating Name Labels",
                    cfg.waypoints.show_labels,
                    safe,
                ),
                toggle_row(
                    ControlId::WaypointsCoords,
                    "Show X/Y/Z Coords in Labels",
                    cfg.waypoints.show_coords,
                    safe,
                ),
                toggle_row(
                    ControlId::WaypointsBeacon,
                    "Vertical Beacon Beams",
                    cfg.waypoints.show_beacon,
                    safe,
                ),
                toggle_row(
                    ControlId::WaypointsBox,
                    "3D Block Marker Boxes",
                    cfg.waypoints.show_box,
                    safe,
                ),
                toggle_row(
                    ControlId::WaypointsTracers,
                    "Crosshair Tracer Lines",
                    cfg.waypoints.show_tracers,
                    safe,
                ),
                toggle_row(
                    ControlId::WaypointsThroughWalls,
                    "See Through Walls",
                    cfg.waypoints.through_walls,
                    safe,
                ),
                toggle_row(
                    ControlId::WaypointsCurrentWorldOnly,
                    "Current World / Server Only",
                    cfg.waypoints.current_world_only,
                    safe,
                ),
                toggle_row(
                    ControlId::WaypointsNetherSync,
                    "Nether / Overworld Sync (x8)",
                    cfg.waypoints.nether_sync,
                    safe,
                ),
                toggle_row(
                    ControlId::WaypointsAutoDeath,
                    "Auto Death Waypoint",
                    cfg.waypoints.auto_death,
                    safe,
                ),
                RowKind::Slider {
                    id: ControlId::WaypointsMaxDistance,
                    label: "Max Render Distance",
                    min: WP_MIN_DISTANCE,
                    max: WP_MAX_DISTANCE,
                    step: 250.0,
                    value: cfg.waypoints.max_distance,
                    format: SliderFormat::MaxDistance,
                },
                RowKind::Slider {
                    id: ControlId::WaypointsLineWidth,
                    label: "Line Width",
                    min: f64::from(WP_MIN_LINE_WIDTH),
                    max: f64::from(WP_MAX_LINE_WIDTH),
                    step: 0.5,
                    value: f64::from(cfg.waypoints.line_width),
                    format: SliderFormat::LineWidth,
                },
                RowKind::Color {
                    id: ControlId::WaypointsDefaultColor,
                    label: "New Waypoint Color",
                    rgb: cfg.waypoints.default_color,
                },
                RowKind::Info {
                    label: "Waypoints DB",
                    value: format!("config/{WAYPOINTS_FILE}"),
                },
                RowKind::Info {
                    label: "Coords Backup",
                    value: format!("config/{COORDS_BACKUP_FILE}"),
                },
                RowKind::Info {
                    label: "Chat Commands",
                    value: ".wp add|del|list|backup|restore".to_owned(),
                },
            ]);
            rows
        }
        Tab::Elytra => vec![
            toggle_row(
                ControlId::ElytraEnabled,
                format!("Enable Elytra Finder [{}]", kb.elytra.badge()),
                cfg.elytra.enabled,
                safe,
            ),
            toggle_row(
                ControlId::ElytraEndOnly,
                "Only Active in The End",
                cfg.elytra.end_only,
                safe,
            ),
            toggle_row(
                ControlId::ElytraShowElytra,
                "Detect Elytra Item Frames",
                cfg.elytra.show_elytra,
                safe,
            ),
            toggle_row(
                ControlId::ElytraShowShips,
                "Detect End Ships (Dragon Head)",
                cfg.elytra.show_ships,
                safe,
            ),
            toggle_row(
                ControlId::ElytraShowCities,
                "Detect End Cities (Purpur)",
                cfg.elytra.show_cities,
                safe,
            ),
            toggle_row(
                ControlId::ElytraShowPredicted,
                "Seed Predictor (Unloaded Cities)",
                cfg.elytra.show_predicted,
                safe,
            ),
            toggle_row(
                ControlId::ElytraBox,
                "3D Highlight Boxes",
                cfg.elytra.show_box,
                safe,
            ),
            toggle_row(
                ControlId::ElytraBeacon,
                "Sky Beacon Beams (Far-Projected)",
                cfg.elytra.show_beacon,
                safe,
            ),
            toggle_row(
                ControlId::ElytraTracers,
                "3D Crosshair Tracers",
                cfg.elytra.show_tracers,
                safe,
            ),
            toggle_row(
                ControlId::ElytraHud,
                "On-Screen HUD Radar",
                cfg.elytra.show_hud,
                safe,
            ),
            toggle_row(
                ControlId::ElytraChatAlerts,
                "Chat Discovery Alerts",
                cfg.elytra.chat_alerts,
                safe,
            ),
            toggle_row(
                ControlId::ElytraThroughWalls,
                "Render Through Walls",
                cfg.elytra.through_walls,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::ElytraRange,
                label: "Max Range (Scan + Seed Radar)",
                min: ELYTRA_MIN_RANGE,
                max: ELYTRA_MAX_RANGE,
                step: ELYTRA_RANGE_STEP,
                value: cfg.elytra.range,
                format: SliderFormat::Blocks,
            },
            RowKind::Slider {
                id: ControlId::ElytraLineWidth,
                label: "Line Width",
                min: ELYTRA_MIN_LINE_WIDTH,
                max: ELYTRA_MAX_LINE_WIDTH,
                step: ELYTRA_LINE_WIDTH_STEP,
                value: f64::from(cfg.elytra.line_width),
                format: SliderFormat::LineWidth,
            },
            RowKind::Color {
                id: ControlId::ElytraColor,
                label: "Elytra Frame Color",
                rgb: cfg.elytra.elytra_color,
            },
            RowKind::Color {
                id: ControlId::ElytraShipColor,
                label: "End Ship Color",
                rgb: cfg.elytra.ship_color,
            },
            RowKind::Color {
                id: ControlId::ElytraCityColor,
                label: "End City Color",
                rgb: cfg.elytra.city_color,
            },
            RowKind::Action {
                id: ControlId::ElytraClearRescan,
                label: "Discovered Sites Cache",
                button_text: "Clear & Rescan",
            },
            RowKind::Info {
                label: "Seed Status",
                value: ctx.elytra_seed_status.to_owned(),
            },
        ],
        Tab::NewChunks => vec![
            toggle_row(
                ControlId::NewChunksEnabled,
                format!("Enable NewChunks [{}]", kb.newchunks.badge()),
                cfg.newchunks.enabled,
                safe,
            ),
            toggle_row(
                ControlId::NewChunksShowNew,
                "Highlight New Chunks (Flowing Updates)",
                cfg.newchunks.show_new,
                safe,
            ),
            toggle_row(
                ControlId::NewChunksShowOld,
                "Highlight Old Chunks (Pre-Existing Flow)",
                cfg.newchunks.show_old,
                safe,
            ),
            toggle_row(
                ControlId::NewChunksFollowPlayerY,
                "Follow Player Y Level",
                cfg.newchunks.follow_player_y,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::NewChunksRenderY,
                label: "Fixed Render Y (When Follow Off)",
                min: NEWCHUNKS_MIN_Y,
                max: NEWCHUNKS_MAX_Y,
                step: NEWCHUNKS_Y_STEP,
                value: cfg.newchunks.render_y,
                format: SliderFormat::YLevel,
            },
            toggle_row(
                ControlId::NewChunksFill,
                "Translucent Chunk Fill",
                cfg.newchunks.show_fill,
                safe,
            ),
            toggle_row(
                ControlId::NewChunksOutline,
                "Chunk Perimeter Outline",
                cfg.newchunks.show_outline,
                safe,
            ),
            toggle_row(
                ControlId::NewChunksThroughWalls,
                "Render Through Walls",
                cfg.newchunks.through_walls,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::NewChunksRange,
                label: "Render Range",
                min: NEWCHUNKS_MIN_RANGE,
                max: NEWCHUNKS_MAX_RANGE,
                step: NEWCHUNKS_RANGE_STEP,
                value: cfg.newchunks.range,
                format: SliderFormat::Blocks,
            },
            RowKind::Slider {
                id: ControlId::NewChunksFillAlpha,
                label: "Fill Opacity",
                min: NEWCHUNKS_MIN_FILL_ALPHA,
                max: NEWCHUNKS_MAX_FILL_ALPHA,
                step: NEWCHUNKS_FILL_ALPHA_STEP,
                value: f64::from(cfg.newchunks.fill_alpha),
                format: SliderFormat::Percent,
            },
            RowKind::Slider {
                id: ControlId::NewChunksLineWidth,
                label: "Line Width",
                min: NEWCHUNKS_MIN_LINE_WIDTH,
                max: NEWCHUNKS_MAX_LINE_WIDTH,
                step: NEWCHUNKS_LINE_WIDTH_STEP,
                value: f64::from(cfg.newchunks.line_width),
                format: SliderFormat::LineWidth,
            },
            RowKind::Color {
                id: ControlId::NewChunksNewColor,
                label: "New Chunk Color",
                rgb: cfg.newchunks.new_color,
            },
            RowKind::Color {
                id: ControlId::NewChunksOldColor,
                label: "Old Chunk Color",
                rgb: cfg.newchunks.old_color,
            },
            RowKind::Action {
                id: ControlId::NewChunksClearCache,
                label: "Tracked Chunk Cache",
                button_text: "Clear Cache",
            },
            RowKind::Info {
                label: "Tracked Chunks",
                value: format!(
                    "{} new / {} old",
                    ctx.newchunks_counts.0, ctx.newchunks_counts.1
                ),
            },
        ],
        Tab::Freecam => vec![
            toggle_row(
                ControlId::FreecamActive,
                format!("Freecam Active [{}]", kb.freecam.badge()),
                ctx.freecam_active,
                safe,
            ),
            toggle_row(
                ControlId::FreecamNoclip,
                "Noclip (Fly Through Blocks)",
                cfg.freecam.noclip,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::FreecamSpeed,
                label: "Flight Speed",
                min: freecam::MIN_SPEED,
                max: freecam::MAX_SPEED,
                step: freecam::SPEED_STEP,
                value: cfg.freecam.speed,
                format: SliderFormat::Multiplier,
            },
        ],
        Tab::MobEsp => vec![
            toggle_row(
                ControlId::MobEspEnabled,
                format!("Enable Mob ESP [{}]", kb.mob_esp.badge()),
                cfg.mob_esp.enabled,
                safe,
            ),
            toggle_row(
                ControlId::MobEspHostile,
                "Hostile Mobs (Creepers, Zombies, etc.)",
                cfg.mob_esp.show_hostile,
                safe,
            ),
            toggle_row(
                ControlId::MobEspBosses,
                "Bosses (Warden, Wither, Dragon, Elder)",
                cfg.mob_esp.show_bosses,
                safe,
            ),
            toggle_row(
                ControlId::MobEspPassive,
                "Passive & Friendly Mobs (Villagers, Animals)",
                cfg.mob_esp.show_passive,
                safe,
            ),
            toggle_row(
                ControlId::MobEspItems,
                "Dropped Items / Loot",
                cfg.mob_esp.show_items,
                safe,
            ),
            toggle_row(
                ControlId::MobEspOutline,
                "Glowing Mob Outlines",
                cfg.mob_esp.show_outline,
                safe,
            ),
            toggle_row(
                ControlId::MobEspBox,
                "3D Bounding Boxes",
                cfg.mob_esp.show_box,
                safe,
            ),
            toggle_row(
                ControlId::MobEspFill,
                "Translucent Box Fill",
                cfg.mob_esp.show_fill,
                safe,
            ),
            toggle_row(
                ControlId::MobEspTracers,
                "Crosshair Tracers",
                cfg.mob_esp.show_tracers,
                safe,
            ),
            toggle_row(
                ControlId::MobEspThroughWalls,
                "Render Through Walls",
                cfg.mob_esp.through_walls,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::MobEspRange,
                label: "Max Range",
                min: MOB_ESP_MIN_RANGE,
                max: MOB_ESP_MAX_RANGE,
                step: MOB_ESP_RANGE_STEP,
                value: cfg.mob_esp.range,
                format: SliderFormat::Blocks,
            },
            RowKind::Slider {
                id: ControlId::MobEspLineWidth,
                label: "Line Width",
                min: MOB_ESP_MIN_LINE_WIDTH,
                max: MOB_ESP_MAX_LINE_WIDTH,
                step: MOB_ESP_LINE_WIDTH_STEP,
                value: f64::from(cfg.mob_esp.line_width),
                format: SliderFormat::LineWidth,
            },
            RowKind::Slider {
                id: ControlId::MobEspFillAlpha,
                label: "Fill Opacity",
                min: MOB_ESP_MIN_FILL_ALPHA,
                max: MOB_ESP_MAX_FILL_ALPHA,
                step: MOB_ESP_FILL_ALPHA_STEP,
                value: f64::from(cfg.mob_esp.fill_alpha),
                format: SliderFormat::Percent,
            },
            RowKind::Color {
                id: ControlId::MobEspHostileColor,
                label: "Hostile Mob Color",
                rgb: cfg.mob_esp.hostile_color,
            },
            RowKind::Color {
                id: ControlId::MobEspBossColor,
                label: "Boss Mob Color",
                rgb: cfg.mob_esp.boss_color,
            },
            RowKind::Color {
                id: ControlId::MobEspPassiveColor,
                label: "Passive Mob Color",
                rgb: cfg.mob_esp.passive_color,
            },
            RowKind::Color {
                id: ControlId::MobEspItemColor,
                label: "Dropped Item Color",
                rgb: cfg.mob_esp.item_color,
            },
        ],
        Tab::ChunkBorders => vec![
            toggle_row(
                ControlId::ChunkBordersEnabled,
                format!("Enable Chunk Borders [{}]", kb.chunk_borders.badge()),
                cfg.chunk_borders.enabled,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::ChunkBordersRadius,
                label: "Neighbor Chunk Radius",
                min: f64::from(CHUNK_BORDERS_MIN_RADIUS),
                max: f64::from(CHUNK_BORDERS_MAX_RADIUS),
                step: 1.0,
                value: f64::from(cfg.chunk_borders.radius),
                format: SliderFormat::Chunks,
            },
            toggle_row(
                ControlId::ChunkBordersSections,
                "16-Block Y Section Rings",
                cfg.chunk_borders.show_sections,
                safe,
            ),
            toggle_row(
                ControlId::ChunkBordersSubgrid,
                "4-Block Sub-Grid Lines",
                cfg.chunk_borders.show_subgrid,
                safe,
            ),
            toggle_row(
                ControlId::ChunkBordersThroughWalls,
                "See Through Terrain",
                cfg.chunk_borders.through_walls,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::ChunkBordersLineWidth,
                label: "Line Width",
                min: CHUNK_BORDERS_MIN_LINE_WIDTH,
                max: CHUNK_BORDERS_MAX_LINE_WIDTH,
                step: CHUNK_BORDERS_LINE_WIDTH_STEP,
                value: f64::from(cfg.chunk_borders.line_width),
                format: SliderFormat::LineWidth,
            },
            RowKind::Color {
                id: ControlId::ChunkBordersCornerColor,
                label: "Chunk Corner Pillar Color",
                rgb: cfg.chunk_borders.corner_color,
            },
            RowKind::Color {
                id: ControlId::ChunkBordersBorderColor,
                label: "Section & Neighbor Color",
                rgb: cfg.chunk_borders.border_color,
            },
            RowKind::Color {
                id: ControlId::ChunkBordersSubgridColor,
                label: "Sub-Grid Line Color",
                rgb: cfg.chunk_borders.subgrid_color,
            },
        ],
        Tab::Zoom => vec![
            toggle_row(
                ControlId::ZoomEnabled,
                format!("Enable Zoom [{}]", kb.zoom.badge()),
                cfg.zoom.enabled,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::ZoomFactor,
                label: "Zoom Magnification",
                min: ZOOM_MIN_FACTOR,
                max: ZOOM_MAX_FACTOR,
                step: ZOOM_FACTOR_STEP,
                value: cfg.zoom.factor,
                format: SliderFormat::Multiplier,
            },
            toggle_row(
                ControlId::ZoomSmooth,
                "Smooth FOV Interpolation",
                cfg.zoom.smooth,
                safe,
            ),
            toggle_row(
                ControlId::ZoomScrollZoom,
                "Scroll Wheel Zoom Adjust",
                cfg.zoom.scroll_zoom,
                safe,
            ),
            toggle_row(
                ControlId::ZoomToggleMode,
                "Toggle Mode (Off = Hold Key)",
                cfg.zoom.toggle_mode,
                safe,
            ),
            toggle_row(
                ControlId::ZoomScaleSens,
                "Scale Mouse Sensitivity",
                cfg.zoom.scale_sensitivity,
                safe,
            ),
            RowKind::Info {
                label: "Bound Key",
                value: kb.zoom.full_name(),
            },
        ],
        Tab::ShulkerView => vec![
            toggle_row(
                ControlId::ShulkerViewEnabled,
                "Enable Shulker View Preview",
                cfg.shulker_view.enabled,
                safe,
            ),
            toggle_row(
                ControlId::ShulkerViewShowEmpty,
                "Preview Empty Shulker Boxes",
                cfg.shulker_view.show_empty,
                safe,
            ),
            toggle_row(
                ControlId::ShulkerViewDecorations,
                "Show Item Counts & Durability Bars",
                cfg.shulker_view.show_decorations,
                safe,
            ),
            toggle_row(
                ControlId::ShulkerViewColorTint,
                "Tint Accent With Shulker Color",
                cfg.shulker_view.color_tint,
                safe,
            ),
            RowKind::Info {
                label: "Usage",
                value: "Hover any Shulker Box in inventory".to_owned(),
            },
        ],
        Tab::BetterTooltips => vec![
            toggle_row(
                ControlId::BetterTooltipsEnabled,
                "Enable Better Item Tooltips",
                cfg.better_tooltips.enabled,
                safe,
            ),
            toggle_row(
                ControlId::BetterTooltipsDurability,
                "Exact Durability & % (Color Coded)",
                cfg.better_tooltips.show_durability,
                safe,
            ),
            toggle_row(
                ControlId::BetterTooltipsFood,
                "Food Hunger & Saturation Values",
                cfg.better_tooltips.show_food,
                safe,
            ),
            toggle_row(
                ControlId::BetterTooltipsBurnTime,
                "Furnace Fuel Burn Time & Items",
                cfg.better_tooltips.show_burn_time,
                safe,
            ),
            toggle_row(
                ControlId::BetterTooltipsCompost,
                "Composter Fill Chance %",
                cfg.better_tooltips.show_compost,
                safe,
            ),
            toggle_row(
                ControlId::BetterTooltipsRepairCost,
                "Anvil Prior Work Repair Cost",
                cfg.better_tooltips.show_repair_cost,
                safe,
            ),
            toggle_row(
                ControlId::BetterTooltipsStackInfo,
                "Max Stack Size, Item ID & Contents",
                cfg.better_tooltips.show_stack_info,
                safe,
            ),
        ],
        Tab::AutoClicker => vec![
            toggle_row(
                ControlId::AutoClickerEnabled,
                format!("Enable AutoClicker [{}]", kb.autoclicker.badge()),
                cfg.autoclicker.enabled,
                safe,
            ),
            toggle_row(
                ControlId::AutoClickerLeft,
                "Auto Attack (Left Click)",
                cfg.autoclicker.left_click,
                safe,
            ),
            toggle_row(
                ControlId::AutoClickerRight,
                "Auto Use / Place (Right Click)",
                cfg.autoclicker.right_click,
                safe,
            ),
            toggle_row(
                ControlId::AutoClickerHoldOnly,
                "Only Click While Button Held",
                cfg.autoclicker.hold_only,
                safe,
            ),
            toggle_row(
                ControlId::AutoClickerWeaponCooldown,
                "Sync Attack to 1.9+ Weapon Cooldown",
                cfg.autoclicker.weapon_cooldown,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::AutoClickerMinCps,
                label: "Min CPS",
                min: AUTOCLICK_MIN_CPS,
                max: AUTOCLICK_MAX_CPS,
                step: AUTOCLICK_CPS_STEP,
                value: cfg.autoclicker.min_cps,
                format: SliderFormat::Cps,
            },
            RowKind::Slider {
                id: ControlId::AutoClickerMaxCps,
                label: "Max CPS",
                min: AUTOCLICK_MIN_CPS,
                max: AUTOCLICK_MAX_CPS,
                step: AUTOCLICK_CPS_STEP,
                value: cfg.autoclicker.max_cps,
                format: SliderFormat::Cps,
            },
        ],
        Tab::Timer => vec![
            toggle_row(
                ControlId::TimerEnabled,
                format!("Enable Timer [{}]", kb.timer.badge()),
                cfg.timer.enabled,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::TimerSpeed,
                label: "Game Tick Speed",
                min: TIMER_MIN_SPEED,
                max: TIMER_MAX_SPEED,
                step: TIMER_SPEED_STEP,
                value: cfg.timer.speed,
                format: SliderFormat::Multiplier,
            },
            RowKind::Info {
                label: "Effective Rate",
                value: if !safe && cfg.timer.enabled {
                    format!("{:.1} TPS", 20.0 * cfg.timer.speed)
                } else {
                    "20.0 TPS (Vanilla)".to_owned()
                },
            },
        ],
        Tab::Scaffold => vec![
            toggle_row(
                ControlId::ScaffoldEnabled,
                format!("Enable Scaffold [{}]", kb.scaffold.badge()),
                cfg.scaffold.enabled,
                safe,
            ),
            toggle_row(
                ControlId::ScaffoldAutoSwitch,
                "Auto-Switch Hotbar Block",
                cfg.scaffold.auto_switch,
                safe,
            ),
            toggle_row(
                ControlId::ScaffoldSafeWalk,
                "Safe Walk (Sneak at Edges)",
                cfg.scaffold.safe_walk,
                safe,
            ),
            toggle_row(
                ControlId::ScaffoldTower,
                "Tower When Holding Space",
                cfg.scaffold.tower,
                safe,
            ),
            toggle_row(
                ControlId::ScaffoldKeepY,
                "Keep Y Level While Bridging",
                cfg.scaffold.keep_y,
                safe,
            ),
            toggle_row(
                ControlId::ScaffoldSwingHand,
                "Swing Hand on Place",
                cfg.scaffold.swing_hand,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::ScaffoldPlaceDelay,
                label: "Placement Cooldown",
                min: SCAFFOLD_MIN_DELAY,
                max: SCAFFOLD_MAX_DELAY,
                step: 1.0,
                value: f64::from(cfg.scaffold.place_delay),
                format: SliderFormat::Ticks,
            },
        ],
        Tab::BoatFly => vec![
            toggle_row(
                ControlId::BoatFlyEnabled,
                format!("Enable Boat Fly [{}]", kb.boatfly.badge()),
                cfg.boatfly.enabled,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::BoatFlyHSpeed,
                label: "Horizontal Speed",
                min: BOATFLY_MIN_H_SPEED,
                max: BOATFLY_MAX_H_SPEED,
                step: BOATFLY_H_SPEED_STEP,
                value: cfg.boatfly.horizontal_speed,
                format: SliderFormat::Speed,
            },
            RowKind::Slider {
                id: ControlId::BoatFlyVSpeed,
                label: "Vertical Speed",
                min: BOATFLY_MIN_V_SPEED,
                max: BOATFLY_MAX_V_SPEED,
                step: BOATFLY_V_SPEED_STEP,
                value: cfg.boatfly.vertical_speed,
                format: SliderFormat::Speed,
            },
            toggle_row(
                ControlId::BoatFlyHover,
                "Hover (Zero Gravity)",
                cfg.boatfly.hover,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::BoatFlyGlide,
                label: "Glide Fall Speed (Hover Off)",
                min: BOATFLY_MIN_GLIDE,
                max: BOATFLY_MAX_GLIDE,
                step: BOATFLY_GLIDE_STEP,
                value: cfg.boatfly.glide_speed,
                format: SliderFormat::Speed,
            },
            toggle_row(
                ControlId::BoatFlyLockYaw,
                "Lock Yaw to Camera (WASD Strafe)",
                cfg.boatfly.lock_yaw,
                safe,
            ),
            toggle_row(
                ControlId::BoatFlyAntiKick,
                "Anti-Kick (MP Vehicle Fly)",
                cfg.boatfly.anti_kick,
                safe,
            ),
            toggle_row(
                ControlId::BoatFlyCancelFall,
                "No Fall Damage on Landing",
                cfg.boatfly.cancel_fall,
                safe,
            ),
            RowKind::Info {
                label: "Controls",
                value: "WASD Move | Space Up | Ctrl Down".to_owned(),
            },
        ],
        Tab::AutoFish => vec![
            toggle_row(
                ControlId::AutoFishEnabled,
                format!("Enable AutoFish [{}]", kb.autofish.badge()),
                cfg.autofish.enabled,
                safe,
            ),
            toggle_row(
                ControlId::AutoFishRecast,
                "Auto-Recast After Catch",
                cfg.autofish.recast,
                safe,
            ),
            toggle_row(
                ControlId::AutoFishDetectMotion,
                "Bobber Motion Fallback",
                cfg.autofish.detect_motion,
                safe,
            ),
            toggle_row(
                ControlId::AutoFishProtectRod,
                "Protect Low-Durability Rod",
                cfg.autofish.protect_rod,
                safe,
            ),
            toggle_row(
                ControlId::AutoFishAntiAfk,
                "Anti-AFK (Subtle Left/Right)",
                cfg.autofish.anti_afk,
                safe,
            ),
            RowKind::Slider {
                id: ControlId::AutoFishAfkInterval,
                label: "Anti-AFK Interval",
                min: MIN_AFK_INTERVAL_SECS,
                max: MAX_AFK_INTERVAL_SECS,
                step: AFK_INTERVAL_STEP_SECS,
                value: f64::from(cfg.autofish.afk_interval_secs),
                format: SliderFormat::Seconds,
            },
            RowKind::Slider {
                id: ControlId::AutoFishReelDelay,
                label: "Reel Delay",
                min: MIN_REEL_DELAY,
                max: MAX_REEL_DELAY,
                step: 1.0,
                value: f64::from(cfg.autofish.reel_delay),
                format: SliderFormat::Ticks,
            },
            RowKind::Slider {
                id: ControlId::AutoFishRecastDelay,
                label: "Recast Delay",
                min: MIN_RECAST_DELAY,
                max: MAX_RECAST_DELAY,
                step: 1.0,
                value: f64::from(cfg.autofish.recast_delay),
                format: SliderFormat::Ticks,
            },
            RowKind::Slider {
                id: ControlId::AutoFishMinDurability,
                label: "Min Rod Durability",
                min: MIN_DURABILITY_LIMIT,
                max: MAX_DURABILITY_LIMIT,
                step: 1.0,
                value: f64::from(cfg.autofish.min_durability),
                format: SliderFormat::Durability,
            },
        ],
        Tab::Bridging => vec![
            toggle_row(
                ControlId::BridgingEnabled,
                format!("Enable Bridging Assist [{}]", kb.bridging.badge()),
                cfg.bridging_enabled,
                safe,
            ),
            RowKind::Info {
                label: "Mode",
                value: "Client-side (SP + MP)".to_owned(),
            },
        ],
    }
}

fn rows_total_height(rows: &[RowKind]) -> f32 {
    if rows.is_empty() {
        return 0.0;
    }
    rows.iter().map(|r| r.height()).sum::<f32>() + (rows.len().saturating_sub(1) as f32) * ROW_GAP
}

fn draw_button(
    canvas: &mut dyn PanelCanvas,
    rect: [f32; 4],
    label: &str,
    hovered: bool,
    hover_color: u32,
) {
    canvas.fill(rect, if hovered { hover_color } else { BTN_BG });
    let tw = canvas.text_width(label);
    let tx = rect[0] + ((rect[2] - tw) * 0.5).floor();
    let ty = rect[1] + ((rect[3] - 8.0) * 0.5).floor();
    canvas.text(label, [tx, ty], TEXT_PRIMARY, false);
}

fn draw_row(
    canvas: &mut dyn PanelCanvas,
    rect: [f32; 4],
    row: &RowKind,
    mouse: [f32; 2],
    hovered: bool,
) {
    let bg = match row {
        RowKind::Info { .. } => 0xAA12_1823,
        RowKind::Toggle { locked: true, .. } => 0xAA11_1620,
        _ if hovered => ROW_HOVER,
        _ => ROW_BG,
    };
    canvas.fill(rect, bg);

    match row {
        RowKind::Toggle {
            label,
            value,
            locked,
            ..
        } => {
            let ty = rect[1] + ((rect[3] - 8.0) * 0.5).floor();
            canvas.text(
                label,
                [rect[0] + 8.0, ty],
                if *locked {
                    SAFE_LOCK_COLOR
                } else {
                    TEXT_PRIMARY
                },
                false,
            );

            let pill_w = 28.0;
            let pill_h = 12.0;
            let px = rect[0] + rect[2] - pill_w - 8.0;
            let py = rect[1] + ((rect[3] - pill_h) * 0.5).floor();
            let pill_col = if *locked {
                0xFF20_2836
            } else if *value {
                STATUS_ON
            } else {
                TRACK_BG
            };
            canvas.fill([px, py, pill_w, pill_h], pill_col);
            let knob_x = if *value && !*locked {
                px + pill_w - 10.0
            } else {
                px + 2.0
            };
            canvas.fill(
                [knob_x, py + 2.0, 8.0, 8.0],
                if *locked { TEXT_DIM } else { TEXT_PRIMARY },
            );
        }
        RowKind::Slider {
            label,
            min,
            max,
            value,
            format,
            ..
        } => {
            canvas.text(label, [rect[0] + 8.0, rect[1] + 5.0], TEXT_PRIMARY, false);
            let formatted = format.format(*value);
            let fw = canvas.text_width(&formatted);
            canvas.text(
                &formatted,
                [rect[0] + rect[2] - fw - 8.0, rect[1] + 5.0],
                ACCENT,
                false,
            );

            let track = slider_track_rect(rect);
            let ratio = ((*value - *min) / (*max - *min).max(1e-6)).clamp(0.0, 1.0) as f32;
            canvas.fill(track, TRACK_BG);
            let fill_w = (track[2] * ratio).max(0.0);
            if fill_w > 0.5 {
                canvas.fill([track[0], track[1], fill_w, track[3]], ACCENT);
            }
            let knob_x = (track[0] + fill_w - 3.0).clamp(track[0], track[0] + track[2] - 6.0);
            canvas.fill([knob_x, track[1] - 2.0, 6.0, track[3] + 4.0], TEXT_PRIMARY);
        }
        RowKind::Color { label, rgb, .. } => {
            let rgb = *rgb & 0x00FF_FFFF;
            canvas.text(label, [rect[0] + 8.0, rect[1] + 5.0], TEXT_PRIMARY, false);
            let hex = format!("#{rgb:06X}");
            let hw = canvas.text_width(&hex);
            let swatch_x = rect[0] + rect[2] - 22.0;
            canvas.fill([swatch_x - 1.0, rect[1] + 4.0, 16.0, 11.0], PANEL_BORDER);
            canvas.fill([swatch_x, rect[1] + 5.0, 14.0, 9.0], 0xFF00_0000 | rgb);
            canvas.text(&hex, [swatch_x - hw - 6.0, rect[1] + 5.0], TEXT_MUTED, false);

            for (i, &preset) in COLOR_PRESETS.iter().enumerate() {
                let sr = color_preset_rect(rect, i);
                let is_sel = preset == rgb;
                let border = if is_sel {
                    TEXT_PRIMARY
                } else if hit(mouse, sr) {
                    ACCENT
                } else {
                    PANEL_BORDER
                };
                canvas.fill([sr[0] - 1.0, sr[1] - 1.0, sr[2] + 2.0, sr[3] + 2.0], border);
                canvas.fill(sr, 0xFF00_0000 | preset);
            }

            let channels = [
                (((rgb >> 16) & 0xFF) as f32 / 255.0, 0xFFEF_4444u32, "R"),
                (((rgb >> 8) & 0xFF) as f32 / 255.0, 0xFF22_C55Eu32, "G"),
                ((rgb & 0xFF) as f32 / 255.0, 0xFF3B_82F6u32, "B"),
            ];
            for (idx, (ratio, col, tag)) in channels.into_iter().enumerate() {
                let bar = color_channel_rect(rect, idx as u8);
                canvas.text(tag, [bar[0] - 10.0, bar[1] - 2.0], TEXT_DIM, false);
                canvas.fill(bar, TRACK_BG);
                let fw = (bar[2] * ratio).max(0.0);
                if fw > 0.5 {
                    canvas.fill([bar[0], bar[1], fw, bar[3]], col);
                }
                let kx = (bar[0] + fw - 2.0).clamp(bar[0], bar[0] + bar[2] - 4.0);
                canvas.fill([kx, bar[1] - 1.5, 4.0, bar[3] + 3.0], TEXT_PRIMARY);
            }
        }
        RowKind::Action {
            label,
            button_text,
            ..
        } => {
            let ty = rect[1] + ((rect[3] - 8.0) * 0.5).floor();
            canvas.text(label, [rect[0] + 8.0, ty], TEXT_PRIMARY, false);
            let bw = (canvas.text_width(button_text) + 14.0).max(72.0);
            let bh = 16.0;
            let br = [
                rect[0] + rect[2] - bw - 8.0,
                rect[1] + ((rect[3] - bh) * 0.5).floor(),
                bw,
                bh,
            ];
            draw_button(canvas, br, button_text, hovered, ACCENT_SOFT);
        }
        RowKind::TextInput {
            label,
            value,
            placeholder,
            focused,
            ..
        } => {
            canvas.text(label, [rect[0] + 8.0, rect[1] + 4.0], TEXT_MUTED, false);
            let box_r = [rect[0] + 8.0, rect[1] + 15.0, (rect[2] - 16.0).max(40.0), 16.0];
            let border = if *focused { ACCENT } else { PANEL_BORDER };
            canvas.fill(
                [box_r[0] - 1.0, box_r[1] - 1.0, box_r[2] + 2.0, box_r[3] + 2.0],
                border,
            );
            canvas.fill(box_r, INPUT_BG);
            let text_y = box_r[1] + 4.0;
            if value.is_empty() && !*focused {
                canvas.text(placeholder, [box_r[0] + 5.0, text_y], TEXT_DIM, false);
            } else {
                let display = if *focused {
                    format!("{value}_")
                } else {
                    value.clone()
                };
                canvas.text(&display, [box_r[0] + 5.0, text_y], TEXT_PRIMARY, false);
            }
        }
        RowKind::WaypointItem {
            name,
            dim_tag,
            coords,
            dist,
            color,
            visible,
            ..
        } => {
            let stripe = 0xFF00_0000 | (*color & 0x00FF_FFFF);
            canvas.fill([rect[0], rect[1], 3.0, rect[3]], stripe);

            let (vis_btn, del_btn) = waypoint_item_buttons(rect);
            let name_col = if *visible { TEXT_PRIMARY } else { TEXT_DIM };
            let title = format!("{name} [{dim_tag}]");
            canvas.text(&title, [rect[0] + 8.0, rect[1] + 4.0], name_col, false);

            let sub = format!("{coords}  ({dist})");
            canvas.text(&sub, [rect[0] + 8.0, rect[1] + 16.0], TEXT_MUTED, false);

            let vis_label = if *visible { "ON" } else { "OFF" };
            let vis_bg = if *visible { STATUS_ON } else { TRACK_BG };
            canvas.fill(
                vis_btn,
                if hit(mouse, vis_btn) { ACCENT } else { vis_bg },
            );
            let vtw = canvas.text_width(vis_label);
            canvas.text(
                vis_label,
                [
                    vis_btn[0] + ((vis_btn[2] - vtw) * 0.5).floor(),
                    vis_btn[1] + ((vis_btn[3] - 8.0) * 0.5).floor(),
                ],
                TEXT_PRIMARY,
                false,
            );

            draw_button(canvas, del_btn, "X", hit(mouse, del_btn), CLOSE_HOVER);
        }
        RowKind::Info { label, value } => {
            let ty = rect[1] + ((rect[3] - 8.0) * 0.5).floor();
            canvas.text(label, [rect[0] + 8.0, ty], TEXT_MUTED, false);
            let vw = canvas.text_width(value);
            canvas.text(value, [rect[0] + rect[2] - vw - 8.0, ty], ACCENT, false);
        }
    }
}

fn waypoint_item_buttons(row: [f32; 4]) -> ([f32; 4], [f32; 4]) {
    let bh = 16.0;
    let by = row[1] + ((row[3] - bh) * 0.5).floor();
    let del_w = 18.0;
    let vis_w = 28.0;
    let del_x = row[0] + row[2] - del_w - 6.0;
    let vis_x = del_x - vis_w - 4.0;
    ([vis_x, by, vis_w, bh], [del_x, by, del_w, bh])
}

fn slider_track_rect(row: [f32; 4]) -> [f32; 4] {
    [row[0] + 8.0, row[1] + 21.0, (row[2] - 16.0).max(20.0), 5.0]
}

fn color_preset_rect(row: [f32; 4], idx: usize) -> [f32; 4] {
    let size = 11.0;
    let gap = 5.0;
    let x = row[0] + 8.0 + idx as f32 * (size + gap);
    let y = row[1] + 20.0;
    [x, y, size, size]
}

fn color_channel_rect(row: [f32; 4], ch: u8) -> [f32; 4] {
    let x = row[0] + 18.0;
    let y = row[1] + 37.0 + f32::from(ch) * 9.0;
    let w = (row[2] - 26.0).max(20.0);
    [x, y, w, 4.0]
}

fn hit(mouse: [f32; 2], rect: [f32; 4]) -> bool {
    mouse[0] >= rect[0]
        && mouse[0] <= rect[0] + rect[2]
        && mouse[1] >= rect[1]
        && mouse[1] <= rect[1] + rect[3]
}

fn snap_step(value: f64, min: f64, max: f64, step: f64) -> f64 {
    let clamped = value.clamp(min, max);
    if step <= 0.0 {
        return clamped;
    }
    let steps = ((clamped - min) / step).round();
    (min + steps * step).clamp(min, max)
}

fn toggle_control(cfg: &mut SuiteConfig, id: ControlId) -> bool {
    match id {
        ControlId::SafeMode => {
            cfg.safe_mode = !cfg.safe_mode;
            cfg.enforce_safe_mode();
        }
        ControlId::SmoothMonoFont => {
            cfg.smooth_mono_font = !cfg.smooth_mono_font;
        }
        ControlId::ChatFeedback => {
            cfg.chat_feedback = !cfg.chat_feedback;
            cfg.autofish.chat_feedback = cfg.chat_feedback;
        }
        ControlId::FreecamNoclip => cfg.freecam.noclip = !cfg.freecam.noclip,
        ControlId::MobEspEnabled => cfg.mob_esp.enabled = !cfg.mob_esp.enabled,
        ControlId::MobEspHostile => cfg.mob_esp.show_hostile = !cfg.mob_esp.show_hostile,
        ControlId::MobEspPassive => cfg.mob_esp.show_passive = !cfg.mob_esp.show_passive,
        ControlId::MobEspBosses => cfg.mob_esp.show_bosses = !cfg.mob_esp.show_bosses,
        ControlId::MobEspItems => cfg.mob_esp.show_items = !cfg.mob_esp.show_items,
        ControlId::MobEspOutline => cfg.mob_esp.show_outline = !cfg.mob_esp.show_outline,
        ControlId::MobEspBox => cfg.mob_esp.show_box = !cfg.mob_esp.show_box,
        ControlId::MobEspFill => cfg.mob_esp.show_fill = !cfg.mob_esp.show_fill,
        ControlId::MobEspTracers => cfg.mob_esp.show_tracers = !cfg.mob_esp.show_tracers,
        ControlId::MobEspThroughWalls => {
            cfg.mob_esp.through_walls = !cfg.mob_esp.through_walls;
        }
        ControlId::ChunkBordersEnabled => {
            cfg.chunk_borders.enabled = !cfg.chunk_borders.enabled;
        }
        ControlId::ChunkBordersSections => {
            cfg.chunk_borders.show_sections = !cfg.chunk_borders.show_sections;
        }
        ControlId::ChunkBordersSubgrid => {
            cfg.chunk_borders.show_subgrid = !cfg.chunk_borders.show_subgrid;
        }
        ControlId::ChunkBordersThroughWalls => {
            cfg.chunk_borders.through_walls = !cfg.chunk_borders.through_walls;
        }
        ControlId::ZoomEnabled => cfg.zoom.enabled = !cfg.zoom.enabled,
        ControlId::ZoomSmooth => cfg.zoom.smooth = !cfg.zoom.smooth,
        ControlId::ZoomScrollZoom => cfg.zoom.scroll_zoom = !cfg.zoom.scroll_zoom,
        ControlId::ZoomToggleMode => cfg.zoom.toggle_mode = !cfg.zoom.toggle_mode,
        ControlId::ZoomScaleSens => cfg.zoom.scale_sensitivity = !cfg.zoom.scale_sensitivity,
        ControlId::ShulkerViewEnabled => cfg.shulker_view.enabled = !cfg.shulker_view.enabled,
        ControlId::ShulkerViewShowEmpty => {
            cfg.shulker_view.show_empty = !cfg.shulker_view.show_empty;
        }
        ControlId::ShulkerViewDecorations => {
            cfg.shulker_view.show_decorations = !cfg.shulker_view.show_decorations;
        }
        ControlId::ShulkerViewColorTint => {
            cfg.shulker_view.color_tint = !cfg.shulker_view.color_tint;
        }
        ControlId::BetterTooltipsEnabled => {
            cfg.better_tooltips.enabled = !cfg.better_tooltips.enabled;
        }
        ControlId::BetterTooltipsDurability => {
            cfg.better_tooltips.show_durability = !cfg.better_tooltips.show_durability;
        }
        ControlId::BetterTooltipsFood => {
            cfg.better_tooltips.show_food = !cfg.better_tooltips.show_food;
        }
        ControlId::BetterTooltipsBurnTime => {
            cfg.better_tooltips.show_burn_time = !cfg.better_tooltips.show_burn_time;
        }
        ControlId::BetterTooltipsCompost => {
            cfg.better_tooltips.show_compost = !cfg.better_tooltips.show_compost;
        }
        ControlId::BetterTooltipsRepairCost => {
            cfg.better_tooltips.show_repair_cost = !cfg.better_tooltips.show_repair_cost;
        }
        ControlId::BetterTooltipsStackInfo => {
            cfg.better_tooltips.show_stack_info = !cfg.better_tooltips.show_stack_info;
        }
        ControlId::AutoClickerEnabled => {
            cfg.autoclicker.enabled = !cfg.autoclicker.enabled;
        }
        ControlId::AutoClickerLeft => {
            cfg.autoclicker.left_click = !cfg.autoclicker.left_click;
        }
        ControlId::AutoClickerRight => {
            cfg.autoclicker.right_click = !cfg.autoclicker.right_click;
        }
        ControlId::AutoClickerHoldOnly => {
            cfg.autoclicker.hold_only = !cfg.autoclicker.hold_only;
        }
        ControlId::AutoClickerWeaponCooldown => {
            cfg.autoclicker.weapon_cooldown = !cfg.autoclicker.weapon_cooldown;
        }
        ControlId::AutoFishEnabled => cfg.autofish.enabled = !cfg.autofish.enabled,
        ControlId::AutoFishRecast => cfg.autofish.recast = !cfg.autofish.recast,
        ControlId::AutoFishDetectMotion => {
            cfg.autofish.detect_motion = !cfg.autofish.detect_motion;
        }
        ControlId::AutoFishProtectRod => cfg.autofish.protect_rod = !cfg.autofish.protect_rod,
        ControlId::AutoFishAntiAfk => cfg.autofish.anti_afk = !cfg.autofish.anti_afk,
        ControlId::XRayEnabled => cfg.xray.enabled = !cfg.xray.enabled,
        ControlId::XRayValuableOres => {
            cfg.xray.show_valuable_ores = !cfg.xray.show_valuable_ores;
        }
        ControlId::XRayCommonOres => cfg.xray.show_common_ores = !cfg.xray.show_common_ores,
        ControlId::XRaySpawners => cfg.xray.show_spawners = !cfg.xray.show_spawners,
        ControlId::XRayContainers => cfg.xray.show_containers = !cfg.xray.show_containers,
        ControlId::XRayPortals => cfg.xray.show_portals = !cfg.xray.show_portals,
        ControlId::XRayFluids => cfg.xray.show_fluids = !cfg.xray.show_fluids,
        ControlId::XRayRedstone => cfg.xray.show_redstone = !cfg.xray.show_redstone,
        ControlId::XRayStructures => cfg.xray.show_structures = !cfg.xray.show_structures,
        ControlId::BridgingEnabled => cfg.bridging_enabled = !cfg.bridging_enabled,
        ControlId::GammaEnabled => cfg.gamma.enabled = !cfg.gamma.enabled,
        ControlId::GammaFullbright => cfg.gamma.fullbright = !cfg.gamma.fullbright,
        ControlId::NoFogEnabled => cfg.nofog.enabled = !cfg.nofog.enabled,
        ControlId::NoFogAtmospheric => cfg.nofog.atmospheric = !cfg.nofog.atmospheric,
        ControlId::NoFogWater => cfg.nofog.water = !cfg.nofog.water,
        ControlId::NoFogLava => cfg.nofog.lava = !cfg.nofog.lava,
        ControlId::NoFogPowderSnow => cfg.nofog.powder_snow = !cfg.nofog.powder_snow,
        ControlId::EspEnabled => cfg.esp.enabled = !cfg.esp.enabled,
        ControlId::EspOutline => cfg.esp.show_outline = !cfg.esp.show_outline,
        ControlId::EspBox => cfg.esp.show_box = !cfg.esp.show_box,
        ControlId::EspFill => cfg.esp.show_fill = !cfg.esp.show_fill,
        ControlId::EspTracers => cfg.esp.show_tracers = !cfg.esp.show_tracers,
        ControlId::EspThroughWalls => cfg.esp.through_walls = !cfg.esp.through_walls,
        ControlId::EspNameTags => cfg.esp.force_nametags = !cfg.esp.force_nametags,
        ControlId::EspShowSelf => cfg.esp.show_self = !cfg.esp.show_self,
        ControlId::EspInheritNickColor => {
            cfg.esp.inherit_nick_color = !cfg.esp.inherit_nick_color;
        }
        ControlId::BlockEspEnabled => cfg.block_esp.enabled = !cfg.block_esp.enabled,
        ControlId::BlockEspSpawners => cfg.block_esp.show_spawners = !cfg.block_esp.show_spawners,
        ControlId::BlockEspChests => cfg.block_esp.show_chests = !cfg.block_esp.show_chests,
        ControlId::BlockEspPortals => cfg.block_esp.show_portals = !cfg.block_esp.show_portals,
        ControlId::BlockEspSculk => cfg.block_esp.show_sculk = !cfg.block_esp.show_sculk,
        ControlId::BlockEspSpecial => cfg.block_esp.show_special = !cfg.block_esp.show_special,
        ControlId::BlockEspOres => cfg.block_esp.show_ores = !cfg.block_esp.show_ores,
        ControlId::BlockEspBox => cfg.block_esp.show_box = !cfg.block_esp.show_box,
        ControlId::BlockEspFill => cfg.block_esp.show_fill = !cfg.block_esp.show_fill,
        ControlId::BlockEspTracers => cfg.block_esp.show_tracers = !cfg.block_esp.show_tracers,
        ControlId::BlockEspThroughWalls => {
            cfg.block_esp.through_walls = !cfg.block_esp.through_walls;
        }
        ControlId::WaypointsEnabled => cfg.waypoints.enabled = !cfg.waypoints.enabled,
        ControlId::WaypointsLabels => cfg.waypoints.show_labels = !cfg.waypoints.show_labels,
        ControlId::WaypointsCoords => cfg.waypoints.show_coords = !cfg.waypoints.show_coords,
        ControlId::WaypointsBeacon => cfg.waypoints.show_beacon = !cfg.waypoints.show_beacon,
        ControlId::WaypointsBox => cfg.waypoints.show_box = !cfg.waypoints.show_box,
        ControlId::WaypointsTracers => cfg.waypoints.show_tracers = !cfg.waypoints.show_tracers,
        ControlId::WaypointsThroughWalls => {
            cfg.waypoints.through_walls = !cfg.waypoints.through_walls;
        }
        ControlId::WaypointsCurrentWorldOnly => {
            cfg.waypoints.current_world_only = !cfg.waypoints.current_world_only;
        }
        ControlId::WaypointsNetherSync => {
            cfg.waypoints.nether_sync = !cfg.waypoints.nether_sync;
        }
        ControlId::WaypointsAutoDeath => cfg.waypoints.auto_death = !cfg.waypoints.auto_death,
        ControlId::ElytraEnabled => cfg.elytra.enabled = !cfg.elytra.enabled,
        ControlId::ElytraEndOnly => cfg.elytra.end_only = !cfg.elytra.end_only,
        ControlId::ElytraShowElytra => cfg.elytra.show_elytra = !cfg.elytra.show_elytra,
        ControlId::ElytraShowShips => cfg.elytra.show_ships = !cfg.elytra.show_ships,
        ControlId::ElytraShowCities => cfg.elytra.show_cities = !cfg.elytra.show_cities,
        ControlId::ElytraShowPredicted => cfg.elytra.show_predicted = !cfg.elytra.show_predicted,
        ControlId::ElytraBox => cfg.elytra.show_box = !cfg.elytra.show_box,
        ControlId::ElytraBeacon => cfg.elytra.show_beacon = !cfg.elytra.show_beacon,
        ControlId::ElytraTracers => cfg.elytra.show_tracers = !cfg.elytra.show_tracers,
        ControlId::ElytraHud => cfg.elytra.show_hud = !cfg.elytra.show_hud,
        ControlId::ElytraChatAlerts => cfg.elytra.chat_alerts = !cfg.elytra.chat_alerts,
        ControlId::ElytraThroughWalls => cfg.elytra.through_walls = !cfg.elytra.through_walls,
        ControlId::NewChunksEnabled => cfg.newchunks.enabled = !cfg.newchunks.enabled,
        ControlId::NewChunksShowNew => cfg.newchunks.show_new = !cfg.newchunks.show_new,
        ControlId::NewChunksShowOld => cfg.newchunks.show_old = !cfg.newchunks.show_old,
        ControlId::NewChunksFollowPlayerY => {
            cfg.newchunks.follow_player_y = !cfg.newchunks.follow_player_y;
        }
        ControlId::NewChunksFill => cfg.newchunks.show_fill = !cfg.newchunks.show_fill,
        ControlId::NewChunksOutline => cfg.newchunks.show_outline = !cfg.newchunks.show_outline,
        ControlId::NewChunksThroughWalls => {
            cfg.newchunks.through_walls = !cfg.newchunks.through_walls;
        }
        ControlId::BoatFlyEnabled => cfg.boatfly.enabled = !cfg.boatfly.enabled,
        ControlId::BoatFlyHover => cfg.boatfly.hover = !cfg.boatfly.hover,
        ControlId::BoatFlyLockYaw => cfg.boatfly.lock_yaw = !cfg.boatfly.lock_yaw,
        ControlId::BoatFlyAntiKick => cfg.boatfly.anti_kick = !cfg.boatfly.anti_kick,
        ControlId::BoatFlyCancelFall => cfg.boatfly.cancel_fall = !cfg.boatfly.cancel_fall,
        ControlId::TimerEnabled => cfg.timer.enabled = !cfg.timer.enabled,
        ControlId::ScaffoldEnabled => cfg.scaffold.enabled = !cfg.scaffold.enabled,
        ControlId::ScaffoldAutoSwitch => cfg.scaffold.auto_switch = !cfg.scaffold.auto_switch,
        ControlId::ScaffoldSafeWalk => cfg.scaffold.safe_walk = !cfg.scaffold.safe_walk,
        ControlId::ScaffoldTower => cfg.scaffold.tower = !cfg.scaffold.tower,
        ControlId::ScaffoldKeepY => cfg.scaffold.keep_y = !cfg.scaffold.keep_y,
        ControlId::ScaffoldSwingHand => cfg.scaffold.swing_hand = !cfg.scaffold.swing_hand,
        _ => return false,
    }
    true
}

fn apply_slider_at_x(cfg: &mut SuiteConfig, id: ControlId, mouse_x: f32, track: [f32; 4]) -> bool {
    let ratio = f64::from(((mouse_x - track[0]) / track[2].max(1.0)).clamp(0.0, 1.0));
    match id {
        ControlId::FreecamSpeed => {
            let v = snap_step(
                freecam::MIN_SPEED + ratio * (freecam::MAX_SPEED - freecam::MIN_SPEED),
                freecam::MIN_SPEED,
                freecam::MAX_SPEED,
                freecam::SPEED_STEP,
            );
            if (cfg.freecam.speed - v).abs() > 1e-4 {
                cfg.freecam.speed = v;
                return true;
            }
        }
        ControlId::AutoFishReelDelay => {
            let v = snap_step(
                MIN_REEL_DELAY + ratio * (MAX_REEL_DELAY - MIN_REEL_DELAY),
                MIN_REEL_DELAY,
                MAX_REEL_DELAY,
                1.0,
            )
            .round() as u32;
            if cfg.autofish.reel_delay != v {
                cfg.autofish.reel_delay = v;
                return true;
            }
        }
        ControlId::AutoFishRecastDelay => {
            let v = snap_step(
                MIN_RECAST_DELAY + ratio * (MAX_RECAST_DELAY - MIN_RECAST_DELAY),
                MIN_RECAST_DELAY,
                MAX_RECAST_DELAY,
                1.0,
            )
            .round() as u32;
            if cfg.autofish.recast_delay != v {
                cfg.autofish.recast_delay = v;
                return true;
            }
        }
        ControlId::AutoFishMinDurability => {
            let v = snap_step(
                MIN_DURABILITY_LIMIT + ratio * (MAX_DURABILITY_LIMIT - MIN_DURABILITY_LIMIT),
                MIN_DURABILITY_LIMIT,
                MAX_DURABILITY_LIMIT,
                1.0,
            )
            .round() as u32;
            if cfg.autofish.min_durability != v {
                cfg.autofish.min_durability = v;
                return true;
            }
        }
        ControlId::AutoFishAfkInterval => {
            let v = snap_step(
                MIN_AFK_INTERVAL_SECS + ratio * (MAX_AFK_INTERVAL_SECS - MIN_AFK_INTERVAL_SECS),
                MIN_AFK_INTERVAL_SECS,
                MAX_AFK_INTERVAL_SECS,
                AFK_INTERVAL_STEP_SECS,
            )
            .round() as u32;
            if cfg.autofish.afk_interval_secs != v {
                cfg.autofish.afk_interval_secs = v;
                return true;
            }
        }
        ControlId::GammaLevel => {
            let v = snap_step(
                GAMMA_MIN + ratio * (GAMMA_MAX - GAMMA_MIN),
                GAMMA_MIN,
                GAMMA_MAX,
                GAMMA_STEP,
            ) as f32;
            if (cfg.gamma.level - v).abs() > 1e-4 {
                cfg.gamma.level = v;
                return true;
            }
        }
        ControlId::EspRange => {
            let v = snap_step(
                ESP_MIN_RANGE + ratio * (ESP_MAX_RANGE - ESP_MIN_RANGE),
                ESP_MIN_RANGE,
                ESP_MAX_RANGE,
                ESP_RANGE_STEP,
            );
            if (cfg.esp.range - v).abs() > 1e-4 {
                cfg.esp.range = v;
                return true;
            }
        }
        ControlId::EspLineWidth => {
            let v = snap_step(
                ESP_MIN_LINE_WIDTH + ratio * (ESP_MAX_LINE_WIDTH - ESP_MIN_LINE_WIDTH),
                ESP_MIN_LINE_WIDTH,
                ESP_MAX_LINE_WIDTH,
                ESP_LINE_WIDTH_STEP,
            ) as f32;
            if (cfg.esp.line_width - v).abs() > 1e-4 {
                cfg.esp.line_width = v;
                return true;
            }
        }
        ControlId::EspFillAlpha => {
            let v = snap_step(
                ESP_MIN_FILL_ALPHA + ratio * (ESP_MAX_FILL_ALPHA - ESP_MIN_FILL_ALPHA),
                ESP_MIN_FILL_ALPHA,
                ESP_MAX_FILL_ALPHA,
                ESP_FILL_ALPHA_STEP,
            ) as f32;
            if (cfg.esp.fill_alpha - v).abs() > 1e-4 {
                cfg.esp.fill_alpha = v;
                return true;
            }
        }
        ControlId::BlockEspRange => {
            let v = snap_step(
                BLOCK_ESP_MIN_RANGE + ratio * (BLOCK_ESP_MAX_RANGE - BLOCK_ESP_MIN_RANGE),
                BLOCK_ESP_MIN_RANGE,
                BLOCK_ESP_MAX_RANGE,
                BLOCK_ESP_RANGE_STEP,
            );
            if (cfg.block_esp.range - v).abs() > 1e-4 {
                cfg.block_esp.range = v;
                return true;
            }
        }
        ControlId::BlockEspLineWidth => {
            let v = snap_step(
                BLOCK_ESP_MIN_LINE_WIDTH
                    + ratio * (BLOCK_ESP_MAX_LINE_WIDTH - BLOCK_ESP_MIN_LINE_WIDTH),
                BLOCK_ESP_MIN_LINE_WIDTH,
                BLOCK_ESP_MAX_LINE_WIDTH,
                BLOCK_ESP_LINE_WIDTH_STEP,
            ) as f32;
            if (cfg.block_esp.line_width - v).abs() > 1e-4 {
                cfg.block_esp.line_width = v;
                return true;
            }
        }
        ControlId::BlockEspFillAlpha => {
            let v = snap_step(
                BLOCK_ESP_MIN_FILL_ALPHA
                    + ratio * (BLOCK_ESP_MAX_FILL_ALPHA - BLOCK_ESP_MIN_FILL_ALPHA),
                BLOCK_ESP_MIN_FILL_ALPHA,
                BLOCK_ESP_MAX_FILL_ALPHA,
                BLOCK_ESP_FILL_ALPHA_STEP,
            ) as f32;
            if (cfg.block_esp.fill_alpha - v).abs() > 1e-4 {
                cfg.block_esp.fill_alpha = v;
                return true;
            }
        }
        ControlId::WaypointsMaxDistance => {
            let v = snap_step(
                WP_MIN_DISTANCE + ratio * (WP_MAX_DISTANCE - WP_MIN_DISTANCE),
                WP_MIN_DISTANCE,
                WP_MAX_DISTANCE,
                250.0,
            );
            if (cfg.waypoints.max_distance - v).abs() > 1e-4 {
                cfg.waypoints.max_distance = v;
                return true;
            }
        }
        ControlId::WaypointsLineWidth => {
            let v = snap_step(
                f64::from(WP_MIN_LINE_WIDTH)
                    + ratio * f64::from(WP_MAX_LINE_WIDTH - WP_MIN_LINE_WIDTH),
                f64::from(WP_MIN_LINE_WIDTH),
                f64::from(WP_MAX_LINE_WIDTH),
                0.5,
            ) as f32;
            if (cfg.waypoints.line_width - v).abs() > 1e-4 {
                cfg.waypoints.line_width = v;
                return true;
            }
        }
        ControlId::ElytraRange => {
            let v = snap_step(
                ELYTRA_MIN_RANGE + ratio * (ELYTRA_MAX_RANGE - ELYTRA_MIN_RANGE),
                ELYTRA_MIN_RANGE,
                ELYTRA_MAX_RANGE,
                ELYTRA_RANGE_STEP,
            );
            if (cfg.elytra.range - v).abs() > 1e-4 {
                cfg.elytra.range = v;
                return true;
            }
        }
        ControlId::ElytraLineWidth => {
            let v = snap_step(
                ELYTRA_MIN_LINE_WIDTH + ratio * (ELYTRA_MAX_LINE_WIDTH - ELYTRA_MIN_LINE_WIDTH),
                ELYTRA_MIN_LINE_WIDTH,
                ELYTRA_MAX_LINE_WIDTH,
                ELYTRA_LINE_WIDTH_STEP,
            ) as f32;
            if (cfg.elytra.line_width - v).abs() > 1e-4 {
                cfg.elytra.line_width = v;
                return true;
            }
        }
        ControlId::NewChunksRenderY => {
            let v = snap_step(
                NEWCHUNKS_MIN_Y + ratio * (NEWCHUNKS_MAX_Y - NEWCHUNKS_MIN_Y),
                NEWCHUNKS_MIN_Y,
                NEWCHUNKS_MAX_Y,
                NEWCHUNKS_Y_STEP,
            );
            if (cfg.newchunks.render_y - v).abs() > 1e-4 {
                cfg.newchunks.render_y = v;
                return true;
            }
        }
        ControlId::NewChunksRange => {
            let v = snap_step(
                NEWCHUNKS_MIN_RANGE + ratio * (NEWCHUNKS_MAX_RANGE - NEWCHUNKS_MIN_RANGE),
                NEWCHUNKS_MIN_RANGE,
                NEWCHUNKS_MAX_RANGE,
                NEWCHUNKS_RANGE_STEP,
            );
            if (cfg.newchunks.range - v).abs() > 1e-4 {
                cfg.newchunks.range = v;
                return true;
            }
        }
        ControlId::NewChunksFillAlpha => {
            let v = snap_step(
                NEWCHUNKS_MIN_FILL_ALPHA
                    + ratio * (NEWCHUNKS_MAX_FILL_ALPHA - NEWCHUNKS_MIN_FILL_ALPHA),
                NEWCHUNKS_MIN_FILL_ALPHA,
                NEWCHUNKS_MAX_FILL_ALPHA,
                NEWCHUNKS_FILL_ALPHA_STEP,
            ) as f32;
            if (cfg.newchunks.fill_alpha - v).abs() > 1e-4 {
                cfg.newchunks.fill_alpha = v;
                return true;
            }
        }
        ControlId::NewChunksLineWidth => {
            let v = snap_step(
                NEWCHUNKS_MIN_LINE_WIDTH
                    + ratio * (NEWCHUNKS_MAX_LINE_WIDTH - NEWCHUNKS_MIN_LINE_WIDTH),
                NEWCHUNKS_MIN_LINE_WIDTH,
                NEWCHUNKS_MAX_LINE_WIDTH,
                NEWCHUNKS_LINE_WIDTH_STEP,
            ) as f32;
            if (cfg.newchunks.line_width - v).abs() > 1e-4 {
                cfg.newchunks.line_width = v;
                return true;
            }
        }
        ControlId::BoatFlyHSpeed => {
            let v = snap_step(
                BOATFLY_MIN_H_SPEED + ratio * (BOATFLY_MAX_H_SPEED - BOATFLY_MIN_H_SPEED),
                BOATFLY_MIN_H_SPEED,
                BOATFLY_MAX_H_SPEED,
                BOATFLY_H_SPEED_STEP,
            );
            if (cfg.boatfly.horizontal_speed - v).abs() > 1e-4 {
                cfg.boatfly.horizontal_speed = v;
                return true;
            }
        }
        ControlId::BoatFlyVSpeed => {
            let v = snap_step(
                BOATFLY_MIN_V_SPEED + ratio * (BOATFLY_MAX_V_SPEED - BOATFLY_MIN_V_SPEED),
                BOATFLY_MIN_V_SPEED,
                BOATFLY_MAX_V_SPEED,
                BOATFLY_V_SPEED_STEP,
            );
            if (cfg.boatfly.vertical_speed - v).abs() > 1e-4 {
                cfg.boatfly.vertical_speed = v;
                return true;
            }
        }
        ControlId::BoatFlyGlide => {
            let v = snap_step(
                BOATFLY_MIN_GLIDE + ratio * (BOATFLY_MAX_GLIDE - BOATFLY_MIN_GLIDE),
                BOATFLY_MIN_GLIDE,
                BOATFLY_MAX_GLIDE,
                BOATFLY_GLIDE_STEP,
            );
            if (cfg.boatfly.glide_speed - v).abs() > 1e-4 {
                cfg.boatfly.glide_speed = v;
                return true;
            }
        }
        ControlId::TimerSpeed => {
            let v = snap_step(
                TIMER_MIN_SPEED + ratio * (TIMER_MAX_SPEED - TIMER_MIN_SPEED),
                TIMER_MIN_SPEED,
                TIMER_MAX_SPEED,
                TIMER_SPEED_STEP,
            );
            if (cfg.timer.speed - v).abs() > 1e-4 {
                cfg.timer.speed = v;
                return true;
            }
        }
        ControlId::ScaffoldPlaceDelay => {
            let v = snap_step(
                SCAFFOLD_MIN_DELAY + ratio * (SCAFFOLD_MAX_DELAY - SCAFFOLD_MIN_DELAY),
                SCAFFOLD_MIN_DELAY,
                SCAFFOLD_MAX_DELAY,
                1.0,
            )
            .round() as u32;
            if cfg.scaffold.place_delay != v {
                cfg.scaffold.place_delay = v;
                return true;
            }
        }
        ControlId::MobEspRange => {
            let v = snap_step(
                MOB_ESP_MIN_RANGE + ratio * (MOB_ESP_MAX_RANGE - MOB_ESP_MIN_RANGE),
                MOB_ESP_MIN_RANGE,
                MOB_ESP_MAX_RANGE,
                MOB_ESP_RANGE_STEP,
            );
            if (cfg.mob_esp.range - v).abs() > 1e-4 {
                cfg.mob_esp.range = v;
                return true;
            }
        }
        ControlId::MobEspLineWidth => {
            let v = snap_step(
                MOB_ESP_MIN_LINE_WIDTH + ratio * (MOB_ESP_MAX_LINE_WIDTH - MOB_ESP_MIN_LINE_WIDTH),
                MOB_ESP_MIN_LINE_WIDTH,
                MOB_ESP_MAX_LINE_WIDTH,
                MOB_ESP_LINE_WIDTH_STEP,
            ) as f32;
            if (cfg.mob_esp.line_width - v).abs() > 1e-4 {
                cfg.mob_esp.line_width = v;
                return true;
            }
        }
        ControlId::MobEspFillAlpha => {
            let v = snap_step(
                MOB_ESP_MIN_FILL_ALPHA + ratio * (MOB_ESP_MAX_FILL_ALPHA - MOB_ESP_MIN_FILL_ALPHA),
                MOB_ESP_MIN_FILL_ALPHA,
                MOB_ESP_MAX_FILL_ALPHA,
                MOB_ESP_FILL_ALPHA_STEP,
            ) as f32;
            if (cfg.mob_esp.fill_alpha - v).abs() > 1e-4 {
                cfg.mob_esp.fill_alpha = v;
                return true;
            }
        }
        ControlId::ChunkBordersRadius => {
            let v = snap_step(
                f64::from(CHUNK_BORDERS_MIN_RADIUS)
                    + ratio * f64::from(CHUNK_BORDERS_MAX_RADIUS - CHUNK_BORDERS_MIN_RADIUS),
                f64::from(CHUNK_BORDERS_MIN_RADIUS),
                f64::from(CHUNK_BORDERS_MAX_RADIUS),
                1.0,
            )
            .round() as u32;
            if cfg.chunk_borders.radius != v {
                cfg.chunk_borders.radius = v;
                return true;
            }
        }
        ControlId::ChunkBordersLineWidth => {
            let v = snap_step(
                CHUNK_BORDERS_MIN_LINE_WIDTH
                    + ratio * (CHUNK_BORDERS_MAX_LINE_WIDTH - CHUNK_BORDERS_MIN_LINE_WIDTH),
                CHUNK_BORDERS_MIN_LINE_WIDTH,
                CHUNK_BORDERS_MAX_LINE_WIDTH,
                CHUNK_BORDERS_LINE_WIDTH_STEP,
            ) as f32;
            if (cfg.chunk_borders.line_width - v).abs() > 1e-4 {
                cfg.chunk_borders.line_width = v;
                return true;
            }
        }
        ControlId::ZoomFactor => {
            let v = snap_step(
                ZOOM_MIN_FACTOR + ratio * (ZOOM_MAX_FACTOR - ZOOM_MIN_FACTOR),
                ZOOM_MIN_FACTOR,
                ZOOM_MAX_FACTOR,
                ZOOM_FACTOR_STEP,
            );
            if (cfg.zoom.factor - v).abs() > 1e-4 {
                cfg.zoom.factor = v;
                return true;
            }
        }
        ControlId::AutoClickerMinCps => {
            let v = snap_step(
                AUTOCLICK_MIN_CPS + ratio * (AUTOCLICK_MAX_CPS - AUTOCLICK_MIN_CPS),
                AUTOCLICK_MIN_CPS,
                AUTOCLICK_MAX_CPS,
                AUTOCLICK_CPS_STEP,
            );
            if (cfg.autoclicker.min_cps - v).abs() > 1e-4 {
                cfg.autoclicker.min_cps = v;
                if cfg.autoclicker.max_cps < v {
                    cfg.autoclicker.max_cps = v;
                }
                return true;
            }
        }
        ControlId::AutoClickerMaxCps => {
            let v = snap_step(
                AUTOCLICK_MIN_CPS + ratio * (AUTOCLICK_MAX_CPS - AUTOCLICK_MIN_CPS),
                AUTOCLICK_MIN_CPS,
                AUTOCLICK_MAX_CPS,
                AUTOCLICK_CPS_STEP,
            );
            if (cfg.autoclicker.max_cps - v).abs() > 1e-4 {
                cfg.autoclicker.max_cps = v;
                if cfg.autoclicker.min_cps > v {
                    cfg.autoclicker.min_cps = v;
                }
                return true;
            }
        }
        _ => {}
    }
    false
}

fn set_color(cfg: &mut SuiteConfig, id: ControlId, rgb: u32) -> bool {
    let rgb = rgb & 0x00FF_FFFF;
    match id {
        ControlId::EspColor if cfg.esp.color != rgb => {
            cfg.esp.color = rgb;
            true
        }
        ControlId::EspSneakColor if cfg.esp.sneak_color != rgb => {
            cfg.esp.sneak_color = rgb;
            true
        }
        ControlId::BlockEspSpawnerColor if cfg.block_esp.spawner_color != rgb => {
            cfg.block_esp.spawner_color = rgb;
            true
        }
        ControlId::BlockEspChestColor if cfg.block_esp.chest_color != rgb => {
            cfg.block_esp.chest_color = rgb;
            true
        }
        ControlId::BlockEspPortalColor if cfg.block_esp.portal_color != rgb => {
            cfg.block_esp.portal_color = rgb;
            true
        }
        ControlId::BlockEspSculkColor if cfg.block_esp.sculk_color != rgb => {
            cfg.block_esp.sculk_color = rgb;
            true
        }
        ControlId::BlockEspSpecialColor if cfg.block_esp.special_color != rgb => {
            cfg.block_esp.special_color = rgb;
            true
        }
        ControlId::BlockEspOreColor if cfg.block_esp.ore_color != rgb => {
            cfg.block_esp.ore_color = rgb;
            true
        }
        ControlId::WaypointsDefaultColor if cfg.waypoints.default_color != rgb => {
            cfg.waypoints.default_color = rgb;
            true
        }
        ControlId::ElytraColor if cfg.elytra.elytra_color != rgb => {
            cfg.elytra.elytra_color = rgb;
            true
        }
        ControlId::ElytraShipColor if cfg.elytra.ship_color != rgb => {
            cfg.elytra.ship_color = rgb;
            true
        }
        ControlId::ElytraCityColor if cfg.elytra.city_color != rgb => {
            cfg.elytra.city_color = rgb;
            true
        }
        ControlId::NewChunksNewColor if cfg.newchunks.new_color != rgb => {
            cfg.newchunks.new_color = rgb;
            true
        }
        ControlId::NewChunksOldColor if cfg.newchunks.old_color != rgb => {
            cfg.newchunks.old_color = rgb;
            true
        }
        ControlId::MobEspHostileColor if cfg.mob_esp.hostile_color != rgb => {
            cfg.mob_esp.hostile_color = rgb;
            true
        }
        ControlId::MobEspPassiveColor if cfg.mob_esp.passive_color != rgb => {
            cfg.mob_esp.passive_color = rgb;
            true
        }
        ControlId::MobEspBossColor if cfg.mob_esp.boss_color != rgb => {
            cfg.mob_esp.boss_color = rgb;
            true
        }
        ControlId::MobEspItemColor if cfg.mob_esp.item_color != rgb => {
            cfg.mob_esp.item_color = rgb;
            true
        }
        ControlId::ChunkBordersCornerColor if cfg.chunk_borders.corner_color != rgb => {
            cfg.chunk_borders.corner_color = rgb;
            true
        }
        ControlId::ChunkBordersBorderColor if cfg.chunk_borders.border_color != rgb => {
            cfg.chunk_borders.border_color = rgb;
            true
        }
        ControlId::ChunkBordersSubgridColor if cfg.chunk_borders.subgrid_color != rgb => {
            cfg.chunk_borders.subgrid_color = rgb;
            true
        }
        _ => false,
    }
}

fn apply_color_channel_at_x(
    cfg: &mut SuiteConfig,
    id: ControlId,
    ch: u8,
    mouse_x: f32,
    bar: [f32; 4],
) -> bool {
    let byte = (((mouse_x - bar[0]) / bar[2].max(1.0)).clamp(0.0, 1.0) * 255.0).round() as u32;
    let current = match id {
        ControlId::EspColor => cfg.esp.color,
        ControlId::EspSneakColor => cfg.esp.sneak_color,
        ControlId::BlockEspSpawnerColor => cfg.block_esp.spawner_color,
        ControlId::BlockEspChestColor => cfg.block_esp.chest_color,
        ControlId::BlockEspPortalColor => cfg.block_esp.portal_color,
        ControlId::BlockEspSculkColor => cfg.block_esp.sculk_color,
        ControlId::BlockEspSpecialColor => cfg.block_esp.special_color,
        ControlId::BlockEspOreColor => cfg.block_esp.ore_color,
        ControlId::WaypointsDefaultColor => cfg.waypoints.default_color,
        ControlId::ElytraColor => cfg.elytra.elytra_color,
        ControlId::ElytraShipColor => cfg.elytra.ship_color,
        ControlId::ElytraCityColor => cfg.elytra.city_color,
        ControlId::NewChunksNewColor => cfg.newchunks.new_color,
        ControlId::NewChunksOldColor => cfg.newchunks.old_color,
        ControlId::MobEspHostileColor => cfg.mob_esp.hostile_color,
        ControlId::MobEspPassiveColor => cfg.mob_esp.passive_color,
        ControlId::MobEspBossColor => cfg.mob_esp.boss_color,
        ControlId::MobEspItemColor => cfg.mob_esp.item_color,
        ControlId::ChunkBordersCornerColor => cfg.chunk_borders.corner_color,
        ControlId::ChunkBordersBorderColor => cfg.chunk_borders.border_color,
        ControlId::ChunkBordersSubgridColor => cfg.chunk_borders.subgrid_color,
        _ => return false,
    };
    let shift = match ch {
        0 => 16,
        1 => 8,
        _ => 0,
    };
    let updated = (current & !(0xFF << shift)) | ((byte & 0xFF) << shift);
    set_color(cfg, id, updated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keybinds::{KEY_BOATFLY, KEY_MENU, KEY_NEWCHUNKS};

    struct MockCanvas {
        size: [f32; 2],
        fills: usize,
        texts: Vec<String>,
        clips: i32,
    }

    impl MockCanvas {
        fn new(w: f32, h: f32) -> Self {
            Self {
                size: [w, h],
                fills: 0,
                texts: Vec::new(),
                clips: 0,
            }
        }
    }

    impl PanelCanvas for MockCanvas {
        fn size(&self) -> [f32; 2] {
            self.size
        }
        fn fill(&mut self, _: [f32; 4], _: u32) {
            self.fills += 1;
        }
        fn fill_gradient(&mut self, _: [f32; 4], _: u32, _: u32) {
            self.fills += 1;
        }
        fn text(&mut self, text: &str, _: [f32; 2], _: u32, _: bool) {
            self.texts.push(text.to_owned());
        }
        fn text_width(&self, text: &str) -> f32 {
            text.len() as f32 * 5.0
        }
        fn push_clip(&mut self, _: [f32; 4]) {
            self.clips += 1;
        }
        fn pop_clip(&mut self) {
            self.clips -= 1;
        }
    }

    fn test_ctx<'a>(kb: &'a SuiteKeybinds, waypoints: &'a [PanelWaypointEntry]) -> PanelContext<'a> {
        PanelContext {
            freecam_active: false,
            keybinds: kb,
            elytra_seed_status: "Auto (Singleplayer)",
            newchunks_counts: (7, 12),
            block_esp_count: 14,
            waypoints,
            waypoint_world_label: "local/Test (Overworld)",
            waypoint_total_count: waypoints.len(),
        }
    }

    fn plate_entry_center(panel: &PanelState, cat: TabCategory, entry_idx: usize) -> [f32; 2] {
        let geom = panel.plate_geom(cat, panel.last_screen_size);
        [
            geom.body[0] + 24.0,
            geom.body[1] + 2.0 + (entry_idx as f32) * PLATE_ROW_H + PLATE_ROW_H * 0.5,
        ]
    }

    #[test]
    fn renders_plates_and_all_module_modals_with_balanced_clips_and_freecam_in_render() {
        assert_eq!(Tab::Freecam.category(), TabCategory::Render);
        assert!(TabCategory::Render.entries().contains(&PlateEntry::Module(Tab::Freecam)));
        assert!(!TabCategory::Movement.entries().contains(&PlateEntry::Module(Tab::Freecam)));

        let cfg = SuiteConfig::default();
        let kb = SuiteKeybinds::default();
        let wps = vec![PanelWaypointEntry {
            id: 1,
            name: "Base".to_owned(),
            dim_tag: "OW",
            coords: "10, 64, -20".to_owned(),
            dist: "42m".to_owned(),
            color: 0x0022_C55E,
            visible: true,
        }];
        let ctx = test_ctx(&kb, &wps);
        let mut panel = PanelState::default();

        // Render main category plates view
        let mut canvas = MockCanvas::new(640.0, 360.0);
        panel.render(&mut canvas, [0.0, 0.0], &cfg, ctx);
        assert_eq!(canvas.clips, 0, "push_clip / pop_clip must stay balanced");
        assert!(canvas.fills > 20);
        assert!(canvas.texts.iter().any(|t| t == "SOUVENIR"));
        assert!(canvas.texts.iter().any(|t| t == "RENDER"));
        assert!(canvas.texts.iter().any(|t| t == "MOVEMENT"));
        assert!(canvas.texts.iter().any(|t| t == "INTERACTION"));
        assert!(canvas.texts.iter().any(|t| t == "CLIENT"));
        assert!(canvas.texts.iter().any(|t| t == "SAFE MODE: ON"));

        // Render every module's settings modal
        for &tab in &Tab::ALL {
            panel.open_module_settings(tab);
            let mut modal_canvas = MockCanvas::new(640.0, 360.0);
            panel.render(&mut modal_canvas, [0.0, 0.0], &cfg, ctx);
            assert_eq!(modal_canvas.clips, 0);
            if tab == Tab::XRay {
                for row in build_rows(Tab::XRay, &cfg, ctx, "", None) {
                    if let RowKind::Toggle { label, .. } = row {
                        let low = label.to_ascii_lowercase();
                        assert!(
                            !low.contains("fullbright") && !low.contains("gamma"),
                            "X-Ray settings must not contain gamma/fullbright controls: {label}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn renders_live_rebound_keybinds_on_plates_modals_and_footer() {
        let mut cfg = SuiteConfig::default();
        cfg.safe_mode = false;
        let mut kb = SuiteKeybinds::default();
        kb.set(KEY_MENU, "key.keyboard.f8".to_owned(), 0);
        kb.set(KEY_BOATFLY, "key.keyboard.z".to_owned(), 0);
        kb.set(KEY_NEWCHUNKS, "key.keyboard.m".to_owned(), 0);
        let ctx = test_ctx(&kb, &[]);

        let mut panel = PanelState::default();
        let mut canvas = MockCanvas::new(640.0, 360.0);
        panel.render(&mut canvas, [0.0, 0.0], &cfg, ctx);

        assert!(canvas.texts.iter().any(|t| t == "F8 / ESC to close"));
        assert!(canvas.texts.iter().any(|t| t == "Z"));
        assert!(canvas.texts.iter().any(|t| t == "M"));

        cfg.safe_mode = true;
        panel.open_module_settings(Tab::BoatFly);
        let mut modal_canvas = MockCanvas::new(640.0, 360.0);
        panel.render(&mut modal_canvas, [0.0, 0.0], &cfg, ctx);
        assert!(
            modal_canvas
                .texts
                .iter()
                .any(|t| t == "Enable Boat Fly [Z] [SAFE]")
        );
    }

    #[test]
    fn plate_clicks_drag_collapse_modal_sliders_and_safe_mode_work() {
        let mut cfg = SuiteConfig::default();
        let kb = SuiteKeybinds::default();
        let ctx = test_ctx(&kb, &[]);
        let mut panel = PanelState::default();
        panel.last_screen_size = [640.0, 360.0];
        panel.ensure_layout(panel.last_screen_size);

        // Safe Mode defaults to ON — render tweaks work while non-render modules are blocked
        assert!(cfg.safe_mode);
        let top = TopBarRects::compute(panel.last_screen_size);
        let safe_pt = [top.btn_safe_mode[0] + 10.0, top.btn_safe_mode[1] + 9.0];

        // Left-click Gamma (index 1 in RENDER plate) toggles it ON immediately even in Safe Mode
        let gamma_pt = plate_entry_center(&panel, TabCategory::Render, 1);
        let act = panel.mouse_pressed(gamma_pt, 0, &mut cfg, ctx);
        assert!(act.config_changed);
        assert!(cfg.gamma.enabled);

        // Left-click Freecam (index 10 in RENDER plate) triggers toggle_freecam
        let fc_pt = plate_entry_center(&panel, TabCategory::Render, 10);
        let act = panel.mouse_pressed(fc_pt, 0, &mut cfg, ctx);
        assert!(act.toggle_freecam);

        // Attempting to enable Timer while Safe Mode is ON is blocked
        let timer_pt = plate_entry_center(&panel, TabCategory::Movement, 0);
        let act = panel.mouse_pressed(timer_pt, 0, &mut cfg, ctx);
        assert!(!act.config_changed);
        assert!(!cfg.timer.enabled);

        // Disable Safe Mode via top bar -> now Timer and AutoClicker can be enabled
        let act = panel.mouse_pressed(safe_pt, 0, &mut cfg, ctx);
        assert!(act.config_changed);
        assert!(!cfg.safe_mode);

        panel.mouse_pressed(timer_pt, 0, &mut cfg, ctx);
        assert!(cfg.timer.enabled);
        let clicker_pt = plate_entry_center(&panel, TabCategory::Interaction, 0);
        panel.mouse_pressed(clicker_pt, 0, &mut cfg, ctx);
        assert!(cfg.autoclicker.enabled);

        // Re-enable Safe Mode -> disables Timer & AutoClicker, keeps Gamma ON
        let act = panel.mouse_pressed(safe_pt, 0, &mut cfg, ctx);
        assert!(act.config_changed);
        assert!(cfg.safe_mode);
        assert!(cfg.gamma.enabled, "render tweaks stay enabled in Safe Mode");
        assert!(!cfg.timer.enabled, "Timer must be disabled by Safe Mode");
        assert!(!cfg.autoclicker.enabled, "AutoClicker must be disabled by Safe Mode");

        // Right-click Gamma opens Gamma settings modal; drag brightness slider
        panel.mouse_pressed(gamma_pt, 1, &mut cfg, ctx);
        assert_eq!(panel.open_settings, Some(Tab::Gamma));
        let m = ModalRects::compute(panel.last_screen_size);
        let slider_y = m.viewport[1] + TOGGLE_ROW_H + ROW_GAP + TOGGLE_ROW_H + ROW_GAP + 22.0;
        let act = panel.mouse_pressed([m.content_x + 10.0, slider_y], 0, &mut cfg, ctx);
        assert!(act.config_changed);
        assert_eq!(cfg.gamma.level, 1.0);
        let act = panel.mouse_dragged([m.content_x + m.content_w - 4.0, slider_y], &mut cfg, ctx);
        assert!(act.config_changed);
        assert_eq!(cfg.gamma.level, 15.0);
        panel.mouse_released();

        // Escape closes settings modal back to plates
        let esc_act = panel.key_pressed("key.keyboard.escape");
        assert!(esc_act.consumed);
        assert!(panel.open_settings.is_none());

        // Drag RENDER plate header
        let old_pos = panel.plates[TabCategory::Render.index()].pos;
        let header_pt = [old_pos[0] + 20.0, old_pos[1] + 10.0];
        panel.mouse_pressed(header_pt, 0, &mut cfg, ctx);
        panel.mouse_dragged([header_pt[0] + 35.0, header_pt[1] + 20.0], &mut cfg, ctx);
        panel.mouse_released();
        let new_pos = panel.plates[TabCategory::Render.index()].pos;
        assert_eq!(new_pos, [old_pos[0] + 35.0, old_pos[1] + 20.0]);

        // Right-click RENDER plate header collapses it
        panel.mouse_pressed([new_pos[0] + 20.0, new_pos[1] + 10.0], 1, &mut cfg, ctx);
        assert!(panel.plates[TabCategory::Render.index()].collapsed);

        // Clicking top-bar Close button closes ClickGUI
        let close_act = panel.mouse_pressed(
            [top.btn_close[0] + 6.0, top.btn_close[1] + 6.0],
            0,
            &mut cfg,
            ctx,
        );
        assert!(close_act.close_panel);
    }

    #[test]
    fn waypoints_modal_text_input_and_enter_triggers_add() {
        let mut cfg = SuiteConfig::default();
        let kb = SuiteKeybinds::default();
        let ctx = test_ctx(&kb, &[]);
        let mut panel = PanelState {
            last_screen_size: [640.0, 360.0],
            ..PanelState::default()
        };
        panel.open_module_settings(Tab::Waypoints);
        let m = ModalRects::compute(panel.last_screen_size);
        let input_y = m.viewport[1] + TOGGLE_ROW_H + ROW_GAP + 18.0;
        let act = panel.mouse_pressed([m.content_x + 20.0, input_y], 0, &mut cfg, ctx);
        assert!(act.consumed);
        assert!(panel.is_text_focused());
        assert!(panel.char_typed('H'));
        assert!(panel.char_typed('o'));
        assert!(panel.char_typed('m'));
        assert!(panel.char_typed('e'));
        let enter_act = panel.key_pressed("key.keyboard.enter");
        assert!(enter_act.add_waypoint_here);
        assert!(!panel.is_text_focused());
        assert_eq!(panel.take_waypoint_name_draft(), "Home");
    }
}
