mod logic;

use std::sync::{Mutex, OnceLock};

use logic::{FullbrightState, Settings, should_hide};
use mod_api::{
    self, BlockPart, BlockRenderVisibilityEvent, ClientDisconnectingEvent, ClientHost,
    ClientLevelUnloadEvent, ClientTickPostEvent, Hooks, KeyRegistration, Registrar,
    RegistrationContext, SettingSpec, Text,
};

const ID: &str = "xray";
const TOGGLE: &str = "toggle";

/// Broad vanilla block tags covering terrain, foliage, fluids, wood, stone, and surface blocks.
const XRAY_BLOCK_TAGS: &[&str] = &[
    "minecraft:mineable/pickaxe",
    "minecraft:mineable/shovel",
    "minecraft:mineable/axe",
    "minecraft:mineable/hoe",
    "minecraft:replaceable",
    "minecraft:base_stone_overworld",
    "minecraft:base_stone_nether",
    "minecraft:overworld_carver_replaceables",
    "minecraft:nether_carver_replaceables",
    "minecraft:dirt",
    "minecraft:sand",
    "minecraft:terracotta",
    "minecraft:ice",
    "minecraft:snow",
    "minecraft:leaves",
    "minecraft:logs",
    "minecraft:planks",
    "minecraft:wool",
    "minecraft:wool_carpets",
    "minecraft:flowers",
    "minecraft:saplings",
    "minecraft:corals",
    "minecraft:coral_blocks",
    "minecraft:wall_corals",
    "minecraft:impermeable",
    "minecraft:climbable",
    "minecraft:crops",
    "minecraft:cave_vines",
];

/// Vanilla blocks that may not belong to the tags above.
const XRAY_EXTRA_BLOCKS: &[&str] = &[
    "minecraft:bedrock",
    "minecraft:water",
    "minecraft:lava",
    "minecraft:kelp",
    "minecraft:kelp_plant",
    "minecraft:seagrass",
    "minecraft:tall_seagrass",
    "minecraft:bubble_column",
    "minecraft:glass",
    "minecraft:tinted_glass",
    "minecraft:glass_pane",
    "minecraft:cobweb",
    "minecraft:sugar_cane",
    "minecraft:cactus",
    "minecraft:lily_pad",
    "minecraft:brown_mushroom",
    "minecraft:red_mushroom",
    "minecraft:crimson_fungus",
    "minecraft:warped_fungus",
    "minecraft:crimson_roots",
    "minecraft:warped_roots",
    "minecraft:nether_sprouts",
    "minecraft:glowstone",
    "minecraft:sea_lantern",
    "minecraft:slime_block",
    "minecraft:honey_block",
    "minecraft:amethyst_cluster",
    "minecraft:small_amethyst_bud",
    "minecraft:medium_amethyst_bud",
    "minecraft:large_amethyst_bud",
    "minecraft:budding_amethyst",
    "minecraft:reinforced_deepslate",
    "minecraft:barrier",
];

struct SharedState {
    settings: Settings,
    world_synced: bool,
    fullbright: FullbrightState,
}

impl Default for SharedState {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            world_synced: false,
            fullbright: FullbrightState::default(),
        }
    }
}

static STATE: OnceLock<Mutex<SharedState>> = OnceLock::new();

fn state() -> &'static Mutex<SharedState> {
    STATE.get_or_init(|| Mutex::new(SharedState::default()))
}

pub fn take_gamma_target(
    fullbright_held: bool,
    settings_gamma: f32,
    renderer_gamma: Option<f32>,
) -> Option<f32> {
    let mut guard = state().lock().ok()?;
    let wants = guard.world_synced && guard.settings.wants_fullbright();
    guard
        .fullbright
        .next_gamma(wants, fullbright_held, settings_gamma, renderer_gamma)
}

#[derive(Clone, Copy, Default)]
struct XrayPart;

#[mod_api::horizon_part]
impl BlockPart for XrayPart {
    fn block_render_visibility(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockRenderVisibilityEvent,
    ) {
        let settings = state()
            .lock()
            .map(|g| g.settings)
            .unwrap_or_else(|_| read_settings(host));
        if !settings.enabled {
            event.hidden = false;
            return;
        }
        let block_id = event.state.block().id(host);
        event.hidden = should_hide(&block_id, settings);
    }
}

#[derive(Default)]
struct Mod;

fn read_settings(host: &dyn ClientHost) -> Settings {
    Settings {
        enabled: host.setting_bool("enabled").unwrap_or(false),
        fullbright: host.setting_bool("fullbright").unwrap_or(true),
        show_valuable_ores: host.setting_bool("show_valuable_ores").unwrap_or(true),
        show_common_ores: host.setting_bool("show_common_ores").unwrap_or(true),
        show_spawners: host.setting_bool("show_spawners").unwrap_or(true),
        show_containers: host.setting_bool("show_containers").unwrap_or(true),
        show_portals: host.setting_bool("show_portals").unwrap_or(true),
        show_fluids: host.setting_bool("show_fluids").unwrap_or(false),
        show_redstone: host.setting_bool("show_redstone").unwrap_or(false),
        show_structures: host.setting_bool("show_structures").unwrap_or(false),
        chat_feedback: host.setting_bool("chat_feedback").unwrap_or(true),
    }
}

fn clear_world_sync() {
    if let Ok(mut guard) = state().lock() {
        guard.world_synced = false;
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new(TOGGLE, "key.keyboard.x").label("key.xray.toggle"),
        );

        let specs = [
            SettingSpec::toggle("enabled", "xray.setting.enabled", false),
            SettingSpec::toggle("fullbright", "xray.setting.fullbright", true),
            SettingSpec::toggle("show_valuable_ores", "xray.setting.show_valuable_ores", true),
            SettingSpec::toggle("show_common_ores", "xray.setting.show_common_ores", true),
            SettingSpec::toggle("show_spawners", "xray.setting.show_spawners", true),
            SettingSpec::toggle("show_containers", "xray.setting.show_containers", true),
            SettingSpec::toggle("show_portals", "xray.setting.show_portals", true),
            SettingSpec::toggle("show_fluids", "xray.setting.show_fluids", false),
            SettingSpec::toggle("show_redstone", "xray.setting.show_redstone", false),
            SettingSpec::toggle("show_structures", "xray.setting.show_structures", false),
            SettingSpec::toggle("chat_feedback", "xray.setting.chat_feedback", true),
        ];

        for spec in specs {
            if let Err(error) = r.register_setting(spec) {
                eprintln!("[{ID}] setting refused: {error:?}");
            }
        }

        for tag in XRAY_BLOCK_TAGS {
            r.block_part_tag(tag, XrayPart);
        }
        for block_id in XRAY_EXTRA_BLOCKS {
            let key = r.block_key(block_id);
            r.block_part(key, XrayPart);
        }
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
            if settings.chat_feedback {
                let msg = if settings.enabled {
                    "[X-Ray] Enabled"
                } else {
                    "[X-Ray] Disabled"
                };
                let _ = host.chat_line(Text::literal(msg));
            }
        }

        let in_world = host.local_player().is_some();
        let needs_refresh = if let Ok(mut guard) = state().lock() {
            let prev = guard.settings;
            let was_synced = guard.world_synced;
            guard.settings = settings;
            guard.world_synced = in_world;

            if !in_world {
                false
            } else if !was_synced {
                settings.enabled
            } else {
                prev.visibility_changed(settings)
            }
        } else {
            false
        };

        if needs_refresh {
            host.refresh_render_visibility();
        }
    }

    fn client_disconnecting(&self, _: &dyn ClientHost, _: &mut ClientDisconnectingEvent) {
        clear_world_sync();
    }

    fn client_level_unload(&self, _: &mut dyn ClientHost, _: &mut ClientLevelUnloadEvent<'_>) {
        clear_world_sync();
    }
}
