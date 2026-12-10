//! In-game Horizon Suite configuration panel (opened via Right Shift).
//! Pure layout, hit-testing, interaction, and rendering via [`PanelCanvas`] so it can be
//! thoroughly unit-tested without game state.

use crate::autofish::{
    MAX_DURABILITY_LIMIT, MAX_RECAST_DELAY, MAX_REEL_DELAY, MIN_DURABILITY_LIMIT, MIN_RECAST_DELAY,
    MIN_REEL_DELAY,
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
use crate::render::{
    ESP_FILL_ALPHA_STEP, ESP_LINE_WIDTH_STEP, ESP_MAX_FILL_ALPHA, ESP_MAX_LINE_WIDTH,
    ESP_MAX_RANGE, ESP_MIN_FILL_ALPHA, ESP_MIN_LINE_WIDTH, ESP_MIN_RANGE, ESP_RANGE_STEP,
    GAMMA_MAX, GAMMA_MIN, GAMMA_STEP,
};

pub const SUITE_VERSION: &str = "1.3.0";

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
const SIDEBAR_W: f32 = 118.0;
const CONTENT_PAD: f32 = 10.0;
const TAB_H: f32 = 20.0;
const TAB_GAP: f32 = 2.0;
const ROW_GAP: f32 = 5.0;
const TOGGLE_ROW_H: f32 = 24.0;
const SLIDER_ROW_H: f32 = 34.0;
const COLOR_ROW_H: f32 = 66.0;
const ACTION_ROW_H: f32 = 24.0;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    General,
    Freecam,
    AutoFish,
    XRay,
    Bridging,
    Gamma,
    NoFog,
    Esp,
    Elytra,
    BoatFly,
}

impl Tab {
    pub const ALL: [Tab; 10] = [
        Tab::General,
        Tab::Freecam,
        Tab::AutoFish,
        Tab::XRay,
        Tab::Bridging,
        Tab::Gamma,
        Tab::NoFog,
        Tab::Esp,
        Tab::Elytra,
        Tab::BoatFly,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tab::General => "General",
            Tab::Freecam => "Freecam",
            Tab::AutoFish => "AutoFish",
            Tab::XRay => "X-Ray",
            Tab::Bridging => "Bridging",
            Tab::Gamma => "Gamma",
            Tab::NoFog => "NoFog",
            Tab::Esp => "Player ESP",
            Tab::Elytra => "Elytra Finder",
            Tab::BoatFly => "Boat Fly",
        }
    }

    pub fn hotkey(self) -> Option<&'static str> {
        match self {
            Tab::General => None,
            Tab::Freecam => Some("U"),
            Tab::AutoFish => Some("K"),
            Tab::XRay => Some("X"),
            Tab::Bridging => Some("B"),
            Tab::Gamma => Some("G"),
            Tab::NoFog => Some("N"),
            Tab::Esp => Some("J"),
            Tab::Elytra => Some("Y"),
            Tab::BoatFly => Some("V"),
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Tab::General => "Suite preferences, hotkeys, and file persistence",
            Tab::Freecam => "Detached flying camera with mouse-wheel speed",
            Tab::AutoFish => "Splash & bobber-motion bite detection and auto-recast",
            Tab::XRay => "Chunk-mesher ore & block category filters",
            Tab::Bridging => "Client-side reach-around edge block placement",
            Tab::Gamma => "Fullbright & brightness boost (works on all servers)",
            Tab::NoFog => "Independent fog removal by environment type",
            Tab::Esp => "3D player bounding boxes, fills, tracers, and name tags",
            Tab::Elytra => "End Ship / Elytra / End City scanner, beacons, HUD & seed predictor",
            Tab::BoatFly => "3D flight while riding a boat (WASD, Space up, Ctrl down)",
        }
    }

    pub fn enabled_indicator(self, cfg: &SuiteConfig, freecam_active: bool) -> Option<bool> {
        match self {
            Tab::General => None,
            Tab::Freecam => Some(freecam_active),
            Tab::AutoFish => Some(cfg.autofish.enabled),
            Tab::XRay => Some(cfg.xray.enabled),
            Tab::Bridging => Some(cfg.bridging_enabled),
            Tab::Gamma => Some(cfg.gamma.enabled),
            Tab::NoFog => Some(cfg.nofog.enabled),
            Tab::Esp => Some(cfg.esp.enabled),
            Tab::Elytra => Some(cfg.elytra.enabled),
            Tab::BoatFly => Some(cfg.boatfly.enabled),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlId {
    // General
    ChatFeedback,
    // Freecam
    FreecamActive,
    FreecamNoclip,
    FreecamSpeed,
    // AutoFish
    AutoFishEnabled,
    AutoFishRecast,
    AutoFishDetectMotion,
    AutoFishProtectRod,
    AutoFishReelDelay,
    AutoFishRecastDelay,
    AutoFishMinDurability,
    // X-Ray (no gamma/fullbright!)
    XRayEnabled,
    XRayValuableOres,
    XRayCommonOres,
    XRaySpawners,
    XRayContainers,
    XRayPortals,
    XRayFluids,
    XRayRedstone,
    XRayStructures,
    // Bridging
    BridgingEnabled,
    // Gamma
    GammaEnabled,
    GammaFullbright,
    GammaLevel,
    // NoFog
    NoFogEnabled,
    NoFogAtmospheric,
    NoFogWater,
    NoFogLava,
    NoFogPowderSnow,
    // Player ESP
    EspEnabled,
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
    // Elytra Dungeon Finder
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
    // Boat Fly
    BoatFlyEnabled,
    BoatFlyHSpeed,
    BoatFlyVSpeed,
    BoatFlyHover,
    BoatFlyGlide,
    BoatFlyLockYaw,
    BoatFlyAntiKick,
    BoatFlyCancelFall,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DragTarget {
    Slider(ControlId),
    ColorChannel(ControlId, u8), // 0 = R, 1 = G, 2 = B
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum RowKind {
    Toggle {
        id: ControlId,
        label: &'static str,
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
    Info {
        label: &'static str,
        value: &'static str,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SliderFormat {
    Multiplier,
    Ticks,
    Durability,
    Blocks,
    LineWidth,
    Percent,
    Speed,
}

impl SliderFormat {
    fn format(self, value: f64) -> String {
        match self {
            SliderFormat::Multiplier => format!("{value:.2}x"),
            SliderFormat::Ticks => format!("{} ticks", value.round() as i32),
            SliderFormat::Durability => format!("{} left", value.round() as i32),
            SliderFormat::Blocks => format!("{} blk", value.round() as i32),
            SliderFormat::LineWidth => format!("{value:.1} px"),
            SliderFormat::Percent => format!("{}%", (value * 100.0).round() as i32),
            SliderFormat::Speed => format!("{value:.2} b/t"),
        }
    }
}

impl RowKind {
    fn height(self) -> f32 {
        match self {
            RowKind::Toggle { .. } => TOGGLE_ROW_H,
            RowKind::Slider { .. } => SLIDER_ROW_H,
            RowKind::Color { .. } => COLOR_ROW_H,
            RowKind::Action { .. } => ACTION_ROW_H,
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
    pub consumed: bool,
}

#[derive(Clone, Debug)]
pub struct PanelState {
    pub tab: Tab,
    pub scroll: f32,
    pub last_screen_size: [f32; 2],
    drag: Option<DragTarget>,
    status_text: Option<&'static str>,
    status_ticks: u16,
}

impl Default for PanelState {
    fn default() -> Self {
        Self {
            tab: Tab::Gamma,
            scroll: 0.0,
            last_screen_size: [640.0, 360.0],
            drag: None,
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
        let pw = (sw - 36.0).clamp(300.0, 524.0);
        let ph = (sh - 32.0).clamp(220.0, 352.0);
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

    fn tab_rect(&self, index: usize) -> [f32; 4] {
        let x = self.sidebar[0] + 6.0;
        let y = self.sidebar[1] + 6.0 + index as f32 * (TAB_H + TAB_GAP);
        [x, y, self.sidebar[2] - 12.0, TAB_H]
    }
}

impl PanelState {
    pub fn on_open(&mut self) {
        self.drag = None;
    }

    pub fn on_close(&mut self) {
        self.drag = None;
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
        freecam_active: bool,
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

        canvas.text("HORIZON SUITE", [p[0] + 10.0, p[1] + 10.0], TEXT_PRIMARY, true);
        let title_w = canvas.text_width("HORIZON SUITE");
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

        // Sidebar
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
        for (idx, &tab) in Tab::ALL.iter().enumerate() {
            let tr = rects.tab_rect(idx);
            let selected = tab == self.tab;
            let hovered = hit(mouse, tr);
            if selected {
                canvas.fill(tr, ACCENT_SOFT);
                canvas.fill([tr[0], tr[1], 2.5, tr[3]], ACCENT);
            } else if hovered {
                canvas.fill(tr, TAB_HOVER);
            }

            let label_x = tr[0] + 8.0;
            let label_y = tr[1] + ((tr[3] - 8.0) * 0.5).floor();
            canvas.text(
                tab.label(),
                [label_x, label_y],
                if selected { TEXT_PRIMARY } else { TEXT_MUTED },
                selected,
            );

            // Status dot + hotkey pill on right side of sidebar tab
            let mut right_x = tr[0] + tr[2] - 6.0;
            if let Some(is_on) = tab.enabled_indicator(cfg, freecam_active) {
                let dot_size = 5.0;
                right_x -= dot_size;
                canvas.fill(
                    [right_x, tr[1] + ((tr[3] - dot_size) * 0.5).floor(), dot_size, dot_size],
                    if is_on { STATUS_ON } else { STATUS_OFF },
                );
                right_x -= 4.0;
            }
            if let Some(hk) = tab.hotkey() {
                let hk_w = canvas.text_width(hk);
                right_x -= hk_w;
                canvas.text(hk, [right_x, label_y], TEXT_DIM, false);
            }
        }

        // Content header (tab title + subtitle)
        let cx = rects.content[0] + CONTENT_PAD;
        let cy = rects.content[1] + 8.0;
        let cw = (rects.content[2] - CONTENT_PAD * 2.0 - 6.0).max(80.0);
        canvas.text(self.tab.label(), [cx, cy], TEXT_PRIMARY, true);
        canvas.text(self.tab.subtitle(), [cx, cy + 12.0], TEXT_DIM, false);
        canvas.fill([cx, cy + 24.0, cw, 1.0], DIVIDER);

        // Scrollable rows viewport
        let view_y = cy + 29.0;
        let view_h = (rects.content[1] + rects.content[3] - view_y - 6.0).max(20.0);
        let rows = build_rows(self.tab, cfg, freecam_active);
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
                draw_row(canvas, rr, *row, mouse, hovered);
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

        // Footer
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
        let hint = "Right Shift / ESC to close";
        let hint_w = canvas.text_width(hint);
        canvas.text(hint, [f[0] + f[2] - hint_w - 10.0, fy], TEXT_DIM, false);
    }

    pub fn mouse_pressed(
        &mut self,
        mouse: [f32; 2],
        button: i32,
        cfg: &mut SuiteConfig,
        freecam_active: bool,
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
            action.close_panel = true;
            return action;
        }
        if hit(mouse, rects.btn_save) {
            action.save_now = true;
            self.set_status("Saved!");
            return action;
        }
        if hit(mouse, rects.btn_reload) {
            action.reload_now = true;
            self.set_status("Reloaded!");
            return action;
        }
        if hit(mouse, rects.btn_reset) {
            action.reset_defaults = true;
            self.set_status("Reset to defaults");
            return action;
        }

        // Sidebar tabs
        for (idx, &tab) in Tab::ALL.iter().enumerate() {
            if hit(mouse, rects.tab_rect(idx)) {
                if self.tab != tab {
                    self.tab = tab;
                    self.scroll = 0.0;
                    self.drag = None;
                }
                return action;
            }
        }

        // Content rows
        let cx = rects.content[0] + CONTENT_PAD;
        let cy = rects.content[1] + 8.0;
        let cw = (rects.content[2] - CONTENT_PAD * 2.0 - 6.0).max(80.0);
        let view_y = cy + 29.0;
        let view_h = (rects.content[1] + rects.content[3] - view_y - 6.0).max(20.0);
        let viewport = [rects.content[0], view_y, rects.content[2], view_h];
        if !hit(mouse, viewport) {
            return action;
        }

        let rows = build_rows(self.tab, cfg, freecam_active);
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
        freecam_active: bool,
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

        let rows = build_rows(self.tab, cfg, freecam_active);
        let mut row_y = view_y - self.scroll;
        for row in rows {
            let rh = row.height();
            let rr = [cx, row_y, cw, rh];
            match (drag, row) {
                (DragTarget::Slider(target), RowKind::Slider { id, .. }) if target == id => {
                    let track = slider_track_rect(rr);
                    if apply_slider_at_x(cfg, id, mouse[0], track) {
                        action.config_changed = true;
                    }
                    return action;
                }
                (DragTarget::ColorChannel(target, ch), RowKind::Color { id, .. })
                    if target == id =>
                {
                    let bar = color_channel_rect(rr, ch);
                    if apply_color_channel_at_x(cfg, id, ch, mouse[0], bar) {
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
        scroll_y: f64,
        cfg: &SuiteConfig,
        freecam_active: bool,
    ) -> PanelAction {
        let rects = PanelRects::compute(self.last_screen_size);
        let view_y = rects.content[1] + 8.0 + 29.0;
        let view_h = (rects.content[1] + rects.content[3] - view_y - 6.0).max(20.0);
        let total_h = rows_total_height(&build_rows(self.tab, cfg, freecam_active));
        let max_scroll = (total_h - view_h).max(0.0);
        self.scroll = (self.scroll - (scroll_y as f32) * 18.0).clamp(0.0, max_scroll);
        PanelAction {
            consumed: true,
            ..PanelAction::default()
        }
    }
}

fn build_rows(tab: Tab, cfg: &SuiteConfig, freecam_active: bool) -> Vec<RowKind> {
    match tab {
        Tab::General => vec![
            RowKind::Toggle {
                id: ControlId::ChatFeedback,
                label: "Chat Toggle Messages",
                value: cfg.chat_feedback,
            },
            RowKind::Info {
                label: "Config Panel Key",
                value: "Right Shift",
            },
            RowKind::Info {
                label: "Config File",
                value: "config/horizon_suite.toml",
            },
            RowKind::Info {
                label: "Module Hotkeys",
                value: "U / K / X / B / G / N / J / Y / V",
            },
        ],
        Tab::Freecam => vec![
            RowKind::Toggle {
                id: ControlId::FreecamActive,
                label: "Freecam Active [U]",
                value: freecam_active,
            },
            RowKind::Toggle {
                id: ControlId::FreecamNoclip,
                label: "Noclip (Fly Through Blocks)",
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
                label: "Enable AutoFish [K]",
                value: cfg.autofish.enabled,
            },
            RowKind::Toggle {
                id: ControlId::AutoFishRecast,
                label: "Auto-Recast After Catch",
                value: cfg.autofish.recast,
            },
            RowKind::Toggle {
                id: ControlId::AutoFishDetectMotion,
                label: "Bobber Motion Fallback",
                value: cfg.autofish.detect_motion,
            },
            RowKind::Toggle {
                id: ControlId::AutoFishProtectRod,
                label: "Protect Low-Durability Rod",
                value: cfg.autofish.protect_rod,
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
        Tab::XRay => vec![
            RowKind::Toggle {
                id: ControlId::XRayEnabled,
                label: "Enable X-Ray [X]",
                value: cfg.xray.enabled,
            },
            RowKind::Toggle {
                id: ControlId::XRayValuableOres,
                label: "Valuable Ores (Diamond/Gold/Debris)",
                value: cfg.xray.show_valuable_ores,
            },
            RowKind::Toggle {
                id: ControlId::XRayCommonOres,
                label: "Common Ores (Iron/Coal/Copper)",
                value: cfg.xray.show_common_ores,
            },
            RowKind::Toggle {
                id: ControlId::XRaySpawners,
                label: "Spawners & Special Blocks",
                value: cfg.xray.show_spawners,
            },
            RowKind::Toggle {
                id: ControlId::XRayContainers,
                label: "Containers & Loot",
                value: cfg.xray.show_containers,
            },
            RowKind::Toggle {
                id: ControlId::XRayPortals,
                label: "Portals & Rare Utility",
                value: cfg.xray.show_portals,
            },
            RowKind::Toggle {
                id: ControlId::XRayFluids,
                label: "Fluids (Water / Lava)",
                value: cfg.xray.show_fluids,
            },
            RowKind::Toggle {
                id: ControlId::XRayRedstone,
                label: "Redstone & Rails",
                value: cfg.xray.show_redstone,
            },
            RowKind::Toggle {
                id: ControlId::XRayStructures,
                label: "Structure Hints",
                value: cfg.xray.show_structures,
            },
        ],
        Tab::Bridging => vec![
            RowKind::Toggle {
                id: ControlId::BridgingEnabled,
                label: "Enable Bridging Assist [B]",
                value: cfg.bridging_enabled,
            },
            RowKind::Info {
                label: "Mode",
                value: "Client-side (SP + MP)",
            },
        ],
        Tab::Gamma => vec![
            RowKind::Toggle {
                id: ControlId::GammaEnabled,
                label: "Enable Gamma [G]",
                value: cfg.gamma.enabled,
            },
            RowKind::Toggle {
                id: ControlId::GammaFullbright,
                label: "Pure Fullbright Lightmap",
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
                label: "Enable NoFog [N]",
                value: cfg.nofog.enabled,
            },
            RowKind::Toggle {
                id: ControlId::NoFogAtmospheric,
                label: "Clear Atmospheric / Distance Fog",
                value: cfg.nofog.atmospheric,
            },
            RowKind::Toggle {
                id: ControlId::NoFogWater,
                label: "Clear Underwater Fog",
                value: cfg.nofog.water,
            },
            RowKind::Toggle {
                id: ControlId::NoFogLava,
                label: "Clear Lava Fog",
                value: cfg.nofog.lava,
            },
            RowKind::Toggle {
                id: ControlId::NoFogPowderSnow,
                label: "Clear Powder Snow Fog",
                value: cfg.nofog.powder_snow,
            },
        ],
        Tab::Esp => vec![
            RowKind::Toggle {
                id: ControlId::EspEnabled,
                label: "Enable Player ESP [J]",
                value: cfg.esp.enabled,
            },
            RowKind::Toggle {
                id: ControlId::EspBox,
                label: "3D Bounding Boxes",
                value: cfg.esp.show_box,
            },
            RowKind::Toggle {
                id: ControlId::EspFill,
                label: "Translucent Box Fill",
                value: cfg.esp.show_fill,
            },
            RowKind::Toggle {
                id: ControlId::EspTracers,
                label: "Crosshair Tracers",
                value: cfg.esp.show_tracers,
            },
            RowKind::Toggle {
                id: ControlId::EspThroughWalls,
                label: "Render Through Walls",
                value: cfg.esp.through_walls,
            },
            RowKind::Toggle {
                id: ControlId::EspNameTags,
                label: "Force Player Name Tags",
                value: cfg.esp.force_nametags,
            },
            RowKind::Toggle {
                id: ControlId::EspShowSelf,
                label: "Show Self (F5 / Freecam)",
                value: cfg.esp.show_self,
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
        Tab::Elytra => vec![
            RowKind::Toggle {
                id: ControlId::ElytraEnabled,
                label: "Enable Elytra Finder [Y]",
                value: cfg.elytra.enabled,
            },
            RowKind::Toggle {
                id: ControlId::ElytraEndOnly,
                label: "Only Active in The End",
                value: cfg.elytra.end_only,
            },
            RowKind::Toggle {
                id: ControlId::ElytraShowElytra,
                label: "Detect Elytra Item Frames",
                value: cfg.elytra.show_elytra,
            },
            RowKind::Toggle {
                id: ControlId::ElytraShowShips,
                label: "Detect End Ships (Dragon Head)",
                value: cfg.elytra.show_ships,
            },
            RowKind::Toggle {
                id: ControlId::ElytraShowCities,
                label: "Detect End Cities (Purpur)",
                value: cfg.elytra.show_cities,
            },
            RowKind::Toggle {
                id: ControlId::ElytraShowPredicted,
                label: "Seed Predictor (Unloaded Cities)",
                value: cfg.elytra.show_predicted,
            },
            RowKind::Toggle {
                id: ControlId::ElytraBox,
                label: "3D Highlight Boxes",
                value: cfg.elytra.show_box,
            },
            RowKind::Toggle {
                id: ControlId::ElytraBeacon,
                label: "Sky Beacon Beams",
                value: cfg.elytra.show_beacon,
            },
            RowKind::Toggle {
                id: ControlId::ElytraTracers,
                label: "3D Crosshair Tracers",
                value: cfg.elytra.show_tracers,
            },
            RowKind::Toggle {
                id: ControlId::ElytraHud,
                label: "On-Screen HUD Radar",
                value: cfg.elytra.show_hud,
            },
            RowKind::Toggle {
                id: ControlId::ElytraChatAlerts,
                label: "Chat Discovery Alerts",
                value: cfg.elytra.chat_alerts,
            },
            RowKind::Toggle {
                id: ControlId::ElytraThroughWalls,
                label: "Render Through Walls",
                value: cfg.elytra.through_walls,
            },
            RowKind::Slider {
                id: ControlId::ElytraRange,
                label: "3D Render Range",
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
                label: "MP Seed Override",
                value: if cfg.elytra.custom_seed.is_some() {
                    "Custom (in toml)"
                } else {
                    "Auto in SP / Live in MP"
                },
            },
        ],
        Tab::BoatFly => vec![
            RowKind::Toggle {
                id: ControlId::BoatFlyEnabled,
                label: "Enable Boat Fly [V]",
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
                label: "Hover (Zero Gravity)",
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
                label: "Lock Yaw to Camera (WASD Strafe)",
                value: cfg.boatfly.lock_yaw,
            },
            RowKind::Toggle {
                id: ControlId::BoatFlyAntiKick,
                label: "Anti-Kick (MP Vehicle Fly)",
                value: cfg.boatfly.anti_kick,
            },
            RowKind::Toggle {
                id: ControlId::BoatFlyCancelFall,
                label: "No Fall Damage on Landing",
                value: cfg.boatfly.cancel_fall,
            },
            RowKind::Info {
                label: "Controls",
                value: "WASD Move | Space Up | Ctrl Down",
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
    row: RowKind,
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
            canvas.fill([px, py, pill_w, pill_h], if value { STATUS_ON } else { TRACK_BG });
            let knob_x = if value { px + pill_w - 10.0 } else { px + 2.0 };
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
            let formatted = format.format(value);
            let fw = canvas.text_width(&formatted);
            canvas.text(
                &formatted,
                [rect[0] + rect[2] - fw - 8.0, rect[1] + 5.0],
                ACCENT,
                false,
            );

            let track = slider_track_rect(rect);
            let ratio = ((value - min) / (max - min).max(1e-6)).clamp(0.0, 1.0) as f32;
            canvas.fill(track, TRACK_BG);
            let fill_w = (track[2] * ratio).max(0.0);
            if fill_w > 0.5 {
                canvas.fill([track[0], track[1], fill_w, track[3]], ACCENT);
            }
            let knob_x = (track[0] + fill_w - 3.0).clamp(track[0], track[0] + track[2] - 6.0);
            canvas.fill([knob_x, track[1] - 2.0, 6.0, track[3] + 4.0], TEXT_PRIMARY);
        }
        RowKind::Color { label, rgb, .. } => {
            let rgb = rgb & 0x00FF_FFFF;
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
        RowKind::Info { label, value } => {
            let ty = rect[1] + ((rect[3] - 8.0) * 0.5).floor();
            canvas.text(label, [rect[0] + 8.0, ty], TEXT_MUTED, false);
            let vw = canvas.text_width(value);
            canvas.text(value, [rect[0] + rect[2] - vw - 8.0, ty], ACCENT, false);
        }
    }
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
        ControlId::EspBox => cfg.esp.show_box = !cfg.esp.show_box,
        ControlId::EspFill => cfg.esp.show_fill = !cfg.esp.show_fill,
        ControlId::EspTracers => cfg.esp.show_tracers = !cfg.esp.show_tracers,
        ControlId::EspThroughWalls => cfg.esp.through_walls = !cfg.esp.through_walls,
        ControlId::EspNameTags => cfg.esp.force_nametags = !cfg.esp.force_nametags,
        ControlId::EspShowSelf => cfg.esp.show_self = !cfg.esp.show_self,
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
        ControlId::BoatFlyEnabled => cfg.boatfly.enabled = !cfg.boatfly.enabled,
        ControlId::BoatFlyHover => cfg.boatfly.hover = !cfg.boatfly.hover,
        ControlId::BoatFlyLockYaw => cfg.boatfly.lock_yaw = !cfg.boatfly.lock_yaw,
        ControlId::BoatFlyAntiKick => cfg.boatfly.anti_kick = !cfg.boatfly.anti_kick,
        ControlId::BoatFlyCancelFall => cfg.boatfly.cancel_fall = !cfg.boatfly.cancel_fall,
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
        ControlId::ElytraColor => cfg.elytra.elytra_color,
        ControlId::ElytraShipColor => cfg.elytra.ship_color,
        ControlId::ElytraCityColor => cfg.elytra.city_color,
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

    #[test]
    fn renders_all_tabs_with_balanced_clips_and_no_gamma_in_xray() {
        let cfg = SuiteConfig::default();
        let mut panel = PanelState::default();
        for &tab in &Tab::ALL {
            panel.tab = tab;
            let mut canvas = MockCanvas::new(640.0, 360.0);
            panel.render(&mut canvas, [0.0, 0.0], &cfg, false);
            assert_eq!(canvas.clips, 0, "push_clip / pop_clip must stay balanced");
            assert!(canvas.fills > 10);
            if tab == Tab::XRay {
                for row in build_rows(Tab::XRay, &cfg, false) {
                    if let RowKind::Toggle { label, .. } | RowKind::Slider { label, .. } = row {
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
    fn clicking_tabs_toggles_sliders_and_outside_backdrop_works() {
        let mut cfg = SuiteConfig::default();
        let mut panel = PanelState::default();
        panel.last_screen_size = [640.0, 360.0];
        let rects = PanelRects::compute(panel.last_screen_size);

        // Click Gamma tab toggle (first row in default Gamma tab)
        let cx = rects.content[0] + CONTENT_PAD + 20.0;
        let view_y = rects.content[1] + 8.0 + 29.0;
        let act = panel.mouse_pressed([cx, view_y + 10.0], 0, &mut cfg, false);
        assert!(act.config_changed);
        assert!(cfg.gamma.enabled);

        // Drag Gamma brightness slider (row 3: toggle + toggle + slider)
        let slider_y = view_y + TOGGLE_ROW_H + ROW_GAP + TOGGLE_ROW_H + ROW_GAP + 22.0;
        let act = panel.mouse_pressed(
            [rects.content[0] + CONTENT_PAD + 10.0, slider_y],
            0,
            &mut cfg,
            false,
        );
        assert!(act.config_changed);
        assert_eq!(cfg.gamma.level, 1.0);
        let act = panel.mouse_dragged(
            [rects.content[0] + rects.content[2] - 10.0, slider_y],
            &mut cfg,
            false,
        );
        assert!(act.config_changed);
        assert_eq!(cfg.gamma.level, 15.0);
        panel.mouse_released();

        // Switch to Elytra Finder tab via sidebar click (index 8)
        let elytra_tab = rects.tab_rect(8);
        panel.mouse_pressed(
            [elytra_tab[0] + 10.0, elytra_tab[1] + 10.0],
            0,
            &mut cfg,
            false,
        );
        assert_eq!(panel.tab, Tab::Elytra);

        // Toggle Elytra Finder on
        let act = panel.mouse_pressed([cx, view_y + 10.0], 0, &mut cfg, false);
        assert!(act.config_changed);
        assert!(cfg.elytra.enabled);

        // Switch to Boat Fly tab via sidebar click (index 9)
        let boat_tab = rects.tab_rect(9);
        panel.mouse_pressed(
            [boat_tab[0] + 10.0, boat_tab[1] + 10.0],
            0,
            &mut cfg,
            false,
        );
        assert_eq!(panel.tab, Tab::BoatFly);

        // Toggle Boat Fly on
        let act = panel.mouse_pressed([cx, view_y + 10.0], 0, &mut cfg, false);
        assert!(act.config_changed);
        assert!(cfg.boatfly.enabled);

        // Clicking outside closes the panel
        let act = panel.mouse_pressed([2.0, 2.0], 0, &mut cfg, false);
        assert!(act.close_panel);
    }
}
