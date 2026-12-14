//! In-game Souvenir configuration panel (opened via the configured menu key, default Right Shift).
//! Pure layout, hit-testing, interaction, and rendering via [`PanelCanvas`] so it can be
//! thoroughly unit-tested without game state.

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
use crate::config::{CONFIG_FILE_NAME, SuiteConfig};
use crate::elytra::{
    ELYTRA_LINE_WIDTH_STEP, ELYTRA_MAX_LINE_WIDTH, ELYTRA_MAX_RANGE, ELYTRA_MIN_LINE_WIDTH,
    ELYTRA_MIN_RANGE, ELYTRA_RANGE_STEP,
};
use crate::freecam;
use crate::keybinds::SuiteKeybinds;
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

pub const SUITE_VERSION: &str = "1.7.0";

// Palette (ARGB)
const BACKDROP_DIM: u32 = 0x6400_0000;
const PANEL_BG: u32 = 0xEE10_151E;
const PANEL_BORDER: u32 = 0xFF28_3447;
const HEADER_BG_TOP: u32 = 0xFF16_1E2B;
const HEADER_BG_BOT: u32 = 0xFF12_1824;
const SIDEBAR_BG: u32 = 0xFF0C_1018;
const FOOTER_BG: u32 = 0xFF0B_0F16;
const DIVIDER: u32 = 0xFF20_2A3B;

const ACCENT: u32 = 0xFF38_BDF8;
const ACCENT_SOFT: u32 = 0x3338_BDF8;
const SECTION_RENDER: u32 = 0xFF38_BDF8;
const SECTION_MOVEMENT: u32 = 0xFF22_C55E;
const SECTION_INTERACTION: u32 = 0xFFF5_9E0B;
const TAB_HOVER: u32 = 0x2294_A3B8;
const ROW_BG: u32 = 0xFF15_1C28;
const ROW_HOVER: u32 = 0xFF1B_2434;
const BTN_BG: u32 = 0xFF1D_2636;
const BTN_HOVER: u32 = 0xFF28_354B;
const CLOSE_HOVER: u32 = 0xFFDC_2626;

const TEXT_PRIMARY: u32 = 0xFFF8_FAFC;
const TEXT_MUTED: u32 = 0xFF94_A3B8;
const TEXT_DIM: u32 = 0xFF64_748B;

const STATUS_ON: u32 = 0xFF22_C55E;
const STATUS_OFF: u32 = 0xFF47_5569;
const TRACK_BG: u32 = 0xFF26_3144;
const SCROLL_TRACK: u32 = 0x551E_293B;
const SCROLL_THUMB: u32 = 0xBB47_5569;

const HEADER_H: f32 = 28.0;
const FOOTER_H: f32 = 20.0;
const SIDEBAR_W: f32 = 136.0;
const SIDEBAR_PAD_TOP: f32 = 5.0;
const SIDEBAR_HEADER_H: f32 = 14.0;
const CONTENT_PAD: f32 = 10.0;
const TAB_H: f32 = 19.0;
const TAB_GAP: f32 = 2.0;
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
    General,
    Render,
    Movement,
    Interaction,
}

impl TabCategory {
    pub fn label(self) -> &'static str {
        match self {
            TabCategory::General => "GENERAL",
            TabCategory::Render => "RENDER",
            TabCategory::Movement => "MOVEMENT",
            TabCategory::Interaction => "INTERACTION",
        }
    }

    fn accent(self) -> u32 {
        match self {
            TabCategory::General => ACCENT,
            TabCategory::Render => SECTION_RENDER,
            TabCategory::Movement => SECTION_MOVEMENT,
            TabCategory::Interaction => SECTION_INTERACTION,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    General,
    // Render modules
    XRay,
    Gamma,
    NoFog,
    Esp,
    BlockEsp,
    Waypoints,
    Elytra,
    NewChunks,
    // Movement modules
    Timer,
    Scaffold,
    BoatFly,
    Freecam,
    // Interaction modules
    AutoFish,
    Bridging,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SidebarItem {
    Header(TabCategory),
    Tab(Tab),
}

const SIDEBAR_ITEMS: [SidebarItem; 18] = [
    SidebarItem::Tab(Tab::General),
    SidebarItem::Header(TabCategory::Render),
    SidebarItem::Tab(Tab::XRay),
    SidebarItem::Tab(Tab::Gamma),
    SidebarItem::Tab(Tab::NoFog),
    SidebarItem::Tab(Tab::Esp),
    SidebarItem::Tab(Tab::BlockEsp),
    SidebarItem::Tab(Tab::Waypoints),
    SidebarItem::Tab(Tab::Elytra),
    SidebarItem::Tab(Tab::NewChunks),
    SidebarItem::Header(TabCategory::Movement),
    SidebarItem::Tab(Tab::Timer),
    SidebarItem::Tab(Tab::Scaffold),
    SidebarItem::Tab(Tab::BoatFly),
    SidebarItem::Tab(Tab::Freecam),
    SidebarItem::Header(TabCategory::Interaction),
    SidebarItem::Tab(Tab::AutoFish),
    SidebarItem::Tab(Tab::Bridging),
];

impl Tab {
    #[cfg(test)]
    pub const ALL: [Tab; 15] = [
        Tab::General,
        Tab::XRay,
        Tab::Gamma,
        Tab::NoFog,
        Tab::Esp,
        Tab::BlockEsp,
        Tab::Waypoints,
        Tab::Elytra,
        Tab::NewChunks,
        Tab::Timer,
        Tab::Scaffold,
        Tab::BoatFly,
        Tab::Freecam,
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
            | Tab::BlockEsp
            | Tab::Waypoints
            | Tab::Elytra
            | Tab::NewChunks => TabCategory::Render,
            Tab::Timer | Tab::Scaffold | Tab::BoatFly | Tab::Freecam => TabCategory::Movement,
            Tab::AutoFish | Tab::Bridging => TabCategory::Interaction,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Tab::General => "General",
            Tab::XRay => "X-Ray",
            Tab::Gamma => "Gamma",
            Tab::NoFog => "NoFog",
            Tab::Esp => "Player ESP",
            Tab::BlockEsp => "Block ESP",
            Tab::Waypoints => "Waypoints",
            Tab::Elytra => "Elytra Finder",
            Tab::NewChunks => "NewChunks",
            Tab::Timer => "Timer",
            Tab::Scaffold => "Scaffold",
            Tab::BoatFly => "Boat Fly",
            Tab::Freecam => "Freecam",
            Tab::AutoFish => "AutoFish",
            Tab::Bridging => "Bridging",
        }
    }

    pub fn hotkey_badge(self, kb: &SuiteKeybinds) -> Option<String> {
        match self {
            Tab::General => None,
            Tab::XRay => Some(kb.xray.badge()),
            Tab::Gamma => Some(kb.gamma.badge()),
            Tab::NoFog => Some(kb.nofog.badge()),
            Tab::Esp => Some(kb.esp.badge()),
            Tab::BlockEsp => Some(kb.block_esp.badge()),
            Tab::Waypoints => Some(kb.waypoints.badge()),
            Tab::Elytra => Some(kb.elytra.badge()),
            Tab::NewChunks => Some(kb.newchunks.badge()),
            Tab::Timer => Some(kb.timer.badge()),
            Tab::Scaffold => Some(kb.scaffold.badge()),
            Tab::BoatFly => Some(kb.boatfly.badge()),
            Tab::Freecam => Some(kb.freecam.badge()),
            Tab::AutoFish => Some(kb.autofish.badge()),
            Tab::Bridging => Some(kb.bridging.badge()),
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Tab::General => "Souvenir preferences, live keybinds, and file persistence",
            Tab::XRay => "Fast chunk-mesher ore & block filters (LOD-free)",
            Tab::Gamma => "Fullbright & brightness boost (works on all servers)",
            Tab::NoFog => "Independent fog removal by environment type",
            Tab::Esp => "Glowing player outlines, self view, optional boxes & tracers",
            Tab::BlockEsp => "3D highlights for spawners, chests, portals, sculk & rare blocks",
            Tab::Waypoints => "3D beacons, floating labels, Nether sync & coordinate file backups",
            Tab::Elytra => "Long-range End Ship / Elytra / End City scanner, beacons & seed radar",
            Tab::NewChunks => "Highlight newly generated vs previously visited chunks",
            Tab::Timer => "Adjust client game tick speed multiplier (0.10x - 5.00x)",
            Tab::Scaffold => "Auto-place solid blocks beneath your feet while moving or towering",
            Tab::BoatFly => "3D flight while riding a boat (WASD, Space up, Ctrl down)",
            Tab::Freecam => "Detached flying camera with mouse-wheel speed",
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
            Tab::BlockEsp => Some(cfg.block_esp.enabled),
            Tab::Waypoints => Some(cfg.waypoints.enabled),
            Tab::Elytra => Some(cfg.elytra.enabled),
            Tab::NewChunks => Some(cfg.newchunks.enabled),
            Tab::Timer => Some(cfg.timer.enabled),
            Tab::Scaffold => Some(cfg.scaffold.enabled),
            Tab::BoatFly => Some(cfg.boatfly.enabled),
            Tab::Freecam => Some(freecam_active),
            Tab::AutoFish => Some(cfg.autofish.enabled),
            Tab::Bridging => Some(cfg.bridging_enabled),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlId {
    // General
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
    // Movement: Freecam
    FreecamActive,
    FreecamNoclip,
    FreecamSpeed,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DragTarget {
    Slider(ControlId),
    ColorChannel(ControlId, u8), // 0 = R, 1 = G, 2 = B
}

#[derive(Clone, Debug, PartialEq)]
enum RowKind {
    Toggle {
        id: ControlId,
        label: String,
        value: bool,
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

#[derive(Clone, Debug)]
pub struct PanelState {
    pub tab: Tab,
    pub scroll: f32,
    pub sidebar_scroll: f32,
    pub last_screen_size: [f32; 2],
    drag: Option<DragTarget>,
    focused_input: Option<ControlId>,
    waypoint_name_draft: String,
    status_text: Option<&'static str>,
    status_ticks: u16,
}

impl Default for PanelState {
    fn default() -> Self {
        Self {
            tab: Tab::Gamma,
            scroll: 0.0,
            sidebar_scroll: 0.0,
            last_screen_size: [640.0, 360.0],
            drag: None,
            focused_input: None,
            waypoint_name_draft: String::new(),
            status_text: None,
            status_ticks: 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct PanelRects {
    panel: [f32; 4],
    header: [f32; 4],
    sidebar: [f32; 4],
    content: [f32; 4],
    footer: [f32; 4],
    btn_save: [f32; 4],
    btn_reload: [f32; 4],
    btn_reset: [f32; 4],
    btn_close: [f32; 4],
}

impl PanelRects {
    fn compute(screen: [f32; 2]) -> Self {
        let sw = screen[0].max(320.0);
        let sh = screen[1].max(240.0);
        let pw = (sw - 32.0).clamp(310.0, 548.0);
        let ph = (sh - 24.0).clamp(220.0, 368.0);
        let px = ((sw - pw) * 0.5).floor();
        let py = ((sh - ph) * 0.5).floor();

        let header = [px, py, pw, HEADER_H];
        let footer = [px, py + ph - FOOTER_H, pw, FOOTER_H];
        let body_y = py + HEADER_H;
        let body_h = (ph - HEADER_H - FOOTER_H).max(80.0);
        let sidebar = [px, body_y, SIDEBAR_W, body_h];
        let content = [px + SIDEBAR_W, body_y, (pw - SIDEBAR_W).max(120.0), body_h];

        let btn_y = py + 5.0;
        let btn_h = 18.0;
        let btn_close = [px + pw - 24.0, btn_y, 18.0, btn_h];
        let btn_reset = [btn_close[0] - 44.0, btn_y, 40.0, btn_h];
        let btn_reload = [btn_reset[0] - 48.0, btn_y, 44.0, btn_h];
        let btn_save = [btn_reload[0] - 40.0, btn_y, 36.0, btn_h];

        Self {
            panel: [px, py, pw, ph],
            header,
            sidebar,
            content,
            footer,
            btn_save,
            btn_reload,
            btn_reset,
            btn_close,
        }
    }

    fn sidebar_total_height() -> f32 {
        let mut h = SIDEBAR_PAD_TOP;
        for &item in &SIDEBAR_ITEMS {
            match item {
                SidebarItem::Header(_) => h += SIDEBAR_HEADER_H + 2.0,
                SidebarItem::Tab(_) => h += TAB_H + TAB_GAP,
            }
        }
        h + SIDEBAR_PAD_TOP
    }

    fn sidebar_item_rects(&self, scroll: f32) -> Vec<(SidebarItem, [f32; 4])> {
        let x = self.sidebar[0] + 5.0;
        let w = self.sidebar[2] - 11.0;
        let mut y = self.sidebar[1] + SIDEBAR_PAD_TOP - scroll;
        let mut out = Vec::with_capacity(SIDEBAR_ITEMS.len());
        for &item in &SIDEBAR_ITEMS {
            match item {
                SidebarItem::Header(_) => {
                    out.push((item, [x, y, w, SIDEBAR_HEADER_H]));
                    y += SIDEBAR_HEADER_H + 2.0;
                }
                SidebarItem::Tab(_) => {
                    out.push((item, [x, y, w, TAB_H]));
                    y += TAB_H + TAB_GAP;
                }
            }
        }
        out
    }

    #[cfg(test)]
    fn tab_rect(&self, target: Tab, scroll: f32) -> [f32; 4] {
        self.sidebar_item_rects(scroll)
            .into_iter()
            .find_map(|(item, rect)| match item {
                SidebarItem::Tab(t) if t == target => Some(rect),
                _ => None,
            })
            .expect("tab must exist in SIDEBAR_ITEMS")
    }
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
        if self.focused_input != Some(ControlId::WaypointNameInput) {
            return action;
        }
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
        let rects = PanelRects::compute(size);

        // Backdrop dim
        canvas.fill([0.0, 0.0, size[0], size[1]], BACKDROP_DIM);

        // Outer border + background
        let p = rects.panel;
        canvas.fill([p[0] - 1.0, p[1] - 1.0, p[2] + 2.0, p[3] + 2.0], PANEL_BORDER);
        canvas.fill(p, PANEL_BG);

        // Header
        canvas.fill_gradient(rects.header, HEADER_BG_TOP, HEADER_BG_BOT);
        canvas.fill([p[0], p[1], 3.0, HEADER_H], ACCENT);
        canvas.fill([p[0], p[1] + HEADER_H - 1.0, p[2], 1.0], DIVIDER);

        canvas.text("SOUVENIR", [p[0] + 10.0, p[1] + 10.0], TEXT_PRIMARY, true);
        let title_w = canvas.text_width("SOUVENIR");
        canvas.text(
            &format!("v{SUITE_VERSION}"),
            [p[0] + 16.0 + title_w, p[1] + 10.0],
            ACCENT,
            false,
        );

        draw_button(canvas, rects.btn_save, "Save", hit(mouse, rects.btn_save), BTN_HOVER);
        draw_button(
            canvas,
            rects.btn_reload,
            "Reload",
            hit(mouse, rects.btn_reload),
            BTN_HOVER,
        );
        draw_button(
            canvas,
            rects.btn_reset,
            "Reset",
            hit(mouse, rects.btn_reset),
            BTN_HOVER,
        );
        draw_button(
            canvas,
            rects.btn_close,
            "X",
            hit(mouse, rects.btn_close),
            CLOSE_HOVER,
        );

        // Sidebar with categorized RENDER / INTERACTION sections
        canvas.fill(rects.sidebar, SIDEBAR_BG);
        canvas.fill(
            [
                rects.sidebar[0] + rects.sidebar[2] - 1.0,
                rects.sidebar[1],
                1.0,
                rects.sidebar[3],
            ],
            DIVIDER,
        );

        let sb_total_h = PanelRects::sidebar_total_height();
        let sb_max_scroll = (sb_total_h - rects.sidebar[3]).max(0.0);
        self.sidebar_scroll = self.sidebar_scroll.clamp(0.0, sb_max_scroll);

        canvas.push_clip(rects.sidebar);
        let mouse_in_sidebar = hit(mouse, rects.sidebar);
        for (item, tr) in rects.sidebar_item_rects(self.sidebar_scroll) {
            if tr[1] + tr[3] < rects.sidebar[1] - 2.0
                || tr[1] > rects.sidebar[1] + rects.sidebar[3] + 2.0
            {
                continue;
            }
            match item {
                SidebarItem::Header(cat) => {
                    canvas.fill([tr[0] + 2.0, tr[1] + 2.0, tr[2] - 4.0, 1.0], DIVIDER);
                    canvas.text(cat.label(), [tr[0] + 5.0, tr[1] + 5.0], cat.accent(), false);
                }
                SidebarItem::Tab(tab) => {
                    let selected = tab == self.tab;
                    let hovered = mouse_in_sidebar && hit(mouse, tr);
                    let cat_accent = tab.category().accent();
                    if selected {
                        canvas.fill(tr, (cat_accent & 0x00FF_FFFF) | 0x2E00_0000);
                        canvas.fill([tr[0], tr[1], 2.5, tr[3]], cat_accent);
                    } else if hovered {
                        canvas.fill(tr, TAB_HOVER);
                    }

                    let label_x = tr[0] + 7.0;
                    let label_y = tr[1] + ((tr[3] - 8.0) * 0.5).floor();
                    canvas.text(
                        tab.label(),
                        [label_x, label_y],
                        if selected { TEXT_PRIMARY } else { TEXT_MUTED },
                        selected,
                    );

                    // Status dot + live user-bound hotkey badge on right side of sidebar tab
                    let mut right_x = tr[0] + tr[2] - 4.0;
                    if let Some(is_on) = tab.enabled_indicator(cfg, ctx.freecam_active) {
                        let dot_size = 5.0;
                        right_x -= dot_size;
                        canvas.fill(
                            [
                                right_x,
                                tr[1] + ((tr[3] - dot_size) * 0.5).floor(),
                                dot_size,
                                dot_size,
                            ],
                            if is_on { STATUS_ON } else { STATUS_OFF },
                        );
                        right_x -= 4.0;
                    }
                    if let Some(hk) = tab.hotkey_badge(ctx.keybinds) {
                        let hk_w = canvas.text_width(&hk);
                        right_x -= hk_w;
                        canvas.text(&hk, [right_x, label_y], TEXT_DIM, false);
                    }
                }
            }
        }
        canvas.pop_clip();

        if sb_max_scroll > 0.5 {
            let sb_x = rects.sidebar[0] + rects.sidebar[2] - 4.0;
            canvas.fill([sb_x, rects.sidebar[1] + 2.0, 2.0, rects.sidebar[3] - 4.0], SCROLL_TRACK);
            let track_h = rects.sidebar[3] - 4.0;
            let thumb_h = (track_h * (rects.sidebar[3] / sb_total_h)).clamp(16.0, track_h);
            let thumb_y = rects.sidebar[1] + 2.0 + (self.sidebar_scroll / sb_max_scroll) * (track_h - thumb_h);
            canvas.fill([sb_x, thumb_y, 2.0, thumb_h], SCROLL_THUMB);
        }

        // Content header (tab title + category pill + subtitle)
        let cx = rects.content[0] + CONTENT_PAD;
        let cy = rects.content[1] + 8.0;
        let cw = (rects.content[2] - CONTENT_PAD * 2.0 - 6.0).max(80.0);
        canvas.text(self.tab.label(), [cx, cy], TEXT_PRIMARY, true);
        let cat = self.tab.category();
        let cat_label = cat.label();
        let cat_w = canvas.text_width(cat_label) + 10.0;
        let cat_x = cx + cw - cat_w;
        canvas.fill([cat_x, cy - 1.0, cat_w, 11.0], (cat.accent() & 0x00FF_FFFF) | 0x2600_0000);
        canvas.text(cat_label, [cat_x + 5.0, cy + 1.0], cat.accent(), false);
        canvas.text(self.tab.subtitle(), [cx, cy + 12.0], TEXT_DIM, false);
        canvas.fill([cx, cy + 24.0, cw, 1.0], DIVIDER);

        // Scrollable rows viewport
        let view_y = cy + 29.0;
        let view_h = (rects.content[1] + rects.content[3] - view_y - 6.0).max(20.0);
        let rows = build_rows(
            self.tab,
            cfg,
            ctx,
            &self.waypoint_name_draft,
            self.focused_input,
        );
        let total_h = rows_total_height(&rows);
        let max_scroll = (total_h - view_h).max(0.0);
        self.scroll = self.scroll.clamp(0.0, max_scroll);

        canvas.push_clip([rects.content[0], view_y, rects.content[2], view_h]);
        let mut row_y = view_y - self.scroll;
        for row in &rows {
            let rh = row.height();
            if row_y + rh >= view_y - 2.0 && row_y <= view_y + view_h + 2.0 {
                let rr = [cx, row_y, cw, rh];
                let hovered = hit(mouse, [rects.content[0], view_y, rects.content[2], view_h])
                    && hit(mouse, rr);
                draw_row(canvas, rr, row, mouse, hovered);
            }
            row_y += rh + ROW_GAP;
        }
        canvas.pop_clip();

        // Scrollbar if overflowing
        if max_scroll > 0.5 {
            let sb_x = rects.content[0] + rects.content[2] - 6.0;
            canvas.fill([sb_x, view_y, 3.0, view_h], SCROLL_TRACK);
            let thumb_h = (view_h * (view_h / total_h)).clamp(18.0, view_h);
            let thumb_y = view_y + (self.scroll / max_scroll) * (view_h - thumb_h);
            canvas.fill([sb_x, thumb_y, 3.0, thumb_h], SCROLL_THUMB);
        }

        // Footer (shows live rebound menu key)
        let f = rects.footer;
        canvas.fill(f, FOOTER_BG);
        canvas.fill([f[0], f[1], f[2], 1.0], DIVIDER);
        let fy = f[1] + 6.0;
        let left_text = match self.status_text {
            Some(status) => format!("config/{CONFIG_FILE_NAME}  |  {status}"),
            None => format!("config/{CONFIG_FILE_NAME}"),
        };
        canvas.text(
            &left_text,
            [f[0] + 10.0, fy],
            if self.status_text.is_some() {
                STATUS_ON
            } else {
                TEXT_DIM
            },
            false,
        );
        let hint = format!("{} / ESC to close", ctx.keybinds.menu.full_name());
        let hint_w = canvas.text_width(&hint);
        canvas.text(&hint, [f[0] + f[2] - hint_w - 10.0, fy], TEXT_DIM, false);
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
        if button != 0 {
            return action;
        }
        let rects = PanelRects::compute(self.last_screen_size);

        // Clicking outside panel closes it.
        if !hit(mouse, rects.panel) {
            action.close_panel = true;
            return action;
        }

        // Header buttons
        if hit(mouse, rects.btn_close) {
            self.focused_input = None;
            action.close_panel = true;
            return action;
        }
        if hit(mouse, rects.btn_save) {
            self.focused_input = None;
            action.save_now = true;
            self.set_status("Saved!");
            return action;
        }
        if hit(mouse, rects.btn_reload) {
            self.focused_input = None;
            action.reload_now = true;
            self.set_status("Reloaded!");
            return action;
        }
        if hit(mouse, rects.btn_reset) {
            self.focused_input = None;
            action.reset_defaults = true;
            self.set_status("Reset to defaults");
            return action;
        }

        // Sidebar tabs
        if hit(mouse, rects.sidebar) {
            self.focused_input = None;
            for (item, tr) in rects.sidebar_item_rects(self.sidebar_scroll) {
                if let SidebarItem::Tab(tab) = item
                    && hit(mouse, tr)
                {
                    if self.tab != tab {
                        self.tab = tab;
                        self.scroll = 0.0;
                        self.drag = None;
                    }
                    return action;
                }
            }
            return action;
        }

        // Content rows
        let cx = rects.content[0] + CONTENT_PAD;
        let cy = rects.content[1] + 8.0;
        let cw = (rects.content[2] - CONTENT_PAD * 2.0 - 6.0).max(80.0);
        let view_y = cy + 29.0;
        let view_h = (rects.content[1] + rects.content[3] - view_y - 6.0).max(20.0);
        let viewport = [rects.content[0], view_y, rects.content[2], view_h];
        if !hit(mouse, viewport) {
            self.focused_input = None;
            return action;
        }

        let rows = build_rows(
            self.tab,
            cfg,
            ctx,
            &self.waypoint_name_draft,
            self.focused_input,
        );
        self.focused_input = None;
        let mut row_y = view_y - self.scroll;
        for row in rows {
            let rh = row.height();
            let rr = [cx, row_y, cw, rh];
            if hit(mouse, rr) {
                match row {
                    RowKind::Toggle { id, .. } => {
                        if id == ControlId::FreecamActive {
                            action.toggle_freecam = true;
                        } else if toggle_control(cfg, id) {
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
        let rects = PanelRects::compute(self.last_screen_size);
        let cx = rects.content[0] + CONTENT_PAD;
        let cy = rects.content[1] + 8.0;
        let cw = (rects.content[2] - CONTENT_PAD * 2.0 - 6.0).max(80.0);
        let view_y = cy + 29.0;

        let rows = build_rows(
            self.tab,
            cfg,
            ctx,
            &self.waypoint_name_draft,
            self.focused_input,
        );
        let mut row_y = view_y - self.scroll;
        for row in rows {
            let rh = row.height();
            let rr = [cx, row_y, cw, rh];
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
        let rects = PanelRects::compute(self.last_screen_size);
        if hit(mouse, rects.sidebar) {
            let max_sb = (PanelRects::sidebar_total_height() - rects.sidebar[3]).max(0.0);
            self.sidebar_scroll =
                (self.sidebar_scroll - (scroll_y as f32) * 16.0).clamp(0.0, max_sb);
        } else {
            let view_y = rects.content[1] + 8.0 + 29.0;
            let view_h = (rects.content[1] + rects.content[3] - view_y - 6.0).max(20.0);
            let total_h = rows_total_height(&build_rows(
                self.tab,
                cfg,
                ctx,
                &self.waypoint_name_draft,
                self.focused_input,
            ));
            let max_scroll = (total_h - view_h).max(0.0);
            self.scroll = (self.scroll - (scroll_y as f32) * 18.0).clamp(0.0, max_scroll);
        }
        PanelAction {
            consumed: true,
            ..PanelAction::default()
        }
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
    match tab {
        Tab::General => vec![
            RowKind::Toggle {
                id: ControlId::ChatFeedback,
                label: "Chat Toggle Messages".to_owned(),
                value: cfg.chat_feedback,
            },
            RowKind::Info {
                label: "Config Panel Key",
                value: kb.menu.full_name(),
            },
            RowKind::Info {
                label: "Render Hotkeys",
                value: format!(
                    "{} / {} / {} / {} / {} / {} / {} / {}",
                    kb.xray.badge(),
                    kb.gamma.badge(),
                    kb.nofog.badge(),
                    kb.esp.badge(),
                    kb.block_esp.badge(),
                    kb.waypoints.badge(),
                    kb.elytra.badge(),
                    kb.newchunks.badge(),
                ),
            },
            RowKind::Info {
                label: "Quick Add Waypoint",
                value: kb.waypoint_add.full_name(),
            },
            RowKind::Info {
                label: "Movement Hotkeys",
                value: format!(
                    "{} / {} / {} / {}",
                    kb.timer.badge(),
                    kb.scaffold.badge(),
                    kb.boatfly.badge(),
                    kb.freecam.badge(),
                ),
            },
            RowKind::Info {
                label: "Interaction Hotkeys",
                value: format!("{} / {}", kb.autofish.badge(), kb.bridging.badge()),
            },
            RowKind::Info {
                label: "Rebind Keys",
                value: "Options -> Controls -> Souvenir".to_owned(),
            },
            RowKind::Info {
                label: "Config File",
                value: format!("config/{CONFIG_FILE_NAME}"),
            },
        ],
        Tab::XRay => vec![
            RowKind::Toggle {
                id: ControlId::XRayEnabled,
                label: format!("Enable X-Ray [{}]", kb.xray.badge()),
                value: cfg.xray.enabled,
            },
            RowKind::Toggle {
                id: ControlId::XRayValuableOres,
                label: "Valuable Ores (Diamond/Gold/Debris)".to_owned(),
                value: cfg.xray.show_valuable_ores,
            },
            RowKind::Toggle {
                id: ControlId::XRayCommonOres,
                label: "Common Ores (Iron/Coal/Copper)".to_owned(),
                value: cfg.xray.show_common_ores,
            },
            RowKind::Toggle {
                id: ControlId::XRaySpawners,
                label: "Spawners, Vaults & Sculk Shriekers".to_owned(),
                value: cfg.xray.show_spawners,
            },
            RowKind::Toggle {
                id: ControlId::XRayContainers,
                label: "Containers & Loot".to_owned(),
                value: cfg.xray.show_containers,
            },
            RowKind::Toggle {
                id: ControlId::XRayPortals,
                label: "Portals & Rare Utility".to_owned(),
                value: cfg.xray.show_portals,
            },
            RowKind::Toggle {
                id: ControlId::XRayFluids,
                label: "Fluids (Water / Lava)".to_owned(),
                value: cfg.xray.show_fluids,
            },
            RowKind::Toggle {
                id: ControlId::XRayRedstone,
                label: "Redstone & Rails".to_owned(),
                value: cfg.xray.show_redstone,
            },
            RowKind::Toggle {
                id: ControlId::XRayStructures,
                label: "Structure Hints".to_owned(),
                value: cfg.xray.show_structures,
            },
        ],
        Tab::Gamma => vec![
            RowKind::Toggle {
                id: ControlId::GammaEnabled,
                label: format!("Enable Gamma [{}]", kb.gamma.badge()),
                value: cfg.gamma.enabled,
            },
            RowKind::Toggle {
                id: ControlId::GammaFullbright,
                label: "Pure Fullbright Lightmap".to_owned(),
                value: cfg.gamma.fullbright,
            },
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
            RowKind::Toggle {
                id: ControlId::NoFogEnabled,
                label: format!("Enable NoFog [{}]", kb.nofog.badge()),
                value: cfg.nofog.enabled,
            },
            RowKind::Toggle {
                id: ControlId::NoFogAtmospheric,
                label: "Clear Atmospheric / Distance Fog".to_owned(),
                value: cfg.nofog.atmospheric,
            },
            RowKind::Toggle {
                id: ControlId::NoFogWater,
                label: "Clear Underwater Fog".to_owned(),
                value: cfg.nofog.water,
            },
            RowKind::Toggle {
                id: ControlId::NoFogLava,
                label: "Clear Lava Fog".to_owned(),
                value: cfg.nofog.lava,
            },
            RowKind::Toggle {
                id: ControlId::NoFogPowderSnow,
                label: "Clear Powder Snow Fog".to_owned(),
                value: cfg.nofog.powder_snow,
            },
        ],
        Tab::Esp => vec![
            RowKind::Toggle {
                id: ControlId::EspEnabled,
                label: format!("Enable Player ESP [{}]", kb.esp.badge()),
                value: cfg.esp.enabled,
            },
            RowKind::Toggle {
                id: ControlId::EspOutline,
                label: "Glowing Player Outlines".to_owned(),
                value: cfg.esp.show_outline,
            },
            RowKind::Toggle {
                id: ControlId::EspShowSelf,
                label: "Show Self (F5 / Freecam)".to_owned(),
                value: cfg.esp.show_self,
            },
            RowKind::Toggle {
                id: ControlId::EspNameTags,
                label: "Force Player Name Tags".to_owned(),
                value: cfg.esp.force_nametags,
            },
            RowKind::Toggle {
                id: ControlId::EspTracers,
                label: "Crosshair Tracers".to_owned(),
                value: cfg.esp.show_tracers,
            },
            RowKind::Toggle {
                id: ControlId::EspBox,
                label: "3D Bounding Boxes (Optional)".to_owned(),
                value: cfg.esp.show_box,
            },
            RowKind::Toggle {
                id: ControlId::EspFill,
                label: "Translucent Box Fill (Optional)".to_owned(),
                value: cfg.esp.show_fill,
            },
            RowKind::Toggle {
                id: ControlId::EspThroughWalls,
                label: "Render Boxes/Tracers Through Walls".to_owned(),
                value: cfg.esp.through_walls,
            },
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
                label: "Player Color",
                rgb: cfg.esp.color,
            },
            RowKind::Color {
                id: ControlId::EspSneakColor,
                label: "Sneaking Color",
                rgb: cfg.esp.sneak_color,
            },
        ],
        Tab::BlockEsp => vec![
            RowKind::Toggle {
                id: ControlId::BlockEspEnabled,
                label: format!("Enable Block ESP [{}]", kb.block_esp.badge()),
                value: cfg.block_esp.enabled,
            },
            RowKind::Toggle {
                id: ControlId::BlockEspSpawners,
                label: "Spawners, Trial Spawners & Vaults".to_owned(),
                value: cfg.block_esp.show_spawners,
            },
            RowKind::Toggle {
                id: ControlId::BlockEspChests,
                label: "Chests, Ender Chests, Barrels & Shulkers".to_owned(),
                value: cfg.block_esp.show_chests,
            },
            RowKind::Toggle {
                id: ControlId::BlockEspPortals,
                label: "End Portals, Gateways & Nether Portals".to_owned(),
                value: cfg.block_esp.show_portals,
            },
            RowKind::Toggle {
                id: ControlId::BlockEspSculk,
                label: "Sculk Shriekers & Ancient City".to_owned(),
                value: cfg.block_esp.show_sculk,
            },
            RowKind::Toggle {
                id: ControlId::BlockEspSpecial,
                label: "Rare (Beacons, Amethyst, Sus Sand, Creaking)".to_owned(),
                value: cfg.block_esp.show_special,
            },
            RowKind::Toggle {
                id: ControlId::BlockEspOres,
                label: "Valuable Ores (Diamond, Emerald, Debris)".to_owned(),
                value: cfg.block_esp.show_ores,
            },
            RowKind::Toggle {
                id: ControlId::BlockEspBox,
                label: "3D Wireframe Boxes".to_owned(),
                value: cfg.block_esp.show_box,
            },
            RowKind::Toggle {
                id: ControlId::BlockEspFill,
                label: "Translucent Box Fill".to_owned(),
                value: cfg.block_esp.show_fill,
            },
            RowKind::Toggle {
                id: ControlId::BlockEspTracers,
                label: "Crosshair Tracers (Nearest 24)".to_owned(),
                value: cfg.block_esp.show_tracers,
            },
            RowKind::Toggle {
                id: ControlId::BlockEspThroughWalls,
                label: "Render Through Walls".to_owned(),
                value: cfg.block_esp.through_walls,
            },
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
                RowKind::Toggle {
                    id: ControlId::WaypointsEnabled,
                    label: format!("Enable Waypoints [{}]", kb.waypoints.badge()),
                    value: cfg.waypoints.enabled,
                },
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
                RowKind::Toggle {
                    id: ControlId::WaypointsLabels,
                    label: "3D Floating Name Labels".to_owned(),
                    value: cfg.waypoints.show_labels,
                },
                RowKind::Toggle {
                    id: ControlId::WaypointsCoords,
                    label: "Show X/Y/Z Coords in Labels".to_owned(),
                    value: cfg.waypoints.show_coords,
                },
                RowKind::Toggle {
                    id: ControlId::WaypointsBeacon,
                    label: "Vertical Beacon Beams".to_owned(),
                    value: cfg.waypoints.show_beacon,
                },
                RowKind::Toggle {
                    id: ControlId::WaypointsBox,
                    label: "3D Block Marker Boxes".to_owned(),
                    value: cfg.waypoints.show_box,
                },
                RowKind::Toggle {
                    id: ControlId::WaypointsTracers,
                    label: "Crosshair Tracer Lines".to_owned(),
                    value: cfg.waypoints.show_tracers,
                },
                RowKind::Toggle {
                    id: ControlId::WaypointsThroughWalls,
                    label: "See Through Walls".to_owned(),
                    value: cfg.waypoints.through_walls,
                },
                RowKind::Toggle {
                    id: ControlId::WaypointsCurrentWorldOnly,
                    label: "Current World / Server Only".to_owned(),
                    value: cfg.waypoints.current_world_only,
                },
                RowKind::Toggle {
                    id: ControlId::WaypointsNetherSync,
                    label: "Nether / Overworld Sync (x8)".to_owned(),
                    value: cfg.waypoints.nether_sync,
                },
                RowKind::Toggle {
                    id: ControlId::WaypointsAutoDeath,
                    label: "Auto Death Waypoint".to_owned(),
                    value: cfg.waypoints.auto_death,
                },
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
            RowKind::Toggle {
                id: ControlId::ElytraEnabled,
                label: format!("Enable Elytra Finder [{}]", kb.elytra.badge()),
                value: cfg.elytra.enabled,
            },
            RowKind::Toggle {
                id: ControlId::ElytraEndOnly,
                label: "Only Active in The End".to_owned(),
                value: cfg.elytra.end_only,
            },
            RowKind::Toggle {
                id: ControlId::ElytraShowElytra,
                label: "Detect Elytra Item Frames".to_owned(),
                value: cfg.elytra.show_elytra,
            },
            RowKind::Toggle {
                id: ControlId::ElytraShowShips,
                label: "Detect End Ships (Dragon Head)".to_owned(),
                value: cfg.elytra.show_ships,
            },
            RowKind::Toggle {
                id: ControlId::ElytraShowCities,
                label: "Detect End Cities (Purpur)".to_owned(),
                value: cfg.elytra.show_cities,
            },
            RowKind::Toggle {
                id: ControlId::ElytraShowPredicted,
                label: "Seed Predictor (Unloaded Cities)".to_owned(),
                value: cfg.elytra.show_predicted,
            },
            RowKind::Toggle {
                id: ControlId::ElytraBox,
                label: "3D Highlight Boxes".to_owned(),
                value: cfg.elytra.show_box,
            },
            RowKind::Toggle {
                id: ControlId::ElytraBeacon,
                label: "Sky Beacon Beams (Far-Projected)".to_owned(),
                value: cfg.elytra.show_beacon,
            },
            RowKind::Toggle {
                id: ControlId::ElytraTracers,
                label: "3D Crosshair Tracers".to_owned(),
                value: cfg.elytra.show_tracers,
            },
            RowKind::Toggle {
                id: ControlId::ElytraHud,
                label: "On-Screen HUD Radar".to_owned(),
                value: cfg.elytra.show_hud,
            },
            RowKind::Toggle {
                id: ControlId::ElytraChatAlerts,
                label: "Chat Discovery Alerts".to_owned(),
                value: cfg.elytra.chat_alerts,
            },
            RowKind::Toggle {
                id: ControlId::ElytraThroughWalls,
                label: "Render Through Walls".to_owned(),
                value: cfg.elytra.through_walls,
            },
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
            RowKind::Toggle {
                id: ControlId::NewChunksEnabled,
                label: format!("Enable NewChunks [{}]", kb.newchunks.badge()),
                value: cfg.newchunks.enabled,
            },
            RowKind::Toggle {
                id: ControlId::NewChunksShowNew,
                label: "Highlight New Chunks (Flowing Updates)".to_owned(),
                value: cfg.newchunks.show_new,
            },
            RowKind::Toggle {
                id: ControlId::NewChunksShowOld,
                label: "Highlight Old Chunks (Pre-Existing Flow)".to_owned(),
                value: cfg.newchunks.show_old,
            },
            RowKind::Toggle {
                id: ControlId::NewChunksFollowPlayerY,
                label: "Follow Player Y Level".to_owned(),
                value: cfg.newchunks.follow_player_y,
            },
            RowKind::Slider {
                id: ControlId::NewChunksRenderY,
                label: "Fixed Render Y (When Follow Off)",
                min: NEWCHUNKS_MIN_Y,
                max: NEWCHUNKS_MAX_Y,
                step: NEWCHUNKS_Y_STEP,
                value: cfg.newchunks.render_y,
                format: SliderFormat::YLevel,
            },
            RowKind::Toggle {
                id: ControlId::NewChunksFill,
                label: "Translucent Chunk Fill".to_owned(),
                value: cfg.newchunks.show_fill,
            },
            RowKind::Toggle {
                id: ControlId::NewChunksOutline,
                label: "Chunk Perimeter Outline".to_owned(),
                value: cfg.newchunks.show_outline,
            },
            RowKind::Toggle {
                id: ControlId::NewChunksThroughWalls,
                label: "Render Through Walls".to_owned(),
                value: cfg.newchunks.through_walls,
            },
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
        Tab::Timer => vec![
            RowKind::Toggle {
                id: ControlId::TimerEnabled,
                label: format!("Enable Timer [{}]", kb.timer.badge()),
                value: cfg.timer.enabled,
            },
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
                value: if cfg.timer.enabled {
                    format!("{:.1} TPS", 20.0 * cfg.timer.speed)
                } else {
                    "20.0 TPS (Vanilla)".to_owned()
                },
            },
        ],
        Tab::Scaffold => vec![
            RowKind::Toggle {
                id: ControlId::ScaffoldEnabled,
                label: format!("Enable Scaffold [{}]", kb.scaffold.badge()),
                value: cfg.scaffold.enabled,
            },
            RowKind::Toggle {
                id: ControlId::ScaffoldAutoSwitch,
                label: "Auto-Switch Hotbar Block".to_owned(),
                value: cfg.scaffold.auto_switch,
            },
            RowKind::Toggle {
                id: ControlId::ScaffoldSafeWalk,
                label: "Safe Walk (Sneak at Edges)".to_owned(),
                value: cfg.scaffold.safe_walk,
            },
            RowKind::Toggle {
                id: ControlId::ScaffoldTower,
                label: "Tower When Holding Space".to_owned(),
                value: cfg.scaffold.tower,
            },
            RowKind::Toggle {
                id: ControlId::ScaffoldKeepY,
                label: "Keep Y Level While Bridging".to_owned(),
                value: cfg.scaffold.keep_y,
            },
            RowKind::Toggle {
                id: ControlId::ScaffoldSwingHand,
                label: "Swing Hand on Place".to_owned(),
                value: cfg.scaffold.swing_hand,
            },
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
        Tab::Freecam => vec![
            RowKind::Toggle {
                id: ControlId::FreecamActive,
                label: format!("Freecam Active [{}]", kb.freecam.badge()),
                value: ctx.freecam_active,
            },
            RowKind::Toggle {
                id: ControlId::FreecamNoclip,
                label: "Noclip (Fly Through Blocks)".to_owned(),
                value: cfg.freecam.noclip,
            },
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
        Tab::AutoFish => vec![
            RowKind::Toggle {
                id: ControlId::AutoFishEnabled,
                label: format!("Enable AutoFish [{}]", kb.autofish.badge()),
                value: cfg.autofish.enabled,
            },
            RowKind::Toggle {
                id: ControlId::AutoFishRecast,
                label: "Auto-Recast After Catch".to_owned(),
                value: cfg.autofish.recast,
            },
            RowKind::Toggle {
                id: ControlId::AutoFishDetectMotion,
                label: "Bobber Motion Fallback".to_owned(),
                value: cfg.autofish.detect_motion,
            },
            RowKind::Toggle {
                id: ControlId::AutoFishProtectRod,
                label: "Protect Low-Durability Rod".to_owned(),
                value: cfg.autofish.protect_rod,
            },
            RowKind::Toggle {
                id: ControlId::AutoFishAntiAfk,
                label: "Anti-AFK (Subtle Left/Right)".to_owned(),
                value: cfg.autofish.anti_afk,
            },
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
            RowKind::Toggle {
                id: ControlId::BridgingEnabled,
                label: format!("Enable Bridging Assist [{}]", kb.bridging.badge()),
                value: cfg.bridging_enabled,
            },
            RowKind::Info {
                label: "Mode",
                value: "Client-side (SP + MP)".to_owned(),
            },
        ],
        Tab::BoatFly => vec![
            RowKind::Toggle {
                id: ControlId::BoatFlyEnabled,
                label: format!("Enable Boat Fly [{}]", kb.boatfly.badge()),
                value: cfg.boatfly.enabled,
            },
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
            RowKind::Toggle {
                id: ControlId::BoatFlyHover,
                label: "Hover (Zero Gravity)".to_owned(),
                value: cfg.boatfly.hover,
            },
            RowKind::Slider {
                id: ControlId::BoatFlyGlide,
                label: "Glide Fall Speed (Hover Off)",
                min: BOATFLY_MIN_GLIDE,
                max: BOATFLY_MAX_GLIDE,
                step: BOATFLY_GLIDE_STEP,
                value: cfg.boatfly.glide_speed,
                format: SliderFormat::Speed,
            },
            RowKind::Toggle {
                id: ControlId::BoatFlyLockYaw,
                label: "Lock Yaw to Camera (WASD Strafe)".to_owned(),
                value: cfg.boatfly.lock_yaw,
            },
            RowKind::Toggle {
                id: ControlId::BoatFlyAntiKick,
                label: "Anti-Kick (MP Vehicle Fly)".to_owned(),
                value: cfg.boatfly.anti_kick,
            },
            RowKind::Toggle {
                id: ControlId::BoatFlyCancelFall,
                label: "No Fall Damage on Landing".to_owned(),
                value: cfg.boatfly.cancel_fall,
            },
            RowKind::Info {
                label: "Controls",
                value: "WASD Move | Space Up | Ctrl Down".to_owned(),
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
        _ if hovered => ROW_HOVER,
        _ => ROW_BG,
    };
    canvas.fill(rect, bg);

    match row {
        RowKind::Toggle { label, value, .. } => {
            let ty = rect[1] + ((rect[3] - 8.0) * 0.5).floor();
            canvas.text(label, [rect[0] + 8.0, ty], TEXT_PRIMARY, false);

            let pill_w = 28.0;
            let pill_h = 12.0;
            let px = rect[0] + rect[2] - pill_w - 8.0;
            let py = rect[1] + ((rect[3] - pill_h) * 0.5).floor();
            canvas.fill([px, py, pill_w, pill_h], if *value { STATUS_ON } else { TRACK_BG });
            let knob_x = if *value { px + pill_w - 10.0 } else { px + 2.0 };
            canvas.fill([knob_x, py + 2.0, 8.0, 8.0], TEXT_PRIMARY);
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

            // Preset swatches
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

            // R / G / B bars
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
            canvas.fill(box_r, SIDEBAR_BG);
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
        ControlId::ChatFeedback => {
            cfg.chat_feedback = !cfg.chat_feedback;
            cfg.autofish.chat_feedback = cfg.chat_feedback;
        }
        ControlId::FreecamNoclip => cfg.freecam.noclip = !cfg.freecam.noclip,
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

    #[test]
    fn renders_all_tabs_with_balanced_clips_categories_and_no_gamma_in_xray() {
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
        for &tab in &Tab::ALL {
            panel.tab = tab;
            let mut canvas = MockCanvas::new(640.0, 360.0);
            panel.render(&mut canvas, [0.0, 0.0], &cfg, ctx);
            assert_eq!(canvas.clips, 0, "push_clip / pop_clip must stay balanced");
            assert!(canvas.fills > 10);
            assert!(canvas.texts.iter().any(|t| t == "SOUVENIR"));
            assert!(canvas.texts.iter().any(|t| t == "RENDER"));
            assert!(canvas.texts.iter().any(|t| t == "MOVEMENT"));
            if tab == Tab::XRay {
                for row in build_rows(Tab::XRay, &cfg, ctx, "", None) {
                    if let RowKind::Toggle { label, .. } = row {
                        let low = label.to_ascii_lowercase();
                        assert!(
                            !low.contains("fullbright") && !low.contains("gamma"),
                            "X-Ray tab must not contain gamma/fullbright controls: {label}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn renders_live_rebound_keybinds_in_sidebar_rows_and_footer() {
        let cfg = SuiteConfig::default();
        let mut kb = SuiteKeybinds::default();
        kb.set(KEY_MENU, "key.keyboard.f8".to_owned(), 0);
        kb.set(KEY_BOATFLY, "key.keyboard.z".to_owned(), 0);
        kb.set(KEY_NEWCHUNKS, "key.keyboard.m".to_owned(), 0);
        let ctx = test_ctx(&kb, &[]);

        let mut panel = PanelState {
            tab: Tab::BoatFly,
            ..PanelState::default()
        };
        let mut canvas = MockCanvas::new(640.0, 360.0);
        panel.render(&mut canvas, [0.0, 0.0], &cfg, ctx);

        assert!(canvas.texts.iter().any(|t| t == "F8 / ESC to close"));
        assert!(canvas.texts.iter().any(|t| t == "Enable Boat Fly [Z]"));
        assert!(canvas.texts.iter().any(|t| t == "Z"));
        assert!(canvas.texts.iter().any(|t| t == "M"));
    }

    #[test]
    fn clicking_tabs_toggles_sliders_and_outside_backdrop_works() {
        let mut cfg = SuiteConfig::default();
        let kb = SuiteKeybinds::default();
        let ctx = test_ctx(&kb, &[]);
        let mut panel = PanelState::default();
        panel.last_screen_size = [640.0, 360.0];
        let rects = PanelRects::compute(panel.last_screen_size);

        // Click Gamma tab toggle (first row in default Gamma tab)
        let cx = rects.content[0] + CONTENT_PAD + 20.0;
        let view_y = rects.content[1] + 8.0 + 29.0;
        let act = panel.mouse_pressed([cx, view_y + 10.0], 0, &mut cfg, ctx);
        assert!(act.config_changed);
        assert!(cfg.gamma.enabled);

        // Drag Gamma brightness slider (row 3: toggle + toggle + slider)
        let slider_y = view_y + TOGGLE_ROW_H + ROW_GAP + TOGGLE_ROW_H + ROW_GAP + 22.0;
        let act = panel.mouse_pressed(
            [rects.content[0] + CONTENT_PAD + 10.0, slider_y],
            0,
            &mut cfg,
            ctx,
        );
        assert!(act.config_changed);
        assert_eq!(cfg.gamma.level, 1.0);
        let act = panel.mouse_dragged(
            [rects.content[0] + rects.content[2] - 10.0, slider_y],
            &mut cfg,
            ctx,
        );
        assert!(act.config_changed);
        assert_eq!(cfg.gamma.level, 15.0);
        panel.mouse_released();

        // Switch to Block ESP tab via sidebar click
        let block_esp_tab = rects.tab_rect(Tab::BlockEsp, 0.0);
        panel.mouse_pressed(
            [block_esp_tab[0] + 10.0, block_esp_tab[1] + 10.0],
            0,
            &mut cfg,
            ctx,
        );
        assert_eq!(panel.tab, Tab::BlockEsp);
        let act = panel.mouse_pressed([cx, view_y + 10.0], 0, &mut cfg, ctx);
        assert!(act.config_changed);
        assert!(cfg.block_esp.enabled);

        // Switch to Elytra Finder tab via sidebar click
        let elytra_tab = rects.tab_rect(Tab::Elytra, 0.0);
        panel.mouse_pressed(
            [elytra_tab[0] + 10.0, elytra_tab[1] + 10.0],
            0,
            &mut cfg,
            ctx,
        );
        assert_eq!(panel.tab, Tab::Elytra);

        // Toggle Elytra Finder on
        let act = panel.mouse_pressed([cx, view_y + 10.0], 0, &mut cfg, ctx);
        assert!(act.config_changed);
        assert!(cfg.elytra.enabled);

        // Switch to NewChunks tab via sidebar click
        let nc_tab = rects.tab_rect(Tab::NewChunks, 0.0);
        panel.mouse_pressed([nc_tab[0] + 10.0, nc_tab[1] + 10.0], 0, &mut cfg, ctx);
        assert_eq!(panel.tab, Tab::NewChunks);

        // Toggle NewChunks on
        let act = panel.mouse_pressed([cx, view_y + 10.0], 0, &mut cfg, ctx);
        assert!(act.config_changed);
        assert!(cfg.newchunks.enabled);

        // Switch to Timer tab (under MOVEMENT) via sidebar click
        let timer_tab = rects.tab_rect(Tab::Timer, 0.0);
        panel.mouse_pressed(
            [timer_tab[0] + 10.0, timer_tab[1] + 10.0],
            0,
            &mut cfg,
            ctx,
        );
        assert_eq!(panel.tab, Tab::Timer);
        let act = panel.mouse_pressed([cx, view_y + 10.0], 0, &mut cfg, ctx);
        assert!(act.config_changed);
        assert!(cfg.timer.enabled);

        // Switch to Scaffold tab (under MOVEMENT) via sidebar click
        let scaf_tab = rects.tab_rect(Tab::Scaffold, 0.0);
        panel.mouse_pressed([scaf_tab[0] + 10.0, scaf_tab[1] + 10.0], 0, &mut cfg, ctx);
        assert_eq!(panel.tab, Tab::Scaffold);
        let act = panel.mouse_pressed([cx, view_y + 10.0], 0, &mut cfg, ctx);
        assert!(act.config_changed);
        assert!(cfg.scaffold.enabled);

        // Switch to Boat Fly tab (under MOVEMENT) via sidebar click
        let boat_tab = rects.tab_rect(Tab::BoatFly, 0.0);
        panel.mouse_pressed([boat_tab[0] + 10.0, boat_tab[1] + 10.0], 0, &mut cfg, ctx);
        assert_eq!(panel.tab, Tab::BoatFly);

        // Toggle Boat Fly on
        let act = panel.mouse_pressed([cx, view_y + 10.0], 0, &mut cfg, ctx);
        assert!(act.config_changed);
        assert!(cfg.boatfly.enabled);

        // Clicking outside closes the panel
        let act = panel.mouse_pressed([2.0, 2.0], 0, &mut cfg, ctx);
        assert!(act.close_panel);
    }

    #[test]
    fn waypoints_tab_text_input_and_enter_triggers_add() {
        let mut cfg = SuiteConfig::default();
        let kb = SuiteKeybinds::default();
        let ctx = test_ctx(&kb, &[]);
        let mut panel = PanelState {
            tab: Tab::Waypoints,
            last_screen_size: [640.0, 360.0],
            ..PanelState::default()
        };
        let rects = PanelRects::compute(panel.last_screen_size);
        let cx = rects.content[0] + CONTENT_PAD + 20.0;
        let view_y = rects.content[1] + 8.0 + 29.0;
        // Row 2 is the TextInput (after Toggle row 1).
        let input_y = view_y + TOGGLE_ROW_H + ROW_GAP + 18.0;
        let act = panel.mouse_pressed([cx, input_y], 0, &mut cfg, ctx);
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
