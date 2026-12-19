//! Client-side Zoom module (default key: `C`) with smooth FOV easing,
//! mouse-wheel zoom scaling, and proportional mouse sensitivity damping.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub const ZOOM_MIN_FACTOR: f64 = 1.5;
pub const ZOOM_MAX_FACTOR: f64 = 15.0;
pub const ZOOM_DEFAULT_FACTOR: f64 = 4.0;
pub const ZOOM_FACTOR_STEP: f64 = 0.5;

const MIN_FOV_DEGREES: f32 = 2.0;
const MAX_FOV_DEGREES: f32 = 175.0;

static SENS_SCALE_BITS: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
static ZOOM_ENGAGED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoomSettings {
    /// Master enable for the Zoom hotkey (on by default so pressing `C` works immediately).
    pub enabled: bool,
    /// Base zoom divisor (e.g. `4.0` = 4x magnification -> FOV / 4).
    pub factor: f64,
    /// Smoothly interpolate FOV transitions instead of snapping instantly.
    pub smooth: bool,
    /// Allow scrolling the mouse wheel while zooming to increase/decrease zoom dynamically.
    pub scroll_zoom: bool,
    /// If true, pressing the Zoom key toggles zoom on/off; if false, hold the key to zoom.
    pub toggle_mode: bool,
    /// Scale mouse look sensitivity inversely with current zoom level for steady aiming.
    pub scale_sensitivity: bool,
}

impl Default for ZoomSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            factor: ZOOM_DEFAULT_FACTOR,
            smooth: true,
            scroll_zoom: true,
            toggle_mode: false,
            scale_sensitivity: true,
        }
    }
}

impl ZoomSettings {
    pub fn clamp_factor(v: f64) -> f64 {
        if v.is_finite() {
            v.clamp(ZOOM_MIN_FACTOR, ZOOM_MAX_FACTOR)
        } else {
            ZOOM_DEFAULT_FACTOR
        }
    }
}

#[derive(Clone, Debug)]
pub struct ZoomController {
    held: bool,
    toggled: bool,
    scroll_factor: Option<f64>,
    prev_factor: f64,
    current_factor: f64,
}

impl Default for ZoomController {
    fn default() -> Self {
        Self {
            held: false,
            toggled: false,
            scroll_factor: None,
            prev_factor: 1.0,
            current_factor: 1.0,
        }
    }
}

impl ZoomController {
    pub fn reset(&mut self) {
        self.held = false;
        self.toggled = false;
        self.scroll_factor = None;
        self.prev_factor = 1.0;
        self.current_factor = 1.0;
        sync_turn_atomics(1.0, false);
    }

    /// Handles press/release of the Zoom keybind (`C` by default).
    pub fn on_key(&mut self, pressed: bool, settings: ZoomSettings) {
        if !settings.enabled {
            self.held = false;
            self.toggled = false;
            self.scroll_factor = None;
            return;
        }
        if settings.toggle_mode {
            if pressed && !self.held {
                self.toggled = !self.toggled;
                if self.toggled {
                    self.scroll_factor = Some(ZoomSettings::clamp_factor(settings.factor));
                } else {
                    self.scroll_factor = None;
                }
            }
            self.held = pressed;
        } else {
            if pressed && !self.held {
                self.scroll_factor = Some(ZoomSettings::clamp_factor(settings.factor));
            }
            self.held = pressed;
            self.toggled = false;
            if !pressed {
                self.scroll_factor = None;
            }
        }
    }

    pub fn is_engaged(&self, settings: ZoomSettings) -> bool {
        if !settings.enabled {
            return false;
        }
        if settings.toggle_mode {
            self.toggled
        } else {
            self.held
        }
    }

    /// Adjusts the live zoom factor with mouse wheel while zoomed. Returns true if consumed.
    pub fn on_scroll(&mut self, steps: f64, settings: ZoomSettings) -> bool {
        if !settings.scroll_zoom || !self.is_engaged(settings) || steps == 0.0 {
            return false;
        }
        let base = self
            .scroll_factor
            .unwrap_or_else(|| ZoomSettings::clamp_factor(settings.factor));
        let factor = if steps > 0.0 {
            base * (1.18_f64).powf(steps.abs())
        } else {
            base / (1.18_f64).powf(steps.abs())
        };
        self.scroll_factor = Some(ZoomSettings::clamp_factor(factor));
        true
    }

    /// Advances smooth zoom interpolation once per client tick (20 Hz).
    pub fn tick(&mut self, settings: ZoomSettings, playing: bool) {
        if !playing || !settings.enabled {
            self.held = false;
            self.toggled = false;
            self.scroll_factor = None;
        }
        self.prev_factor = self.current_factor;
        let engaged = self.is_engaged(settings);
        let target = if engaged {
            self.scroll_factor
                .unwrap_or_else(|| ZoomSettings::clamp_factor(settings.factor))
        } else {
            1.0
        };
        if settings.smooth {
            // Fast, responsive easing (~4 ticks to 90%).
            let alpha = if engaged { 0.45 } else { 0.50 };
            self.current_factor += (target - self.current_factor) * alpha;
            if (self.current_factor - target).abs() < 0.01 {
                self.current_factor = target;
            }
        } else {
            self.current_factor = target;
        }
        let sens_scale = if settings.scale_sensitivity && self.current_factor > 1.02 {
            (1.0 / self.current_factor.sqrt()).clamp(0.15, 1.0) as f32
        } else {
            1.0
        };
        sync_turn_atomics(sens_scale, self.current_factor > 1.02);
    }

    /// Computes the zoomed world FOV in degrees for the current frame (`partial` in `0.0..=1.0`).
    pub fn apply_fov(&self, base_degrees: f32, partial: f32) -> f32 {
        let t = f64::from(partial.clamp(0.0, 1.0));
        let factor = self.prev_factor + (self.current_factor - self.prev_factor) * t;
        if factor <= 1.005 || !base_degrees.is_finite() {
            return base_degrees;
        }
        let zoomed = (f64::from(base_degrees) / factor) as f32;
        zoomed.clamp(MIN_FOV_DEGREES, MAX_FOV_DEGREES)
    }
}

fn sync_turn_atomics(scale: f32, active: bool) {
    SENS_SCALE_BITS.store(scale.to_bits(), Ordering::Relaxed);
    ZOOM_ENGAGED.store(active, Ordering::Relaxed);
}

/// Lock-free mouse sensitivity scale read by `src/mixins/turn.rs` during `turn_player`.
pub fn turn_sensitivity_scale() -> f32 {
    if !ZOOM_ENGAGED.load(Ordering::Relaxed) {
        return 1.0;
    }
    let s = f32::from_bits(SENS_SCALE_BITS.load(Ordering::Relaxed));
    if s.is_finite() { s.clamp(0.15, 1.0) } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hold_and_smooth_zoom_divides_fov_and_scales_sensitivity() {
        let settings = ZoomSettings {
            enabled: true,
            factor: 4.0,
            smooth: true,
            scroll_zoom: true,
            toggle_mode: false,
            scale_sensitivity: true,
        };
        let mut ctrl = ZoomController::default();
        assert_eq!(ctrl.apply_fov(80.0, 1.0), 80.0);

        ctrl.on_key(true, settings);
        assert!(ctrl.is_engaged(settings));
        for _ in 0..16 {
            ctrl.tick(settings, true);
        }
        let fov = ctrl.apply_fov(80.0, 1.0);
        assert!((fov - 20.0).abs() < 0.5, "expected ~20 deg, got {fov}");
        assert!(turn_sensitivity_scale() < 0.75);

        // Scroll in increases magnification further
        assert!(ctrl.on_scroll(2.0, settings));
        for _ in 0..16 {
            ctrl.tick(settings, true);
        }
        assert!(ctrl.apply_fov(80.0, 1.0) < 16.0);

        // Release returns to vanilla FOV
        ctrl.on_key(false, settings);
        for _ in 0..20 {
            ctrl.tick(settings, true);
        }
        assert!((ctrl.apply_fov(80.0, 1.0) - 80.0).abs() < 0.1);
        assert_eq!(turn_sensitivity_scale(), 1.0);
    }

    #[test]
    fn toggle_mode_flips_on_press_and_ignores_release() {
        let settings = ZoomSettings {
            enabled: true,
            factor: 5.0,
            smooth: false,
            scroll_zoom: true,
            toggle_mode: true,
            scale_sensitivity: false,
        };
        let mut ctrl = ZoomController::default();
        ctrl.on_key(true, settings);
        ctrl.on_key(false, settings);
        assert!(ctrl.is_engaged(settings));
        ctrl.tick(settings, true);
        assert!((ctrl.apply_fov(90.0, 1.0) - 18.0).abs() < 0.01);

        ctrl.on_key(true, settings);
        ctrl.on_key(false, settings);
        assert!(!ctrl.is_engaged(settings));
        ctrl.tick(settings, true);
        assert!((ctrl.apply_fov(90.0, 1.0) - 90.0).abs() < 0.01);
    }
}
