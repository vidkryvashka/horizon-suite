pub const DEFAULT_REEL_DELAY: f64 = 2.0;
pub const MIN_REEL_DELAY: f64 = 0.0;
pub const MAX_REEL_DELAY: f64 = 10.0;

pub const DEFAULT_RECAST_DELAY: f64 = 15.0;
pub const MIN_RECAST_DELAY: f64 = 5.0;
pub const MAX_RECAST_DELAY: f64 = 60.0;

pub const DEFAULT_MIN_DURABILITY: f64 = 5.0;
pub const MIN_DURABILITY_LIMIT: f64 = 1.0;
pub const MAX_DURABILITY_LIMIT: f64 = 20.0;

pub const DEFAULT_AFK_INTERVAL_SECS: f64 = 25.0;
pub const MIN_AFK_INTERVAL_SECS: f64 = 10.0;
pub const MAX_AFK_INTERVAL_SECS: f64 = 120.0;
pub const AFK_INTERVAL_STEP_SECS: f64 = 5.0;
/// Gentle strafe magnitude applied during a 2-tick symmetric left/right Anti-AFK nudge.
pub const AFK_STRAFE_AMOUNT: f32 = 0.35;
const AFK_STEP_TICKS: u32 = 2;
const AFK_PAUSE_TICKS: u32 = 4;

const CAST_GRACE_TICKS: u64 = 15;
const BOBBER_MATCH_RADIUS_SQ: f64 = 2.5 * 2.5;
const FALLBACK_SPLASH_RADIUS_SQ: f64 = 34.0 * 34.0;
const CAST_SOUND_RADIUS_SQ: f64 = 4.5 * 4.5;
const RETRIEVE_SOUND_RADIUS_SQ: f64 = 3.0 * 3.0;
const BOBBER_ACQUIRE_RADIUS_SQ: f64 = 12.0 * 12.0;
const BOBBER_ACQUIRE_WINDOW_TICKS: u64 = 20;
const BOBBER_MISSING_LIMIT: u32 = 3;
const MOTION_SETTLE_TICKS: u32 = 15;
const MOTION_MAX_HORIZ_SQ: f64 = 0.03 * 0.03;
const MOTION_CALM_VY: f64 = 0.06;
const MOTION_BITE_VY: f64 = -0.10;
const MOTION_BITE_DY: f64 = -0.12;
const SYNTHETIC_USE_SUPPRESS_TICKS: u64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub enabled: bool,
    pub recast: bool,
    pub reel_delay: u32,
    pub recast_delay: u32,
    pub protect_rod: bool,
    pub min_durability: u32,
    pub detect_motion: bool,
    pub anti_afk: bool,
    pub afk_interval_secs: u32,
    pub chat_feedback: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            recast: true,
            reel_delay: DEFAULT_REEL_DELAY as u32,
            recast_delay: DEFAULT_RECAST_DELAY as u32,
            protect_rod: true,
            min_durability: DEFAULT_MIN_DURABILITY as u32,
            detect_motion: true,
            anti_afk: true,
            afk_interval_secs: DEFAULT_AFK_INTERVAL_SECS as u32,
            chat_feedback: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfkStrafe {
    None,
    Left,
    Right,
}

impl AfkStrafe {
    pub fn strafe_value(self) -> f32 {
        match self {
            AfkStrafe::None => 0.0,
            AfkStrafe::Left => AFK_STRAFE_AMOUNT,
            AfkStrafe::Right => -AFK_STRAFE_AMOUNT,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AfkPhase {
    Waiting { ticks_left: u32 },
    FirstStep { ticks_left: u32, left_first: bool },
    Pause { ticks_left: u32, left_first: bool },
    ReturnStep { ticks_left: u32, left_first: bool },
}

/// Generates subtle, symmetric left-then-right (and next time right-then-left) micro-strafes
/// while AutoFish is active so servers don't flag the player as AFK and net drift stays zero.
#[derive(Clone, Copy, Debug)]
pub struct AfkController {
    phase: AfkPhase,
    next_left_first: bool,
    current: AfkStrafe,
}

impl Default for AfkController {
    fn default() -> Self {
        Self {
            phase: AfkPhase::Waiting {
                ticks_left: (DEFAULT_AFK_INTERVAL_SECS as u32) * 20,
            },
            next_left_first: true,
            current: AfkStrafe::None,
        }
    }
}

impl AfkController {
    pub fn reset(&mut self, interval_secs: u32) {
        let ticks = interval_secs.clamp(
            MIN_AFK_INTERVAL_SECS as u32,
            MAX_AFK_INTERVAL_SECS as u32,
        ) * 20;
        self.phase = AfkPhase::Waiting { ticks_left: ticks };
        self.current = AfkStrafe::None;
    }

    pub fn current_strafe(&self) -> AfkStrafe {
        self.current
    }

    pub fn cancel_on_manual_input(&mut self, interval_secs: u32) {
        self.reset(interval_secs);
    }

    pub fn tick(&mut self, active: bool, settings: Settings) -> AfkStrafe {
        if !active || !settings.enabled || !settings.anti_afk {
            self.reset(settings.afk_interval_secs);
            return AfkStrafe::None;
        }
        let interval_ticks = settings.afk_interval_secs.clamp(
            MIN_AFK_INTERVAL_SECS as u32,
            MAX_AFK_INTERVAL_SECS as u32,
        ) * 20;

        self.current = match self.phase {
            AfkPhase::Waiting { mut ticks_left } => {
                if ticks_left > interval_ticks {
                    ticks_left = interval_ticks;
                }
                if ticks_left > 1 {
                    self.phase = AfkPhase::Waiting {
                        ticks_left: ticks_left - 1,
                    };
                    AfkStrafe::None
                } else {
                    let left_first = self.next_left_first;
                    self.next_left_first = !self.next_left_first;
                    self.phase = AfkPhase::FirstStep {
                        ticks_left: AFK_STEP_TICKS,
                        left_first,
                    };
                    if left_first {
                        AfkStrafe::Left
                    } else {
                        AfkStrafe::Right
                    }
                }
            }
            AfkPhase::FirstStep {
                ticks_left,
                left_first,
            } => {
                if ticks_left > 1 {
                    self.phase = AfkPhase::FirstStep {
                        ticks_left: ticks_left - 1,
                        left_first,
                    };
                    if left_first {
                        AfkStrafe::Left
                    } else {
                        AfkStrafe::Right
                    }
                } else {
                    self.phase = AfkPhase::Pause {
                        ticks_left: AFK_PAUSE_TICKS,
                        left_first,
                    };
                    AfkStrafe::None
                }
            }
            AfkPhase::Pause {
                ticks_left,
                left_first,
            } => {
                if ticks_left > 1 {
                    self.phase = AfkPhase::Pause {
                        ticks_left: ticks_left - 1,
                        left_first,
                    };
                    AfkStrafe::None
                } else {
                    self.phase = AfkPhase::ReturnStep {
                        ticks_left: AFK_STEP_TICKS,
                        left_first,
                    };
                    if left_first {
                        AfkStrafe::Right
                    } else {
                        AfkStrafe::Left
                    }
                }
            }
            AfkPhase::ReturnStep {
                ticks_left,
                left_first,
            } => {
                if ticks_left > 1 {
                    self.phase = AfkPhase::ReturnStep {
                        ticks_left: ticks_left - 1,
                        left_first,
                    };
                    if left_first {
                        AfkStrafe::Right
                    } else {
                        AfkStrafe::Left
                    }
                } else {
                    self.phase = AfkPhase::Waiting {
                        ticks_left: interval_ticks,
                    };
                    AfkStrafe::None
                }
            }
        };
        self.current
    }
}

impl Settings {
    pub fn clamp_ticks(value: f64, min: f64, max: f64, default: f64) -> u32 {
        let v = if value.is_finite() {
            value.round().clamp(min, max)
        } else {
            default
        };
        v as u32
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundKind {
    Splash,
    Throw,
    Retrieve,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundCue {
    pub kind: SoundKind,
    pub pos: [f64; 3],
}

pub fn classify_sound(identifier: &str) -> Option<SoundKind> {
    let path = identifier.strip_prefix("minecraft:").unwrap_or(identifier);
    match path {
        "entity.fishing_bobber.splash" => Some(SoundKind::Splash),
        "entity.fishing_bobber.throw" => Some(SoundKind::Throw),
        "entity.fishing_bobber.retrieve" => Some(SoundKind::Retrieve),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BobberSnapshot {
    pub id: u32,
    pub pos: [f64; 3],
    pub vel: [f64; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RodInfo {
    pub remaining_durability: Option<u32>,
}

impl RodInfo {
    pub fn low_durability(&self, settings: Settings) -> Option<u32> {
        if !settings.protect_rod {
            return None;
        }
        let rem = self.remaining_durability?;
        (rem <= settings.min_durability).then_some(rem)
    }
}

pub struct TickInput<'a> {
    pub playing: bool,
    pub player_pos: [f64; 3],
    pub rod: Option<RodInfo>,
    pub bobbers: &'a [BobberSnapshot],
    pub sounds: &'a [SoundCue],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    UseRod,
    UseRodAndWarnLowDurability(u32),
    WarnLowDurability(u32),
}

#[derive(Clone, Debug, PartialEq)]
struct FishingState {
    cast_tick: u64,
    ignored_bobber_ids: Vec<u32>,
    bobber_id: Option<u32>,
    last_bobber_pos: Option<[f64; 3]>,
    last_bobber_y: Option<f64>,
    settle_ticks: u32,
    missing_ticks: u32,
}

impl FishingState {
    fn new(cast_tick: u64, existing_bobbers: &[BobberSnapshot]) -> Self {
        Self {
            cast_tick,
            ignored_bobber_ids: existing_bobbers.iter().map(|b| b.id).collect(),
            bobber_id: None,
            last_bobber_pos: None,
            last_bobber_y: None,
            settle_ticks: 0,
            missing_ticks: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Phase {
    Idle,
    Fishing(FishingState),
    PendingReel { ticks_left: u32 },
    PendingRecast { ticks_left: u32 },
}

#[derive(Clone, Debug)]
pub struct Controller {
    tick: u64,
    phase: Phase,
    suppress_use_until: Option<u64>,
    last_manual_use_tick: Option<u64>,
    last_warned_durability: Option<u32>,
}

impl Default for Controller {
    fn default() -> Self {
        Self {
            tick: 0,
            phase: Phase::Idle,
            suppress_use_until: None,
            last_manual_use_tick: None,
            last_warned_durability: None,
        }
    }
}

impl Controller {
    pub fn reset(&mut self) {
        self.phase = Phase::Idle;
        self.suppress_use_until = None;
        self.last_manual_use_tick = None;
        self.last_warned_durability = None;
    }

    pub fn is_active_fishing(&self) -> bool {
        !matches!(self.phase, Phase::Idle)
    }

    #[cfg(test)]
    pub fn is_fishing(&self) -> bool {
        matches!(self.phase, Phase::Fishing(_))
    }

    pub fn on_manual_use(&mut self, has_rod: bool, existing_bobbers: &[BobberSnapshot]) {
        if !has_rod
            || self
                .suppress_use_until
                .is_some_and(|until| self.tick <= until)
        {
            return;
        }
        if self.last_manual_use_tick == Some(self.tick) {
            return;
        }
        self.last_manual_use_tick = Some(self.tick);

        match self.phase {
            Phase::Idle => {
                self.phase = Phase::Fishing(FishingState::new(self.tick, existing_bobbers));
                self.last_warned_durability = None;
            }
            Phase::Fishing(_) | Phase::PendingReel { .. } | Phase::PendingRecast { .. } => {
                self.phase = Phase::Idle;
            }
        }
    }

    pub fn tick(&mut self, settings: Settings, input: TickInput<'_>) -> Action {
        self.tick = self.tick.wrapping_add(1);
        let now = self.tick;

        let Some(rod) = input.rod else {
            self.phase = Phase::Idle;
            self.last_warned_durability = None;
            return Action::None;
        };

        if rod.low_durability(settings).is_none() {
            self.last_warned_durability = None;
        }

        if !settings.enabled {
            // Keep passive fishing tracking so enabling mid-cast works seamlessly,
            // but cancel any queued synthetic reel/recast actions.
            match &mut self.phase {
                Phase::PendingReel { .. } | Phase::PendingRecast { .. } => {
                    self.phase = Phase::Idle;
                }
                Phase::Idle => {
                    self.maybe_enter_from_throw(now, input.player_pos, input.bobbers, input.sounds);
                }
                Phase::Fishing(state) => {
                    if !update_bobber_tracking(
                        now,
                        state,
                        input.player_pos,
                        input.bobbers,
                        input.sounds,
                    ) {
                        self.phase = Phase::Idle;
                    }
                }
            }
            return Action::None;
        }

        match &mut self.phase {
            Phase::Idle => {
                self.maybe_enter_from_throw(now, input.player_pos, input.bobbers, input.sounds);
                Action::None
            }

            Phase::Fishing(state) => {
                if !update_bobber_tracking(
                    now,
                    state,
                    input.player_pos,
                    input.bobbers,
                    input.sounds,
                ) {
                    self.phase = Phase::Idle;
                    return Action::None;
                }

                if now.saturating_sub(state.cast_tick) < CAST_GRACE_TICKS {
                    return Action::None;
                }

                let sound_bite = detect_splash_bite(state, input.player_pos, input.sounds);
                let motion_bite = settings.detect_motion && detect_motion_bite(state, input.bobbers);

                if sound_bite || motion_bite {
                    if settings.reel_delay == 0 && input.playing {
                        return self.execute_reel(now, settings, rod);
                    }
                    self.phase = Phase::PendingReel {
                        ticks_left: settings.reel_delay,
                    };
                }
                Action::None
            }

            Phase::PendingReel { ticks_left } => {
                if *ticks_left > 0 {
                    *ticks_left -= 1;
                    return Action::None;
                }
                if !input.playing {
                    return Action::None;
                }
                self.execute_reel(now, settings, rod)
            }

            Phase::PendingRecast { ticks_left } => {
                if *ticks_left > 0 {
                    *ticks_left -= 1;
                    return Action::None;
                }
                if !input.playing {
                    return Action::None;
                }
                if let Some(rem) = rod.low_durability(settings) {
                    self.phase = Phase::Idle;
                    if self.last_warned_durability != Some(rem) {
                        self.last_warned_durability = Some(rem);
                        return Action::WarnLowDurability(rem);
                    }
                    return Action::None;
                }
                self.suppress_use_until = Some(now + SYNTHETIC_USE_SUPPRESS_TICKS);
                self.phase = Phase::Fishing(FishingState::new(now, input.bobbers));
                Action::UseRod
            }
        }
    }

    fn execute_reel(&mut self, now: u64, settings: Settings, rod: RodInfo) -> Action {
        self.suppress_use_until = Some(now + SYNTHETIC_USE_SUPPRESS_TICKS);
        if !settings.recast {
            self.phase = Phase::Idle;
            return Action::UseRod;
        }
        // Reeling in a catch consumes 1 durability on vanilla rods (or 0 with Unbreaking).
        // Estimate post-reel durability conservatively for immediate low-durability protection.
        let post_reel = RodInfo {
            remaining_durability: rod.remaining_durability.map(|r| r.saturating_sub(1)),
        };
        if let Some(rem) = post_reel.low_durability(settings) {
            self.phase = Phase::Idle;
            if self.last_warned_durability != Some(rem) {
                self.last_warned_durability = Some(rem);
                return Action::UseRodAndWarnLowDurability(rem);
            }
            return Action::UseRod;
        }
        self.phase = Phase::PendingRecast {
            ticks_left: settings.recast_delay,
        };
        Action::UseRod
    }

    fn maybe_enter_from_throw(
        &mut self,
        now: u64,
        player_pos: [f64; 3],
        bobbers: &[BobberSnapshot],
        sounds: &[SoundCue],
    ) {
        if self.last_manual_use_tick == Some(now) {
            return;
        }
        let threw_near_player = sounds.iter().any(|s| {
            s.kind == SoundKind::Throw && dist_sq(s.pos, player_pos) <= CAST_SOUND_RADIUS_SQ
        });
        if threw_near_player {
            self.phase = Phase::Fishing(FishingState::new(now, bobbers));
        }
    }
}

/// Updates tracked bobber state. Returns `false` if the bobber is gone / line retrieved.
fn update_bobber_tracking(
    now: u64,
    state: &mut FishingState,
    player_pos: [f64; 3],
    bobbers: &[BobberSnapshot],
    sounds: &[SoundCue],
) -> bool {
    if let Some(id) = state.bobber_id {
        if let Some(b) = bobbers.iter().find(|b| b.id == id) {
            state.missing_ticks = 0;
            state.last_bobber_pos = Some(b.pos);
            let horiz_sq = b.vel[0] * b.vel[0] + b.vel[2] * b.vel[2];
            if horiz_sq <= MOTION_MAX_HORIZ_SQ && b.vel[1].abs() <= MOTION_CALM_VY {
                state.settle_ticks = state.settle_ticks.saturating_add(1);
            } else if horiz_sq > MOTION_MAX_HORIZ_SQ {
                state.settle_ticks = 0;
            }
            return true;
        }
        state.missing_ticks = state.missing_ticks.saturating_add(1);
        return state.missing_ticks < BOBBER_MISSING_LIMIT;
    }

    // Try to lock onto a newly spawned bobber near the player shortly after cast.
    if now.saturating_sub(state.cast_tick) <= BOBBER_ACQUIRE_WINDOW_TICKS {
        let candidate = bobbers
            .iter()
            .filter(|b| !state.ignored_bobber_ids.contains(&b.id))
            .filter(|b| dist_sq(b.pos, player_pos) <= BOBBER_ACQUIRE_RADIUS_SQ)
            .min_by(|a, b| dist_sq(a.pos, player_pos).total_cmp(&dist_sq(b.pos, player_pos)));
        if let Some(b) = candidate {
            state.bobber_id = Some(b.id);
            state.last_bobber_pos = Some(b.pos);
            state.last_bobber_y = Some(b.pos[1]);
            return true;
        }
    }

    // Fallback when no bobber entity was tracked: a retrieve sound right at the player ends fishing.
    if now.saturating_sub(state.cast_tick) > 3 {
        let retrieved = sounds.iter().any(|s| {
            s.kind == SoundKind::Retrieve && dist_sq(s.pos, player_pos) <= RETRIEVE_SOUND_RADIUS_SQ
        });
        if retrieved {
            return false;
        }
    }

    true
}

fn detect_splash_bite(state: &FishingState, player_pos: [f64; 3], sounds: &[SoundCue]) -> bool {
    for cue in sounds {
        if cue.kind != SoundKind::Splash {
            continue;
        }
        if let Some(bobber_pos) = state.last_bobber_pos {
            if dist_sq(cue.pos, bobber_pos) <= BOBBER_MATCH_RADIUS_SQ {
                return true;
            }
        } else if dist_sq(cue.pos, player_pos) <= FALLBACK_SPLASH_RADIUS_SQ {
            return true;
        }
    }
    false
}

fn detect_motion_bite(state: &mut FishingState, bobbers: &[BobberSnapshot]) -> bool {
    let Some(id) = state.bobber_id else {
        return false;
    };
    let Some(b) = bobbers.iter().find(|b| b.id == id) else {
        return false;
    };
    let prev_y = state.last_bobber_y.replace(b.pos[1]);
    if state.settle_ticks < MOTION_SETTLE_TICKS {
        return false;
    }
    let horiz_sq = b.vel[0] * b.vel[0] + b.vel[2] * b.vel[2];
    if horiz_sq > MOTION_MAX_HORIZ_SQ {
        return false;
    }
    let dy = prev_y.map_or(0.0, |py| b.pos[1] - py);
    b.vel[1] <= MOTION_BITE_VY || dy <= MOTION_BITE_DY
}

fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rod(remaining: u32) -> Option<RodInfo> {
        Some(RodInfo {
            remaining_durability: Some(remaining),
        })
    }

    #[test]
    fn classifies_vanilla_fishing_sounds() {
        assert_eq!(
            classify_sound("minecraft:entity.fishing_bobber.splash"),
            Some(SoundKind::Splash)
        );
        assert_eq!(
            classify_sound("entity.fishing_bobber.throw"),
            Some(SoundKind::Throw)
        );
        assert_eq!(
            classify_sound("minecraft:entity.fishing_bobber.retrieve"),
            Some(SoundKind::Retrieve)
        );
        assert_eq!(classify_sound("minecraft:entity.player.splash"), None);
    }

    #[test]
    fn reels_on_matching_bobber_splash_and_recasts() {
        let mut ctrl = Controller::default();
        let settings = Settings {
            reel_delay: 2,
            recast_delay: 5,
            ..Settings::default()
        };
        let player = [0.0, 64.0, 0.0];
        let other_bobber = BobberSnapshot {
            id: 10,
            pos: [12.0, 63.0, 0.0],
            vel: [0.0, 0.0, 0.0],
        };

        // Player casts while another player's bobber (id 10) already exists.
        ctrl.on_manual_use(true, &[other_bobber]);
        assert!(ctrl.is_fishing());

        let my_bobber = BobberSnapshot {
            id: 20,
            pos: [0.0, 63.0, 5.0],
            vel: [0.0, 0.0, 0.0],
        };

        // Tick past cast grace period and lock onto our bobber (id 20).
        for _ in 0..20 {
            let act = ctrl.tick(
                settings,
                TickInput {
                    playing: true,
                    player_pos: player,
                    rod: rod(50),
                    bobbers: &[other_bobber, my_bobber],
                    sounds: &[],
                },
            );
            assert_eq!(act, Action::None);
        }

        // Splash at the OTHER player's bobber must be ignored!
        let act = ctrl.tick(
            settings,
            TickInput {
                playing: true,
                player_pos: player,
                rod: rod(50),
                bobbers: &[other_bobber, my_bobber],
                sounds: &[SoundCue {
                    kind: SoundKind::Splash,
                    pos: other_bobber.pos,
                }],
            },
        );
        assert_eq!(act, Action::None);

        // Splash at OUR bobber triggers reel after reel_delay=2 ticks.
        let act = ctrl.tick(
            settings,
            TickInput {
                playing: true,
                player_pos: player,
                rod: rod(50),
                bobbers: &[other_bobber, my_bobber],
                sounds: &[SoundCue {
                    kind: SoundKind::Splash,
                    pos: [0.2, 63.0, 5.1],
                }],
            },
        );
        assert_eq!(act, Action::None);

        // Countdown: 2 -> 1 -> 0 -> reel!
        for expected in [Action::None, Action::None, Action::UseRod] {
            let act = ctrl.tick(
                settings,
                TickInput {
                    playing: true,
                    player_pos: player,
                    rod: rod(50),
                    bobbers: &[other_bobber, my_bobber],
                    sounds: &[],
                },
            );
            assert_eq!(act, expected);
        }

        // Synthetic use suppression ignores the callback from our own reel click.
        ctrl.on_manual_use(true, &[other_bobber]);

        // Recast countdown: 5 ticks, then recast!
        for _ in 0..5 {
            assert_eq!(
                ctrl.tick(
                    settings,
                    TickInput {
                        playing: true,
                        player_pos: player,
                        rod: rod(49),
                        bobbers: &[other_bobber],
                        sounds: &[],
                    },
                ),
                Action::None
            );
        }
        assert_eq!(
            ctrl.tick(
                settings,
                TickInput {
                    playing: true,
                    player_pos: player,
                    rod: rod(49),
                    bobbers: &[other_bobber],
                    sounds: &[],
                },
            ),
            Action::UseRod
        );
        assert!(ctrl.is_fishing());
    }

    #[test]
    fn protects_low_durability_rod_after_reeling_catch() {
        let mut ctrl = Controller::default();
        let settings = Settings {
            reel_delay: 0,
            recast: true,
            protect_rod: true,
            min_durability: 5,
            ..Settings::default()
        };
        let player = [0.0, 64.0, 0.0];
        ctrl.on_manual_use(true, &[]);

        for _ in 0..16 {
            assert_eq!(
                ctrl.tick(
                    settings,
                    TickInput {
                        playing: true,
                        player_pos: player,
                        rod: rod(6),
                        bobbers: &[],
                        sounds: &[],
                    },
                ),
                Action::None
            );
        }

        // Bite with 6 durability left -> post-reel is 5 <= min_durability(5):
        // Reels in the catch, warns, and does NOT recast.
        let act = ctrl.tick(
            settings,
            TickInput {
                playing: true,
                player_pos: player,
                rod: rod(6),
                bobbers: &[],
                sounds: &[SoundCue {
                    kind: SoundKind::Splash,
                    pos: [0.0, 63.0, 6.0],
                }],
            },
        );
        assert_eq!(act, Action::UseRodAndWarnLowDurability(5));
        assert!(!ctrl.is_fishing());
    }

    #[test]
    fn detects_bobber_motion_bite_when_settled() {
        let mut ctrl = Controller::default();
        let settings = Settings {
            reel_delay: 0,
            detect_motion: true,
            recast: false,
            ..Settings::default()
        };
        let player = [0.0, 64.0, 0.0];
        ctrl.on_manual_use(true, &[]);

        let calm = BobberSnapshot {
            id: 42,
            pos: [0.0, 63.0, 6.0],
            vel: [0.0, 0.01, 0.0],
        };
        for _ in 0..20 {
            assert_eq!(
                ctrl.tick(
                    settings,
                    TickInput {
                        playing: true,
                        player_pos: player,
                        rod: rod(40),
                        bobbers: &[calm],
                        sounds: &[],
                    },
                ),
                Action::None
            );
        }

        let plunge = BobberSnapshot {
            id: 42,
            pos: [0.0, 62.75, 6.0],
            vel: [0.0, -0.25, 0.0],
        };
        let act = ctrl.tick(
            settings,
            TickInput {
                playing: true,
                player_pos: player,
                rod: rod(40),
                bobbers: &[plunge],
                sounds: &[],
            },
        );
        assert_eq!(act, Action::UseRod);
    }

    #[test]
    fn cancels_when_player_puts_away_rod() {
        let mut ctrl = Controller::default();
        let settings = Settings::default();
        ctrl.on_manual_use(true, &[]);
        assert!(ctrl.is_fishing());

        let act = ctrl.tick(
            settings,
            TickInput {
                playing: true,
                player_pos: [0.0, 64.0, 0.0],
                rod: None,
                bobbers: &[],
                sounds: &[],
            },
        );
        assert_eq!(act, Action::None);
        assert!(!ctrl.is_fishing());
    }

    #[test]
    fn anti_afk_performs_symmetric_left_and_right_micro_strafes_and_resets_on_manual_input() {
        let mut afk = AfkController::default();
        let settings = Settings {
            enabled: true,
            anti_afk: true,
            afk_interval_secs: 10,
            ..Settings::default()
        };

        let mut left_ticks = 0u32;
        let mut right_ticks = 0u32;
        // Run slightly past one full 10s (200 tick) cycle + maneuver duration
        for _ in 0..215 {
            match afk.tick(true, settings) {
                AfkStrafe::Left => left_ticks += 1,
                AfkStrafe::Right => right_ticks += 1,
                AfkStrafe::None => {}
            }
        }
        assert_eq!(left_ticks, AFK_STEP_TICKS);
        assert_eq!(right_ticks, AFK_STEP_TICKS);
        assert_eq!(afk.current_strafe(), AfkStrafe::None);

        // Manual input cancels any active strafe immediately
        afk.cancel_on_manual_input(settings.afk_interval_secs);
        assert_eq!(afk.current_strafe(), AfkStrafe::None);
    }
}
