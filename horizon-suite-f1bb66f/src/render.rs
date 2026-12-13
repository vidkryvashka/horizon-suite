//! Pure logic for configurable render features: Gamma (fullbright), NoFog, and 3D Player ESP.

pub const GAMMA_MIN: f64 = 1.0;
pub const GAMMA_MAX: f64 = 15.0;
pub const GAMMA_STEP: f64 = 0.5;
pub const GAMMA_DEFAULT_LEVEL: f64 = 15.0;
const GAMMA_VANILLA_DEFAULT: f32 = 0.5;
const GAMMA_VANILLA_MAX: f32 = 1.0;

pub const NOFOG_START: f32 = 1_000_000.0;
pub const NOFOG_END: f32 = 2_000_000.0;

pub const ESP_MIN_RANGE: f64 = 16.0;
pub const ESP_MAX_RANGE: f64 = 256.0;
pub const ESP_RANGE_STEP: f64 = 8.0;
pub const ESP_DEFAULT_RANGE: f64 = 128.0;

pub const ESP_MIN_LINE_WIDTH: f64 = 1.0;
pub const ESP_MAX_LINE_WIDTH: f64 = 6.0;
pub const ESP_LINE_WIDTH_STEP: f64 = 0.5;
pub const ESP_DEFAULT_LINE_WIDTH: f64 = 2.0;

pub const ESP_MIN_FILL_ALPHA: f64 = 0.0;
pub const ESP_MAX_FILL_ALPHA: f64 = 1.0;
pub const ESP_FILL_ALPHA_STEP: f64 = 0.05;
pub const ESP_DEFAULT_FILL_ALPHA: f64 = 0.20;

/// 24-bit RGB defaults (no alpha bits).
pub const ESP_DEFAULT_COLOR: u32 = 0x00FF_5555;
pub const ESP_DEFAULT_SNEAK_COLOR: u32 = 0x00FF_AA00;

const TRACER_FORWARD_OFFSET: f64 = 0.5;
const PLAYER_HALF_WIDTH: f64 = 0.3;
const PLAYER_HEIGHT: f64 = 1.8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GammaSettings {
    pub enabled: bool,
    /// When enabled, forces `renderer.fullbright = true` so the 16x16 lightmap is pure 255
    /// everywhere (including 0-light caves and multiplayer servers where Horizon normally holds
    /// fullbright off). When disabled, applies custom `renderer.gamma = level` instead.
    pub fullbright: bool,
    pub level: f32,
}

impl Default for GammaSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            fullbright: true,
            level: GAMMA_DEFAULT_LEVEL as f32,
        }
    }
}

impl GammaSettings {
    pub fn clamp_level(value: f64) -> f32 {
        if value.is_finite() {
            value.clamp(GAMMA_MIN, GAMMA_MAX) as f32
        } else {
            GAMMA_DEFAULT_LEVEL as f32
        }
    }
}

/// Desired renderer lighting state for the current frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GammaTarget {
    pub level: f32,
    pub fullbright: bool,
}

/// Renderer writes computed by [`GammaController::next_command`] each tick right after
/// `Game::hold_fullbright()`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct GammaCommand {
    /// New `renderer.gamma` value to write, if changed.
    pub gamma: Option<f32>,
    /// When `true`, forces `renderer.fullbright = true` (overriding `hold_fullbright()` on both
    /// singleplayer and multiplayer servers). When `false`, `hold_fullbright()` already set the
    /// normal value for this frame.
    pub force_fullbright: bool,
}

/// Coordinates render-only gamma & fullbright boosting without ever touching `settings.gamma`,
/// so `options.txt` retains the player's own brightness slider.
#[derive(Default, Debug)]
pub struct GammaController {
    boost_applied: bool,
}

impl GammaController {
    pub fn next_command(
        &mut self,
        target: Option<GammaTarget>,
        settings_gamma: f32,
        renderer_gamma: Option<f32>,
    ) -> GammaCommand {
        if let Some(target) = target {
            let clamped = GammaSettings::clamp_level(f64::from(target.level));
            self.boost_applied = true;
            let gamma = (renderer_gamma != Some(clamped)).then_some(clamped);
            let force_fullbright = target.fullbright || clamped >= GAMMA_MAX as f32;
            return GammaCommand {
                gamma,
                force_fullbright,
            };
        }
        if self.boost_applied {
            self.boost_applied = false;
            let restored = normal_gamma(settings_gamma);
            let gamma = (renderer_gamma != Some(restored)).then_some(restored);
            return GammaCommand {
                gamma,
                force_fullbright: false,
            };
        }
        GammaCommand::default()
    }
}

/// Resolves the active gamma boost target from standalone Gamma settings only (independent of X-Ray).
pub fn desired_gamma(in_world: bool, gamma: GammaSettings) -> Option<GammaTarget> {
    if !in_world || !gamma.enabled {
        return None;
    }
    Some(GammaTarget {
        level: GammaSettings::clamp_level(f64::from(gamma.level)),
        fullbright: gamma.fullbright,
    })
}

fn normal_gamma(settings_gamma: f32) -> f32 {
    if settings_gamma.is_finite() && (0.0..=GAMMA_VANILLA_MAX).contains(&settings_gamma) {
        settings_gamma
    } else {
        GAMMA_VANILLA_DEFAULT
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FogKind {
    Atmospheric,
    Water,
    Lava,
    PowderSnow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoFogSettings {
    pub enabled: bool,
    pub atmospheric: bool,
    pub water: bool,
    pub lava: bool,
    pub powder_snow: bool,
}

impl Default for NoFogSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            atmospheric: true,
            water: true,
            lava: true,
            powder_snow: true,
        }
    }
}

impl NoFogSettings {
    pub fn clears(self, kind: FogKind) -> bool {
        if !self.enabled {
            return false;
        }
        match kind {
            FogKind::Atmospheric => self.atmospheric,
            FogKind::Water => self.water,
            FogKind::Lava => self.lava,
            FogKind::PowderSnow => self.powder_snow,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EspSettings {
    pub enabled: bool,
    /// Native glowing silhouette outlines around players (visible through walls via `entity_outline`).
    pub show_outline: bool,
    pub show_box: bool,
    pub show_fill: bool,
    pub show_tracers: bool,
    pub through_walls: bool,
    pub force_nametags: bool,
    pub show_self: bool,
    pub range: f64,
    pub line_width: f32,
    pub fill_alpha: f32,
    pub color: u32,
    pub sneak_color: u32,
}

impl Default for EspSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            show_outline: true,
            show_box: false,
            show_fill: false,
            show_tracers: false,
            through_walls: true,
            force_nametags: true,
            show_self: true,
            range: ESP_DEFAULT_RANGE,
            line_width: ESP_DEFAULT_LINE_WIDTH as f32,
            fill_alpha: ESP_DEFAULT_FILL_ALPHA as f32,
            color: ESP_DEFAULT_COLOR,
            sneak_color: ESP_DEFAULT_SNEAK_COLOR,
        }
    }
}

impl EspSettings {
    pub fn clamp_range(value: f64) -> f64 {
        if value.is_finite() {
            value.clamp(ESP_MIN_RANGE, ESP_MAX_RANGE)
        } else {
            ESP_DEFAULT_RANGE
        }
    }

    pub fn clamp_line_width(value: f64) -> f32 {
        if value.is_finite() {
            value.clamp(ESP_MIN_LINE_WIDTH, ESP_MAX_LINE_WIDTH) as f32
        } else {
            ESP_DEFAULT_LINE_WIDTH as f32
        }
    }

    pub fn clamp_fill_alpha(value: f64) -> f32 {
        if value.is_finite() {
            value.clamp(ESP_MIN_FILL_ALPHA, ESP_MAX_FILL_ALPHA) as f32
        } else {
            ESP_DEFAULT_FILL_ALPHA as f32
        }
    }

    pub fn rgb_for_player(self, sneaking: bool) -> u32 {
        if sneaking {
            self.sneak_color & 0x00FF_FFFF
        } else {
            self.color & 0x00FF_FFFF
        }
    }
}

/// Packs a 24-bit `0x00RRGGBB` color with an opacity in `0.0..=1.0` into `0xAARRGGBB`.
pub fn pack_argb(rgb: u32, alpha: f32) -> u32 {
    let a = if alpha.is_finite() {
        (alpha.clamp(0.0, 1.0) * 255.0).round() as u32
    } else {
        255
    };
    (a << 24) | (rgb & 0x00FF_FFFF)
}

/// Fallback player AABB around feet position when `EntityRef::bounding_box` is unavailable.
pub fn fallback_player_box(feet: [f64; 3]) -> [[f64; 3]; 2] {
    [
        [feet[0] - PLAYER_HALF_WIDTH, feet[1], feet[2] - PLAYER_HALF_WIDTH],
        [
            feet[0] + PLAYER_HALF_WIDTH,
            feet[1] + PLAYER_HEIGHT,
            feet[2] + PLAYER_HALF_WIDTH,
        ],
    ]
}

/// Center point of an AABB `[min, max]`.
pub fn box_center(min: [f64; 3], max: [f64; 3]) -> [f64; 3] {
    [
        (min[0] + max[0]) * 0.5,
        (min[1] + max[1]) * 0.5,
        (min[2] + max[2]) * 0.5,
    ]
}

/// Whether `point` is within `range` blocks of `origin`.
pub fn within_range(origin: [f64; 3], point: [f64; 3], range: f64) -> bool {
    let dx = point[0] - origin[0];
    let dy = point[1] - origin[1];
    let dz = point[2] - origin[2];
    dx * dx + dy * dy + dz * dz <= range * range
}

/// Computes a tracer start point slightly ahead of the camera along the look ray
/// so lines stay cleanly in front of the near clip plane and converge at the crosshair.
pub fn tracer_origin(camera_pos: [f64; 3], yaw: f32, pitch: f32) -> [f64; 3] {
    let yaw_rad = f64::from(yaw).to_radians();
    let pitch_rad = f64::from(pitch).to_radians();
    let look = [
        -yaw_rad.sin() * pitch_rad.cos(),
        -pitch_rad.sin(),
        yaw_rad.cos() * pitch_rad.cos(),
    ];
    [
        camera_pos[0] + look[0] * TRACER_FORWARD_OFFSET,
        camera_pos[1] + look[1] * TRACER_FORWARD_OFFSET,
        camera_pos[2] + look[2] * TRACER_FORWARD_OFFSET,
    ]
}

/// The 12 wireframe edges of an axis-aligned bounding box `[min, max]`.
pub fn box_edges(min: [f64; 3], max: [f64; 3]) -> [([f64; 3], [f64; 3]); 12] {
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    let p000 = [x0, y0, z0];
    let p100 = [x1, y0, z0];
    let p101 = [x1, y0, z1];
    let p001 = [x0, y0, z1];
    let p010 = [x0, y1, z0];
    let p110 = [x1, y1, z0];
    let p111 = [x1, y1, z1];
    let p011 = [x0, y1, z1];
    [
        // Bottom face
        (p000, p100),
        (p100, p101),
        (p101, p001),
        (p001, p000),
        // Top face
        (p010, p110),
        (p110, p111),
        (p111, p011),
        (p011, p010),
        // Vertical pillars
        (p000, p010),
        (p100, p110),
        (p101, p111),
        (p001, p011),
    ]
}

/// The 6 faces of an axis-aligned bounding box `[min, max]` as quads
/// (top-left, bottom-left, bottom-right, top-right winding).
pub fn box_faces(min: [f64; 3], max: [f64; 3]) -> [[[f64; 3]; 4]; 6] {
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    let p000 = [x0, y0, z0];
    let p100 = [x1, y0, z0];
    let p101 = [x1, y0, z1];
    let p001 = [x0, y0, z1];
    let p010 = [x0, y1, z0];
    let p110 = [x1, y1, z0];
    let p111 = [x1, y1, z1];
    let p011 = [x0, y1, z1];
    [
        // North (-Z)
        [p110, p100, p000, p010],
        // South (+Z)
        [p011, p001, p101, p111],
        // West (-X)
        [p010, p000, p001, p011],
        // East (+X)
        [p111, p101, p100, p110],
        // Top (+Y)
        [p010, p011, p111, p110],
        // Bottom (-Y)
        [p001, p000, p100, p101],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamma_controller_applies_fullbright_and_custom_gamma_and_restores_cleanly() {
        let mut ctrl = GammaController::default();

        // Off when not in world or disabled.
        assert_eq!(
            desired_gamma(
                false,
                GammaSettings {
                    enabled: true,
                    fullbright: true,
                    level: 8.0,
                }
            ),
            None
        );
        assert_eq!(ctrl.next_command(None, 0.7, Some(0.7)), GammaCommand::default());

        // Custom gamma level without forced fullbright.
        let target_custom = desired_gamma(
            true,
            GammaSettings {
                enabled: true,
                fullbright: false,
                level: 6.0,
            },
        );
        assert_eq!(
            ctrl.next_command(target_custom, 0.7, Some(0.7)),
            GammaCommand {
                gamma: Some(6.0),
                force_fullbright: false,
            }
        );
        assert_eq!(
            ctrl.next_command(target_custom, 0.7, Some(6.0)),
            GammaCommand {
                gamma: None,
                force_fullbright: false,
            }
        );

        // Fullbright mode forces renderer.fullbright every tick even if renderer.gamma already matches.
        let target_fb = desired_gamma(
            true,
            GammaSettings {
                enabled: true,
                fullbright: true,
                level: 15.0,
            },
        );
        assert_eq!(
            ctrl.next_command(target_fb, 0.7, Some(6.0)),
            GammaCommand {
                gamma: Some(15.0),
                force_fullbright: true,
            }
        );
        assert_eq!(
            ctrl.next_command(target_fb, 0.7, Some(15.0)),
            GammaCommand {
                gamma: None,
                force_fullbright: true,
            }
        );

        // Turning off restores vanilla 0.7 once and releases fullbright.
        assert_eq!(
            ctrl.next_command(None, 0.7, Some(15.0)),
            GammaCommand {
                gamma: Some(0.7),
                force_fullbright: false,
            }
        );
        assert_eq!(ctrl.next_command(None, 0.7, Some(0.7)), GammaCommand::default());
    }

    #[test]
    fn nofog_respects_master_and_per_type_toggles() {
        let mut s = NoFogSettings::default();
        assert!(!s.clears(FogKind::Atmospheric));
        assert!(!s.clears(FogKind::Water));

        s.enabled = true;
        assert!(s.clears(FogKind::Atmospheric));
        assert!(s.clears(FogKind::Water));
        assert!(s.clears(FogKind::Lava));
        assert!(s.clears(FogKind::PowderSnow));

        s.water = false;
        assert!(!s.clears(FogKind::Water));
        assert!(s.clears(FogKind::Lava));
        assert!(NOFOG_START.is_finite() && NOFOG_END.is_finite() && NOFOG_START < NOFOG_END);
    }

    #[test]
    fn esp_color_packing_and_clamping() {
        assert_eq!(pack_argb(0x00FF_5555, 1.0), 0xFFFF_5555);
        assert_eq!(pack_argb(0x00FF_5555, 0.0), 0x00FF_5555);
        assert_eq!(pack_argb(0xFF12_3456, 0.5), 0x8012_3456);
        assert_eq!(EspSettings::clamp_range(f64::NAN), ESP_DEFAULT_RANGE);
        assert_eq!(EspSettings::clamp_range(999.0), ESP_MAX_RANGE);
        assert_eq!(EspSettings::clamp_line_width(0.0), ESP_MIN_LINE_WIDTH as f32);
        assert_eq!(EspSettings::clamp_fill_alpha(2.0), 1.0);
    }

    #[test]
    fn esp_box_geometry_has_12_edges_and_6_faces_on_aabb_corners() {
        let min = [1.0, 64.0, -2.0];
        let max = [1.6, 65.8, -1.4];
        let edges = box_edges(min, max);
        assert_eq!(edges.len(), 12);
        for (a, b) in edges {
            let diffs = (0..3).filter(|&i| (a[i] - b[i]).abs() > 1e-9).count();
            assert_eq!(diffs, 1, "each box edge must align with exactly one axis");
        }
        let faces = box_faces(min, max);
        assert_eq!(faces.len(), 6);
        for quad in faces {
            let shared_axes = (0..3)
                .filter(|&i| quad.iter().all(|c| (c[i] - quad[0][i]).abs() < 1e-9))
                .count();
            assert_eq!(shared_axes, 1, "each box face must lie on one AABB plane");
        }
    }

    #[test]
    fn esp_tracer_origin_sits_ahead_of_camera() {
        let origin = tracer_origin([10.0, 70.0, 20.0], 0.0, 0.0);
        assert!((origin[0] - 10.0).abs() < 1e-9);
        assert!((origin[1] - 70.0).abs() < 1e-9);
        assert!((origin[2] - 20.5).abs() < 1e-9);

        assert!(within_range([0.0, 0.0, 0.0], [3.0, 4.0, 0.0], 5.0));
        assert!(!within_range([0.0, 0.0, 0.0], [3.0, 4.1, 0.0], 5.0));
    }
}
