mod logic;

use std::sync::{Mutex, OnceLock};

use logic::{
    Action, BobberSnapshot, Controller, DEFAULT_MIN_DURABILITY, DEFAULT_RECAST_DELAY,
    DEFAULT_REEL_DELAY, MAX_DURABILITY_LIMIT, MAX_RECAST_DELAY, MAX_REEL_DELAY,
    MIN_DURABILITY_LIMIT, MIN_RECAST_DELAY, MIN_REEL_DELAY, RodInfo, Settings, SoundCue,
    TickInput, classify_sound,
};
use mod_api::{
    self, ClientDisconnectingEvent, ClientHost, ClientLevelUnloadEvent, ClientTickPostEvent, Flow,
    Hand, Hooks, InteractionAttempt, InteractionKey, InteractionKeyMappingTriggeredEvent,
    KeyRegistration, LoopContext, PlaySoundEvent, PlayerRef, Registrar, RegistrationContext,
    SettingSpec, Text,
};

const ID: &str = "autofish";
const TOGGLE: &str = "toggle";
const FISHING_ROD_ID: &str = "minecraft:fishing_rod";
const FISHING_BOBBER_ID: &str = "minecraft:fishing_bobber";
const BOBBER_SCAN_RADIUS: f64 = 36.0;
const MAX_QUEUED_SOUNDS: usize = 32;

struct SharedState {
    controller: Controller,
    sounds: Vec<SoundCue>,
}

impl Default for SharedState {
    fn default() -> Self {
        Self {
            controller: Controller::default(),
            sounds: Vec::new(),
        }
    }
}

static STATE: OnceLock<Mutex<SharedState>> = OnceLock::new();

fn state() -> &'static Mutex<SharedState> {
    STATE.get_or_init(|| Mutex::new(SharedState::default()))
}

#[derive(Default)]
struct Mod;

fn read_settings(host: &dyn ClientHost) -> Settings {
    Settings {
        enabled: host.setting_bool("enabled").unwrap_or(true),
        recast: host.setting_bool("recast").unwrap_or(true),
        reel_delay: Settings::clamp_ticks(
            host.setting_f64("reel_delay").unwrap_or(DEFAULT_REEL_DELAY),
            MIN_REEL_DELAY,
            MAX_REEL_DELAY,
            DEFAULT_REEL_DELAY,
        ),
        recast_delay: Settings::clamp_ticks(
            host.setting_f64("recast_delay")
                .unwrap_or(DEFAULT_RECAST_DELAY),
            MIN_RECAST_DELAY,
            MAX_RECAST_DELAY,
            DEFAULT_RECAST_DELAY,
        ),
        protect_rod: host.setting_bool("protect_rod").unwrap_or(true),
        min_durability: Settings::clamp_ticks(
            host.setting_f64("min_durability")
                .unwrap_or(DEFAULT_MIN_DURABILITY),
            MIN_DURABILITY_LIMIT,
            MAX_DURABILITY_LIMIT,
            DEFAULT_MIN_DURABILITY,
        ),
        detect_motion: host.setting_bool("detect_motion").unwrap_or(true),
        chat_feedback: host.setting_bool("chat_feedback").unwrap_or(true),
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
        let Some(kind) = entity.kind(host) else {
            continue;
        };
        if kind.id(host) != FISHING_BOBBER_ID {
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

fn reset_state() {
    if let Ok(mut guard) = state().lock() {
        guard.controller.reset();
        guard.sounds.clear();
    }
}

fn notify(host: &mut dyn ClientHost, settings: Settings, message: &str) {
    if settings.chat_feedback {
        let _ = host.chat_line(Text::literal(message));
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new(TOGGLE, "key.keyboard.k").label("key.autofish.toggle"),
        );

        let specs = [
            SettingSpec::toggle("enabled", "autofish.setting.enabled", true),
            SettingSpec::toggle("recast", "autofish.setting.recast", true),
            SettingSpec::range(
                "reel_delay",
                "autofish.setting.reel_delay",
                MIN_REEL_DELAY,
                MAX_REEL_DELAY,
                1.0,
                DEFAULT_REEL_DELAY,
            ),
            SettingSpec::range(
                "recast_delay",
                "autofish.setting.recast_delay",
                MIN_RECAST_DELAY,
                MAX_RECAST_DELAY,
                1.0,
                DEFAULT_RECAST_DELAY,
            ),
            SettingSpec::toggle("protect_rod", "autofish.setting.protect_rod", true),
            SettingSpec::range(
                "min_durability",
                "autofish.setting.min_durability",
                MIN_DURABILITY_LIMIT,
                MAX_DURABILITY_LIMIT,
                1.0,
                DEFAULT_MIN_DURABILITY,
            ),
            SettingSpec::toggle("detect_motion", "autofish.setting.detect_motion", true),
            SettingSpec::toggle("chat_feedback", "autofish.setting.chat_feedback", true),
        ];

        for spec in specs {
            if let Err(error) = r.register_setting(spec) {
                eprintln!("[{ID}] setting refused: {error:?}");
            }
        }
    }

    fn play_sound(&self, _: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        if !event.starting {
            return;
        }
        let Some(kind) = classify_sound(&event.original.identifier) else {
            return;
        };
        if let Ok(mut guard) = state().lock() {
            if guard.sounds.len() < MAX_QUEUED_SOUNDS {
                guard.sounds.push(SoundCue {
                    kind,
                    pos: event.original.position,
                });
            }
        }
    }

    fn interaction_key_mapping_triggered(
        &self,
        host: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        if event.cancelled
            || event.key != InteractionKey::Use
            || event.attempt != InteractionAttempt::Press
        {
            return Flow::Continue;
        }

        let ro: &dyn ClientHost = &*host;
        let Some(player) = ro.local_player() else {
            return Flow::Continue;
        };
        if player.is_spectator(ro).unwrap_or(false) {
            return Flow::Continue;
        }
        let has_rod = held_fishing_rod(ro, player).is_some();
        if !has_rod {
            return Flow::Continue;
        }
        let player_pos = player.entity().position(ro).unwrap_or([0.0; 3]);
        let bobbers = scan_bobbers(ro, player, player_pos);

        if let Ok(mut guard) = state().lock() {
            guard.controller.on_manual_use(true, &bobbers);
        }
        Flow::Continue
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let mut settings = read_settings(&*host);

        while host.consume_click(ID, TOGGLE) {
            settings.enabled = !settings.enabled;
            host.set_setting(
                ID,
                "enabled",
                if settings.enabled { "true" } else { "false" },
            );
            let msg = if settings.enabled {
                "[AutoFish] Enabled"
            } else {
                "[AutoFish] Disabled"
            };
            notify(host, settings, msg);
        }

        if host.is_paused() {
            return;
        }

        let ro: &dyn ClientHost = &*host;
        let Some(player) = ro.local_player() else {
            reset_state();
            return;
        };
        if player.is_spectator(ro).unwrap_or(false) {
            reset_state();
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
            guard.controller.tick(
                settings,
                TickInput {
                    playing,
                    player_pos,
                    rod,
                    bobbers: &bobbers,
                    sounds: &sounds,
                },
            )
        } else {
            Action::None
        };

        match action {
            Action::None => {}
            Action::UseRod => {
                let _ = host.click_mapping("key.use");
            }
            Action::UseRodAndWarnLowDurability(rem) => {
                let _ = host.click_mapping("key.use");
                notify(
                    host,
                    settings,
                    &format!(
                        "[AutoFish] Stopped recasting: fishing rod durability is low ({rem} left)."
                    ),
                );
            }
            Action::WarnLowDurability(rem) => {
                notify(
                    host,
                    settings,
                    &format!(
                        "[AutoFish] Stopped recasting: fishing rod durability is low ({rem} left)."
                    ),
                );
            }
        }
    }

    fn client_disconnecting(&self, _: &dyn ClientHost, _: &mut ClientDisconnectingEvent) {
        reset_state();
    }

    fn client_level_unload(&self, _: &mut dyn ClientHost, _: &mut ClientLevelUnloadEvent<'_>) {
        reset_state();
    }
}
