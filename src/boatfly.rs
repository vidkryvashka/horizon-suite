//! Boat Fly — smooth 3D flight while riding a boat on both singleplayer and multiplayer servers.
//!
//! Works client-side by overriding the controlled boat's velocity right before Horizon's
//! `entities_resolve` movement pass (which preserves block/world-border collisions, smooth
//! seat interpolation, and automatic `MoveVehicleRequest` server packets).

pub const BOATFLY_MIN_H_SPEED: f64 = 0.1;
pub const BOATFLY_MAX_H_SPEED: f64 = 4.0;
pub const BOATFLY_H_SPEED_STEP: f64 = 0.05;
pub const BOATFLY_DEFAULT_H_SPEED: f64 = 0.90;

pub const BOATFLY_MIN_V_SPEED: f64 = 0.05;
pub const BOATFLY_MAX_V_SPEED: f64 = 2.0;
pub const BOATFLY_V_SPEED_STEP: f64 = 0.05;
pub const BOATFLY_DEFAULT_V_SPEED: f64 = 0.45;

pub const BOATFLY_MIN_GLIDE: f64 = 0.0;
pub const BOATFLY_MAX_GLIDE: f64 = 0.25;
pub const BOATFLY_GLIDE_STEP: f64 = 0.01;
pub const BOATFLY_DEFAULT_GLIDE: f64 = 0.02;

/// Vanilla servers kick for vehicle flying after ~80 ticks without downward motion.
/// Nudging down `-0.04` blocks/tick every 25 ticks resets the server counter smoothly.
pub const ANTI_KICK_INTERVAL_TICKS: u32 = 25;
pub const ANTI_KICK_NUDGE: f64 = 0.04;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoatFlySettings {
    pub enabled: bool,
    /// Horizontal flight speed in blocks per tick.
    pub horizontal_speed: f64,
    /// Vertical ascend/descend speed in blocks per tick.
    pub vertical_speed: f64,
    /// Hold altitude with zero gravity when neither Space nor Ctrl is held.
    pub hover: bool,
    /// Gentle downward drift (blocks/tick) when `hover` is disabled.
    pub glide_speed: f64,
    /// Align boat yaw to the player's camera yaw for smooth 360° WASD flight.
    pub lock_yaw: bool,
    /// Periodic tiny downward nudge to avoid multiplayer vehicle-flight kicks.
    pub anti_kick: bool,
    /// Zero boat `fall_distance` each tick so landing never hurts player or breaks the boat.
    pub cancel_fall: bool,
}

impl Default for BoatFlySettings {
    fn default() -> Self {
        Self {
            enabled: false,
            horizontal_speed: BOATFLY_DEFAULT_H_SPEED,
            vertical_speed: BOATFLY_DEFAULT_V_SPEED,
            hover: true,
            glide_speed: BOATFLY_DEFAULT_GLIDE,
            lock_yaw: true,
            anti_kick: true,
            cancel_fall: true,
        }
    }
}

impl BoatFlySettings {
    pub fn clamp_h_speed(value: f64) -> f64 {
        if value.is_finite() {
            value.clamp(BOATFLY_MIN_H_SPEED, BOATFLY_MAX_H_SPEED)
        } else {
            BOATFLY_DEFAULT_H_SPEED
        }
    }

    pub fn clamp_v_speed(value: f64) -> f64 {
        if value.is_finite() {
            value.clamp(BOATFLY_MIN_V_SPEED, BOATFLY_MAX_V_SPEED)
        } else {
            BOATFLY_DEFAULT_V_SPEED
        }
    }

    pub fn clamp_glide(value: f64) -> f64 {
        if value.is_finite() {
            value.clamp(BOATFLY_MIN_GLIDE, BOATFLY_MAX_GLIDE)
        } else {
            BOATFLY_DEFAULT_GLIDE
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoatFlyInput {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
    pub ascend: bool,
    pub descend: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoatFlyStep {
    pub vel: [f64; 3],
    pub yaw: Option<f32>,
    pub zero_delta_rotation: bool,
    pub reset_fall: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BoatFlyController {
    airborne_ticks: u32,
}

impl BoatFlyController {
    pub fn reset(&mut self) {
        self.airborne_ticks = 0;
    }

    /// Computes the next tick's boat velocity and yaw override when Boat Fly is active.
    /// Returns `None` when disabled so vanilla boat physics run untouched.
    pub fn step(
        &mut self,
        settings: BoatFlySettings,
        input: BoatFlyInput,
        camera_yaw: f32,
        boat_yaw: f32,
        on_ground: bool,
    ) -> Option<BoatFlyStep> {
        if !settings.enabled {
            self.airborne_ticks = 0;
            return None;
        }

        let forward = f64::from(u8::from(input.forward)) - f64::from(u8::from(input.backward));
        let (yaw_deg, strafe) = if settings.lock_yaw {
            (
                camera_yaw,
                f64::from(u8::from(input.left)) - f64::from(u8::from(input.right)),
            )
        } else {
            (boat_yaw, 0.0)
        };

        let yaw_rad = f64::from(yaw_deg).to_radians();
        let raw_x = strafe * yaw_rad.cos() - forward * yaw_rad.sin();
        let raw_z = forward * yaw_rad.cos() + strafe * yaw_rad.sin();
        let horiz_len = raw_x.hypot(raw_z);
        let (vx, vz) = if horiz_len > 0.0 {
            let scale = settings.horizontal_speed / horiz_len;
            (raw_x * scale, raw_z * scale)
        } else {
            (0.0, 0.0)
        };

        let rise = f64::from(u8::from(input.ascend)) - f64::from(u8::from(input.descend));
        let mut vy = if rise != 0.0 {
            rise * settings.vertical_speed
        } else if settings.hover {
            0.0
        } else {
            -settings.glide_speed
        };

        if settings.anti_kick {
            if on_ground || vy <= -ANTI_KICK_NUDGE {
                self.airborne_ticks = 0;
            } else {
                self.airborne_ticks += 1;
                if self.airborne_ticks >= ANTI_KICK_INTERVAL_TICKS {
                    vy = -ANTI_KICK_NUDGE;
                    self.airborne_ticks = 0;
                }
            }
        } else {
            self.airborne_ticks = 0;
        }

        Some(BoatFlyStep {
            vel: [vx, vy, vz],
            yaw: settings.lock_yaw.then_some(camera_yaw),
            zero_delta_rotation: settings.lock_yaw,
            reset_fall: settings.cancel_fall,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_returns_none_and_resets_counter() {
        let mut ctrl = BoatFlyController { airborne_ticks: 12 };
        let step = ctrl.step(
            BoatFlySettings::default(),
            BoatFlyInput {
                forward: true,
                ascend: true,
                ..Default::default()
            },
            45.0,
            0.0,
            false,
        );
        assert!(step.is_none());
        assert_eq!(ctrl.airborne_ticks, 0);
    }

    #[test]
    fn lock_yaw_flies_along_camera_direction_with_normalized_diagonals() {
        let mut ctrl = BoatFlyController::default();
        let settings = BoatFlySettings {
            enabled: true,
            horizontal_speed: 1.0,
            vertical_speed: 0.5,
            hover: true,
            lock_yaw: true,
            anti_kick: false,
            ..Default::default()
        };

        // Yaw = 0 (South, +Z): forward -> +Z, left -> +X
        let step = ctrl
            .step(
                settings,
                BoatFlyInput {
                    forward: true,
                    left: true,
                    ascend: true,
                    ..Default::default()
                },
                0.0,
                90.0,
                false,
            )
            .expect("active");
        assert_eq!(step.yaw, Some(0.0));
        assert!(step.zero_delta_rotation);
        assert!(step.reset_fall);
        let horiz = step.vel[0].hypot(step.vel[2]);
        assert!((horiz - 1.0).abs() < 1e-9);
        assert!(step.vel[0] > 0.0 && step.vel[2] > 0.0);
        assert!((step.vel[1] - 0.5).abs() < 1e-9);
    }

    #[test]
    fn unlocked_yaw_uses_boat_facing_and_glide_when_hover_disabled() {
        let mut ctrl = BoatFlyController::default();
        let settings = BoatFlySettings {
            enabled: true,
            horizontal_speed: 0.8,
            hover: false,
            glide_speed: 0.03,
            lock_yaw: false,
            anti_kick: false,
            ..Default::default()
        };

        // Boat facing West (yaw = 90 -> -X), camera facing South (yaw = 0)
        let step = ctrl
            .step(
                settings,
                BoatFlyInput {
                    forward: true,
                    left: true, // ignored for strafe when unlocked
                    ..Default::default()
                },
                0.0,
                90.0,
                false,
            )
            .expect("active");
        assert_eq!(step.yaw, None);
        assert!(!step.zero_delta_rotation);
        assert!((step.vel[0] + 0.8).abs() < 1e-9);
        assert!(step.vel[2].abs() < 1e-9);
        assert!((step.vel[1] + 0.03).abs() < 1e-9);
    }

    #[test]
    fn anti_kick_nudges_down_every_interval_ticks_while_hovering() {
        let mut ctrl = BoatFlyController::default();
        let settings = BoatFlySettings {
            enabled: true,
            hover: true,
            anti_kick: true,
            ..Default::default()
        };

        for tick in 1..ANTI_KICK_INTERVAL_TICKS {
            let step = ctrl
                .step(settings, BoatFlyInput::default(), 0.0, 0.0, false)
                .unwrap();
            assert_eq!(step.vel[1], 0.0, "tick {tick} should hover flat");
        }
        let nudge = ctrl
            .step(settings, BoatFlyInput::default(), 0.0, 0.0, false)
            .unwrap();
        assert!((nudge.vel[1] + ANTI_KICK_NUDGE).abs() < 1e-9);

        // Next tick hovers flat again
        let next = ctrl
            .step(settings, BoatFlyInput::default(), 0.0, 0.0, false)
            .unwrap();
        assert_eq!(next.vel[1], 0.0);
    }

    #[test]
    fn clamping_handles_out_of_range_and_non_finite_values() {
        assert_eq!(BoatFlySettings::clamp_h_speed(99.0), BOATFLY_MAX_H_SPEED);
        assert_eq!(BoatFlySettings::clamp_h_speed(f64::NAN), BOATFLY_DEFAULT_H_SPEED);
        assert_eq!(BoatFlySettings::clamp_v_speed(-1.0), BOATFLY_MIN_V_SPEED);
        assert_eq!(BoatFlySettings::clamp_glide(f64::INFINITY), BOATFLY_DEFAULT_GLIDE);
    }
}
