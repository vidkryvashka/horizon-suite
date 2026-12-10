//! Persistent configuration for Horizon Suite, stored as `config/horizon_suite.toml`
//! inside the Horizon game folder via `ConfigHost::config_files`.

use crate::autofish;
use crate::freecam;
use crate::render::{EspSettings, GammaSettings, NoFogSettings};
use crate::xray;

/// Relative path inside the game's `config/` directory (`<game_folder>/config/horizon_suite.toml`).
pub const CONFIG_FILE_NAME: &str = "horizon_suite.toml";

#[derive(Clone, Debug, PartialEq)]
pub struct SuiteConfig {
    pub chat_feedback: bool,
    pub freecam: freecam::Settings,
    pub autofish: autofish::Settings,
    pub xray: xray::Settings,
    pub bridging_enabled: bool,
    pub gamma: GammaSettings,
    pub nofog: NoFogSettings,
    pub esp: EspSettings,
}

impl Default for SuiteConfig {
    fn default() -> Self {
        Self {
            chat_feedback: true,
            freecam: freecam::Settings::new(true, freecam::DEFAULT_SPEED),
            autofish: autofish::Settings::default(),
            xray: xray::Settings::default(),
            bridging_enabled: true,
            gamma: GammaSettings::default(),
            nofog: NoFogSettings::default(),
            esp: EspSettings::default(),
        }
    }
}

impl SuiteConfig {
    /// Serializes the full suite configuration to a clean, human-editable TOML document.
    pub fn to_toml(&self) -> String {
        let mut out = String::with_capacity(1400);
        out.push_str("# Horizon Suite configuration\n");
        out.push_str("# Saved automatically in <game_folder>/config/horizon_suite.toml\n\n");

        out.push_str("[general]\n");
        out.push_str(&format!("chat_feedback = {}\n\n", self.chat_feedback));

        out.push_str("[freecam]\n");
        out.push_str(&format!("noclip = {}\n", self.freecam.noclip));
        out.push_str(&format!("speed = {:.2}\n\n", self.freecam.speed));

        out.push_str("[autofish]\n");
        out.push_str(&format!("enabled = {}\n", self.autofish.enabled));
        out.push_str(&format!("recast = {}\n", self.autofish.recast));
        out.push_str(&format!("reel_delay = {}\n", self.autofish.reel_delay));
        out.push_str(&format!(
            "recast_delay = {}\n",
            self.autofish.recast_delay
        ));
        out.push_str(&format!("protect_rod = {}\n", self.autofish.protect_rod));
        out.push_str(&format!(
            "min_durability = {}\n",
            self.autofish.min_durability
        ));
        out.push_str(&format!(
            "detect_motion = {}\n\n",
            self.autofish.detect_motion
        ));

        out.push_str("[xray]\n");
        out.push_str(&format!("enabled = {}\n", self.xray.enabled));
        out.push_str(&format!(
            "valuable_ores = {}\n",
            self.xray.show_valuable_ores
        ));
        out.push_str(&format!("common_ores = {}\n", self.xray.show_common_ores));
        out.push_str(&format!("spawners = {}\n", self.xray.show_spawners));
        out.push_str(&format!("containers = {}\n", self.xray.show_containers));
        out.push_str(&format!("portals = {}\n", self.xray.show_portals));
        out.push_str(&format!("fluids = {}\n", self.xray.show_fluids));
        out.push_str(&format!("redstone = {}\n", self.xray.show_redstone));
        out.push_str(&format!("structures = {}\n\n", self.xray.show_structures));

        out.push_str("[bridging]\n");
        out.push_str(&format!("enabled = {}\n\n", self.bridging_enabled));

        out.push_str("[gamma]\n");
        out.push_str(&format!("enabled = {}\n", self.gamma.enabled));
        out.push_str(&format!("fullbright = {}\n", self.gamma.fullbright));
        out.push_str(&format!("level = {:.2}\n\n", self.gamma.level));

        out.push_str("[nofog]\n");
        out.push_str(&format!("enabled = {}\n", self.nofog.enabled));
        out.push_str(&format!("atmospheric = {}\n", self.nofog.atmospheric));
        out.push_str(&format!("water = {}\n", self.nofog.water));
        out.push_str(&format!("lava = {}\n", self.nofog.lava));
        out.push_str(&format!("powder_snow = {}\n\n", self.nofog.powder_snow));

        out.push_str("[esp]\n");
        out.push_str(&format!("enabled = {}\n", self.esp.enabled));
        out.push_str(&format!("box = {}\n", self.esp.show_box));
        out.push_str(&format!("fill = {}\n", self.esp.show_fill));
        out.push_str(&format!("tracers = {}\n", self.esp.show_tracers));
        out.push_str(&format!("through_walls = {}\n", self.esp.through_walls));
        out.push_str(&format!("nametags = {}\n", self.esp.force_nametags));
        out.push_str(&format!("show_self = {}\n", self.esp.show_self));
        out.push_str(&format!("range = {:.1}\n", self.esp.range));
        out.push_str(&format!("line_width = {:.2}\n", self.esp.line_width));
        out.push_str(&format!("fill_alpha = {:.2}\n", self.esp.fill_alpha));
        out.push_str(&format!("color = \"#{:06X}\"\n", self.esp.color & 0x00FF_FFFF));
        out.push_str(&format!(
            "sneak_color = \"#{:06X}\"\n",
            self.esp.sneak_color & 0x00FF_FFFF
        ));
        out
    }

    /// Parses a TOML configuration document, falling back to defaults for missing or invalid keys.
    pub fn from_toml(input: &str) -> Self {
        let mut cfg = Self::default();
        let mut section = String::new();

        for raw_line in input.lines() {
            let line = strip_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }
            if let Some(inner) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                section = inner.trim().to_ascii_lowercase();
                continue;
            }
            let Some((raw_key, raw_val)) = line.split_once('=') else {
                continue;
            };
            let key = raw_key.trim().to_ascii_lowercase();
            let val = raw_val.trim();

            match (section.as_str(), key.as_str()) {
                ("general", "chat_feedback") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.chat_feedback = b;
                    }
                }
                ("freecam", "noclip") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.freecam.noclip = b;
                    }
                }
                ("freecam", "speed") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.freecam.speed = v.clamp(freecam::MIN_SPEED, freecam::MAX_SPEED);
                    }
                }
                ("autofish", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autofish.enabled = b;
                    }
                }
                ("autofish", "recast") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autofish.recast = b;
                    }
                }
                ("autofish", "reel_delay") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.autofish.reel_delay = autofish::Settings::clamp_ticks(v, autofish::MIN_REEL_DELAY, autofish::MAX_REEL_DELAY, autofish::DEFAULT_REEL_DELAY);
                    }
                }
                ("autofish", "recast_delay") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.autofish.recast_delay = autofish::Settings::clamp_ticks(v, autofish::MIN_RECAST_DELAY, autofish::MAX_RECAST_DELAY, autofish::DEFAULT_RECAST_DELAY);
                    }
                }
                ("autofish", "protect_rod") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autofish.protect_rod = b;
                    }
                }
                ("autofish", "min_durability") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.autofish.min_durability = autofish::Settings::clamp_ticks(v, autofish::MIN_DURABILITY_LIMIT, autofish::MAX_DURABILITY_LIMIT, autofish::DEFAULT_MIN_DURABILITY);
                    }
                }
                ("autofish", "detect_motion") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.autofish.detect_motion = b;
                    }
                }
                ("xray", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.enabled = b;
                    }
                }
                ("xray", "valuable_ores") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_valuable_ores = b;
                    }
                }
                ("xray", "common_ores") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_common_ores = b;
                    }
                }
                ("xray", "spawners") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_spawners = b;
                    }
                }
                ("xray", "containers") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_containers = b;
                    }
                }
                ("xray", "portals") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_portals = b;
                    }
                }
                ("xray", "fluids") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_fluids = b;
                    }
                }
                ("xray", "redstone") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_redstone = b;
                    }
                }
                ("xray", "structures") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.xray.show_structures = b;
                    }
                }
                ("bridging", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.bridging_enabled = b;
                    }
                }
                ("gamma", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.gamma.enabled = b;
                    }
                }
                ("gamma", "fullbright") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.gamma.fullbright = b;
                    }
                }
                ("gamma", "level") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.gamma.level = GammaSettings::clamp_level(v);
                    }
                }
                ("nofog", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.nofog.enabled = b;
                    }
                }
                ("nofog", "atmospheric") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.nofog.atmospheric = b;
                    }
                }
                ("nofog", "water") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.nofog.water = b;
                    }
                }
                ("nofog", "lava") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.nofog.lava = b;
                    }
                }
                ("nofog", "powder_snow") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.nofog.powder_snow = b;
                    }
                }
                ("esp", "enabled") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.enabled = b;
                    }
                }
                ("esp", "box") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.show_box = b;
                    }
                }
                ("esp", "fill") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.show_fill = b;
                    }
                }
                ("esp", "tracers") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.show_tracers = b;
                    }
                }
                ("esp", "through_walls") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.through_walls = b;
                    }
                }
                ("esp", "nametags") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.force_nametags = b;
                    }
                }
                ("esp", "show_self") => {
                    if let Some(b) = parse_bool(val) {
                        cfg.esp.show_self = b;
                    }
                }
                ("esp", "range") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.esp.range = EspSettings::clamp_range(v);
                    }
                }
                ("esp", "line_width") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.esp.line_width = EspSettings::clamp_line_width(v);
                    }
                }
                ("esp", "fill_alpha") => {
                    if let Some(v) = parse_f64(val) {
                        cfg.esp.fill_alpha = EspSettings::clamp_fill_alpha(v);
                    }
                }
                ("esp", "color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.esp.color = c;
                    }
                }
                ("esp", "sneak_color") => {
                    if let Some(c) = parse_color(val) {
                        cfg.esp.sneak_color = c;
                    }
                }
                _ => {}
            }
        }

        cfg.autofish.chat_feedback = cfg.chat_feedback;
        cfg
    }
}

fn strip_comment(line: &str) -> &str {
    let mut in_quotes = false;
    for (idx, ch) in line.char_indices() {
        match ch {
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn parse_f64(raw: &str) -> Option<f64> {
    raw.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

fn parse_color(raw: &str) -> Option<u32> {
    let unquoted = raw.trim().trim_matches('"').trim_matches('\'');
    let hex = unquoted
        .strip_prefix('#')
        .or_else(|| unquoted.strip_prefix("0x"))
        .or_else(|| unquoted.strip_prefix("0X"))
        .unwrap_or(unquoted);
    if hex.len() == 6 || hex.len() == 8 {
        u32::from_str_radix(hex, 16)
            .ok()
            .map(|c| c & 0x00FF_FFFF)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_all_suite_settings_through_toml() {
        let mut cfg = SuiteConfig::default();
        cfg.chat_feedback = false;
        cfg.freecam.noclip = false;
        cfg.freecam.speed = 2.25;
        cfg.autofish.enabled = false;
        cfg.autofish.recast = false;
        cfg.autofish.reel_delay = 9;
        cfg.autofish.recast_delay = 22;
        cfg.autofish.protect_rod = false;
        cfg.autofish.min_durability = 11;
        cfg.autofish.detect_motion = false;
        cfg.autofish.chat_feedback = false;
        cfg.xray.enabled = true;
        cfg.xray.show_valuable_ores = false;
        cfg.xray.show_fluids = true;
        cfg.bridging_enabled = false;
        cfg.gamma.enabled = true;
        cfg.gamma.fullbright = false;
        cfg.gamma.level = 7.5;
        cfg.nofog.enabled = true;
        cfg.nofog.water = false;
        cfg.esp.enabled = true;
        cfg.esp.show_tracers = true;
        cfg.esp.through_walls = false;
        cfg.esp.range = 200.0;
        cfg.esp.line_width = 3.5;
        cfg.esp.fill_alpha = 0.45;
        cfg.esp.color = 0x0038_BDF8;
        cfg.esp.sneak_color = 0x00AA_55FF;

        let serialized = cfg.to_toml();
        assert!(!serialized.contains("[xray]\nfullbright"));
        let parsed = SuiteConfig::from_toml(&serialized);
        assert_eq!(parsed, cfg);
    }

    #[test]
    fn clamps_out_of_range_and_ignores_legacy_or_garbage_lines() {
        let input = r##"
            # Legacy and malformed entries should not break parsing
            [xray]
            enabled = true
            fullbright = true
            unknown_key = 123

            [gamma]
            enabled = true
            level = 999.0

            [esp]
            range = -50
            color = "#12AB34" # inline comment after quoted hex color
            sneak_color = "not_a_color"
        "##;
        let parsed = SuiteConfig::from_toml(input);
        assert!(parsed.xray.enabled);
        assert!(parsed.gamma.enabled);
        assert_eq!(parsed.gamma.level, 15.0);
        assert_eq!(parsed.esp.range, 16.0);
        assert_eq!(parsed.esp.color, 0x0012_AB34);
        assert_eq!(parsed.esp.sneak_color, crate::render::ESP_DEFAULT_SNEAK_COLOR);
    }
}
