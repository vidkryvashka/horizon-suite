//! Configurable Auto Clicker (Interaction module — disabled in Safe Mode).
//! Supports Attack (Left Click) and Use (Right Click) with configurable Min/Max CPS
//! randomization, Hold-Only vs Always-Active modes, and 1.9+ Weapon Cooldown sync.

pub const AUTOCLICK_MIN_CPS: f64 = 1.0;
pub const AUTOCLICK_MAX_CPS: f64 = 20.0;
pub const AUTOCLICK_CPS_STEP: f64 = 0.5;
pub const AUTOCLICK_DEFAULT_MIN_CPS: f64 = 8.0;
pub const AUTOCLICK_DEFAULT_MAX_CPS: f64 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoClickerSettings {
    pub enabled: bool,
    /// Click Attack (left mouse button).
    pub left_click: bool,
    /// Click Use (right mouse button).
    pub right_click: bool,
    /// Only auto-click while the corresponding mouse button is held down.
    pub hold_only: bool,
    /// For left-click attacks, wait until the player's attack strength cooldown is charged (>= 99%).
    pub weapon_cooldown: bool,
    /// Minimum clicks per second (`1.0`–`20.0`).
    pub min_cps: f64,
    /// Maximum clicks per second (`1.0`–`20.0`).
    pub max_cps: f64,
}

impl Default for AutoClickerSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            left_click: true,
            right_click: false,
            hold_only: true,
            weapon_cooldown: true,
            min_cps: AUTOCLICK_DEFAULT_MIN_CPS,
            max_cps: AUTOCLICK_DEFAULT_MAX_CPS,
        }
    }
}

impl AutoClickerSettings {
    pub fn clamp_cps(v: f64, fallback: f64) -> f64 {
        if v.is_finite() {
            v.clamp(AUTOCLICK_MIN_CPS, AUTOCLICK_MAX_CPS)
        } else {
            fallback
        }
    }

    pub fn effective_range(self) -> (f64, f64) {
        let a = Self::clamp_cps(self.min_cps, AUTOCLICK_DEFAULT_MIN_CPS);
        let b = Self::clamp_cps(self.max_cps, AUTOCLICK_DEFAULT_MAX_CPS);
        (a.min(b), a.max(b))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClickOutput {
    pub attack_clicks: u32,
    pub use_clicks: u32,
}

#[derive(Clone, Debug)]
pub struct AutoClickerController {
    attack_accum: f64,
    use_accum: f64,
    rng_state: u64,
}

impl Default for AutoClickerController {
    fn default() -> Self {
        Self {
            attack_accum: 0.0,
            use_accum: 0.0,
            rng_state: 0x9E37_79B9_7F4A_7C15,
        }
    }
}

impl AutoClickerController {
    pub fn reset(&mut self) {
        self.attack_accum = 0.0;
        self.use_accum = 0.0;
    }

    fn next_unit(&mut self) -> f64 {
        // xorshift64* for deterministic, lightweight jitter without external crates.
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        let bits = (x.wrapping_mul(0x2545_F491_4F6C_DD1D)) >> 11;
        (bits as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    fn sample_cps(&mut self, settings: AutoClickerSettings) -> f64 {
        let (lo, hi) = settings.effective_range();
        if (hi - lo).abs() < 1e-6 {
            lo
        } else {
            lo + (hi - lo) * self.next_unit()
        }
    }

    /// Advances one client tick (20 Hz) and returns how many synthetic attack/use clicks to inject.
    pub fn step(
        &mut self,
        settings: AutoClickerSettings,
        safe_mode: bool,
        playing: bool,
        attack_down: bool,
        use_down: bool,
        attack_cooldown_scale: f32,
    ) -> ClickOutput {
        if safe_mode || !settings.enabled || !playing {
            self.reset();
            return ClickOutput::default();
        }

        let mut out = ClickOutput::default();

        // Left-click (Attack)
        let want_attack = settings.left_click && (!settings.hold_only || attack_down);
        if want_attack {
            if settings.weapon_cooldown {
                if attack_cooldown_scale >= 0.99 {
                    out.attack_clicks = 1;
                }
                self.attack_accum = 0.0;
            } else {
                let cps = self.sample_cps(settings);
                self.attack_accum += cps / 20.0;
                if self.attack_accum >= 1.0 {
                    let count = self.attack_accum.floor() as u32;
                    self.attack_accum -= f64::from(count);
                    out.attack_clicks = count.min(2);
                }
            }
        } else {
            self.attack_accum = 0.0;
        }

        // Right-click (Use)
        let want_use = settings.right_click && (!settings.hold_only || use_down);
        if want_use {
            let cps = self.sample_cps(settings);
            self.use_accum += cps / 20.0;
            if self.use_accum >= 1.0 {
                let count = self.use_accum.floor() as u32;
                self.use_accum -= f64::from(count);
                out.use_clicks = count.min(2);
            }
        } else {
            self.use_accum = 0.0;
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocked_when_safe_mode_or_disabled() {
        let mut ctrl = AutoClickerController::default();
        let cfg = AutoClickerSettings {
            enabled: true,
            left_click: true,
            right_click: true,
            hold_only: false,
            weapon_cooldown: false,
            min_cps: 20.0,
            max_cps: 20.0,
        };
        assert_eq!(
            ctrl.step(cfg, true, true, true, true, 1.0),
            ClickOutput::default()
        );
        let disabled = AutoClickerSettings {
            enabled: false,
            ..cfg
        };
        assert_eq!(
            ctrl.step(disabled, false, true, true, true, 1.0),
            ClickOutput::default()
        );
    }

    #[test]
    fn respects_cps_rate_hold_only_and_weapon_cooldown() {
        let mut ctrl = AutoClickerController::default();
        let cfg = AutoClickerSettings {
            enabled: true,
            left_click: true,
            right_click: false,
            hold_only: true,
            weapon_cooldown: false,
            min_cps: 10.0,
            max_cps: 10.0,
        };
        // Not held -> zero clicks
        assert_eq!(ctrl.step(cfg, false, true, false, false, 1.0).attack_clicks, 0);

        // Held for 20 ticks (1s) at 10 CPS -> exactly 10 clicks
        let mut total = 0u32;
        for _ in 0..20 {
            total += ctrl.step(cfg, false, true, true, false, 1.0).attack_clicks;
        }
        assert_eq!(total, 10);

        // Weapon cooldown mode only clicks when scale >= 0.99
        let cd_cfg = AutoClickerSettings {
            weapon_cooldown: true,
            ..cfg
        };
        assert_eq!(ctrl.step(cd_cfg, false, true, true, false, 0.5).attack_clicks, 0);
        assert_eq!(ctrl.step(cd_cfg, false, true, true, false, 1.0).attack_clicks, 1);
    }
}
