//! Timer — client-side game tick speed multiplier via Horizon's `Hooks::tick_target_millis`.

pub const TIMER_MIN_SPEED: f64 = 0.10;
pub const TIMER_MAX_SPEED: f64 = 5.00;
pub const TIMER_SPEED_STEP: f64 = 0.05;
pub const TIMER_DEFAULT_SPEED: f64 = 1.00;

/// Safe bounds for `TickTargetMillisEvent::millis` (5 ms = 200 TPS max, 1000 ms = 1 TPS min).
const MIN_TARGET_MILLIS: f32 = 5.0;
const MAX_TARGET_MILLIS: f32 = 1000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimerSettings {
    pub enabled: bool,
    /// Client tick speed multiplier (`1.00x` = normal 20 TPS, `2.00x` = 40 TPS, `0.50x` = 10 TPS).
    pub speed: f64,
}

impl Default for TimerSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            speed: TIMER_DEFAULT_SPEED,
        }
    }
}

impl TimerSettings {
    pub fn clamp_speed(value: f64) -> f64 {
        if value.is_finite() {
            value.clamp(TIMER_MIN_SPEED, TIMER_MAX_SPEED)
        } else {
            TIMER_DEFAULT_SPEED
        }
    }
}

/// Computes the adjusted tick length in milliseconds for `Hooks::tick_target_millis`.
/// Returns `base_millis` untouched when disabled, out of world, or when `base_millis` is invalid.
pub fn target_millis(base_millis: f32, settings: TimerSettings, in_world: bool) -> f32 {
    if !in_world || !settings.enabled || !base_millis.is_finite() || base_millis <= 0.0 {
        return base_millis;
    }
    let speed = TimerSettings::clamp_speed(settings.speed) as f32;
    (base_millis / speed).clamp(MIN_TARGET_MILLIS, MAX_TARGET_MILLIS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_scales_tick_target_millis_when_enabled_in_world() {
        let off = TimerSettings {
            enabled: false,
            speed: 2.0,
        };
        assert_eq!(target_millis(50.0, off, true), 50.0);

        let fast = TimerSettings {
            enabled: true,
            speed: 2.0,
        };
        assert_eq!(target_millis(50.0, fast, false), 50.0);
        assert!((target_millis(50.0, fast, true) - 25.0).abs() < 1e-5);

        let slow = TimerSettings {
            enabled: true,
            speed: 0.5,
        };
        assert!((target_millis(50.0, slow, true) - 100.0).abs() < 1e-5);
    }

    #[test]
    fn timer_clamps_extreme_or_non_finite_speeds() {
        assert_eq!(TimerSettings::clamp_speed(f64::NAN), TIMER_DEFAULT_SPEED);
        assert_eq!(TimerSettings::clamp_speed(99.0), TIMER_MAX_SPEED);
        assert_eq!(TimerSettings::clamp_speed(-3.0), TIMER_MIN_SPEED);

        let max_fast = TimerSettings {
            enabled: true,
            speed: TIMER_MAX_SPEED,
        };
        assert!((target_millis(50.0, max_fast, true) - 10.0).abs() < 1e-5);
    }
}
