//! Live keybind state & human-readable key formatting synced from Horizon's `settings.mods`.

pub const MOD_SHIFT: u32 = 1;
pub const MOD_CONTROL: u32 = 2;
pub const MOD_ALT: u32 = 4;

pub const KEY_MENU: &str = "menu";
pub const KEY_FREECAM: &str = "freecam_toggle";
pub const KEY_AUTOFISH: &str = "autofish_toggle";
pub const KEY_XRAY: &str = "xray_toggle";
pub const KEY_BRIDGING: &str = "bridging_toggle";
pub const KEY_GAMMA: &str = "gamma_toggle";
pub const KEY_NOFOG: &str = "nofog_toggle";
pub const KEY_ESP: &str = "esp_toggle";
pub const KEY_ELYTRA: &str = "elytra_toggle";
pub const KEY_NEWCHUNKS: &str = "newchunks_toggle";
pub const KEY_BOATFLY: &str = "boatfly_toggle";
pub const KEY_TIMER: &str = "timer_toggle";
pub const KEY_SCAFFOLD: &str = "scaffold_toggle";
pub const KEY_BLOCK_ESP: &str = "block_esp_toggle";
pub const KEY_WAYPOINTS: &str = "waypoints_toggle";
pub const KEY_WAYPOINT_ADD: &str = "waypoint_add";
pub const KEY_SAFE_MODE: &str = "safe_mode_toggle";
pub const KEY_ZOOM: &str = "zoom";
pub const KEY_AUTOCLICKER: &str = "autoclicker_toggle";
pub const KEY_MOB_ESP: &str = "mob_esp_toggle";
pub const KEY_CHUNK_BORDERS: &str = "chunk_borders_toggle";

pub const DEFAULT_KEY_MENU: &str = "key.keyboard.right.shift";
pub const DEFAULT_KEY_FREECAM: &str = "key.keyboard.left.super";
pub const DEFAULT_KEY_AUTOFISH: &str = "key.keyboard.k";
pub const DEFAULT_KEY_XRAY: &str = "key.keyboard.x";
pub const DEFAULT_KEY_BRIDGING: &str = "key.keyboard.b";
pub const DEFAULT_KEY_GAMMA: &str = "key.keyboard.unknown";      // "key.keyboard.g";
pub const DEFAULT_KEY_NOFOG: &str = "key.keyboard.unknown";      //"key.keyboard.n";
pub const DEFAULT_KEY_ESP: &str = "key.keyboard.unknown";        //"key.keyboard.j";
pub const DEFAULT_KEY_ELYTRA: &str = "key.keyboard.y";
pub const DEFAULT_KEY_NEWCHUNKS: &str = "key.keyboard.unknown";  //"key.keyboard.h";
pub const DEFAULT_KEY_BOATFLY: &str = "key.keyboard.v";
pub const DEFAULT_KEY_TIMER: &str = "key.keyboard.z";
pub const DEFAULT_KEY_SCAFFOLD: &str = "key.keyboard.unknown";   // "key.keyboard.o";
pub const DEFAULT_KEY_BLOCK_ESP: &str = "key.keyboard.unknown";  //"key.keyboard.r";
pub const DEFAULT_KEY_WAYPOINTS: &str = "key.keyboard.unknown";  //"key.keyboard.m";
pub const DEFAULT_KEY_WAYPOINT_ADD: &str = "key.keyboard.p";
pub const DEFAULT_KEY_SAFE_MODE: &str = "key.keyboard.unknown";
pub const DEFAULT_KEY_ZOOM: &str = "key.keyboard.c";
pub const DEFAULT_KEY_AUTOCLICKER: &str = "key.keyboard.unknown";
pub const DEFAULT_KEY_MOB_ESP: &str = "key.keyboard.unknown";
pub const DEFAULT_KEY_CHUNK_BORDERS: &str = "key.keyboard.unknown";

/// All souvenir key mappings as `(mapping_id, default_key_code)` pairs.
pub const ALL_DEFAULTS: [(&str, &str); 21] = [
    (KEY_MENU, DEFAULT_KEY_MENU),
    (KEY_FREECAM, DEFAULT_KEY_FREECAM),
    (KEY_AUTOFISH, DEFAULT_KEY_AUTOFISH),
    (KEY_XRAY, DEFAULT_KEY_XRAY),
    (KEY_BRIDGING, DEFAULT_KEY_BRIDGING),
    (KEY_GAMMA, DEFAULT_KEY_GAMMA),
    (KEY_NOFOG, DEFAULT_KEY_NOFOG),
    (KEY_ESP, DEFAULT_KEY_ESP),
    (KEY_ELYTRA, DEFAULT_KEY_ELYTRA),
    (KEY_NEWCHUNKS, DEFAULT_KEY_NEWCHUNKS),
    (KEY_BOATFLY, DEFAULT_KEY_BOATFLY),
    (KEY_TIMER, DEFAULT_KEY_TIMER),
    (KEY_SCAFFOLD, DEFAULT_KEY_SCAFFOLD),
    (KEY_BLOCK_ESP, DEFAULT_KEY_BLOCK_ESP),
    (KEY_WAYPOINTS, DEFAULT_KEY_WAYPOINTS),
    (KEY_WAYPOINT_ADD, DEFAULT_KEY_WAYPOINT_ADD),
    (KEY_SAFE_MODE, DEFAULT_KEY_SAFE_MODE),
    (KEY_ZOOM, DEFAULT_KEY_ZOOM),
    (KEY_AUTOCLICKER, DEFAULT_KEY_AUTOCLICKER),
    (KEY_MOB_ESP, DEFAULT_KEY_MOB_ESP),
    (KEY_CHUNK_BORDERS, DEFAULT_KEY_CHUNK_BORDERS),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyBinding {
    pub key: String,
    pub modifiers: u32,
}

impl KeyBinding {
    pub fn new(key: impl Into<String>, modifiers: u32) -> Self {
        Self {
            key: key.into(),
            modifiers,
        }
    }

    pub fn is_unbound(&self) -> bool {
        self.key.is_empty() || self.key == "key.keyboard.unknown"
    }

    /// Compact label suitable for sidebar hotkey badges (e.g. `U`, `RShift`, `Ctrl+X`, `M4`).
    pub fn badge(&self) -> String {
        format_key_badge(&self.key, self.modifiers)
    }

    /// Full readable label suitable for info rows & footer hints (e.g. `Right Shift`, `Ctrl + U`).
    pub fn full_name(&self) -> String {
        format_key_full(&self.key, self.modifiers)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteKeybinds {
    pub menu: KeyBinding,
    pub freecam: KeyBinding,
    pub autofish: KeyBinding,
    pub xray: KeyBinding,
    pub bridging: KeyBinding,
    pub gamma: KeyBinding,
    pub nofog: KeyBinding,
    pub esp: KeyBinding,
    pub elytra: KeyBinding,
    pub newchunks: KeyBinding,
    pub boatfly: KeyBinding,
    pub timer: KeyBinding,
    pub scaffold: KeyBinding,
    pub block_esp: KeyBinding,
    pub waypoints: KeyBinding,
    pub waypoint_add: KeyBinding,
    pub safe_mode: KeyBinding,
    pub zoom: KeyBinding,
    pub autoclicker: KeyBinding,
    pub mob_esp: KeyBinding,
    pub chunk_borders: KeyBinding,
}

impl Default for SuiteKeybinds {
    fn default() -> Self {
        Self {
            menu: KeyBinding::new(DEFAULT_KEY_MENU, 0),
            freecam: KeyBinding::new(DEFAULT_KEY_FREECAM, 0),
            autofish: KeyBinding::new(DEFAULT_KEY_AUTOFISH, 0),
            xray: KeyBinding::new(DEFAULT_KEY_XRAY, 0),
            bridging: KeyBinding::new(DEFAULT_KEY_BRIDGING, 0),
            gamma: KeyBinding::new(DEFAULT_KEY_GAMMA, 0),
            nofog: KeyBinding::new(DEFAULT_KEY_NOFOG, 0),
            esp: KeyBinding::new(DEFAULT_KEY_ESP, 0),
            elytra: KeyBinding::new(DEFAULT_KEY_ELYTRA, 0),
            newchunks: KeyBinding::new(DEFAULT_KEY_NEWCHUNKS, 0),
            boatfly: KeyBinding::new(DEFAULT_KEY_BOATFLY, 0),
            timer: KeyBinding::new(DEFAULT_KEY_TIMER, 0),
            scaffold: KeyBinding::new(DEFAULT_KEY_SCAFFOLD, 0),
            block_esp: KeyBinding::new(DEFAULT_KEY_BLOCK_ESP, 0),
            waypoints: KeyBinding::new(DEFAULT_KEY_WAYPOINTS, 0),
            waypoint_add: KeyBinding::new(DEFAULT_KEY_WAYPOINT_ADD, 0),
            safe_mode: KeyBinding::new(DEFAULT_KEY_SAFE_MODE, 0),
            zoom: KeyBinding::new(DEFAULT_KEY_ZOOM, 0),
            autoclicker: KeyBinding::new(DEFAULT_KEY_AUTOCLICKER, 0),
            mob_esp: KeyBinding::new(DEFAULT_KEY_MOB_ESP, 0),
            chunk_borders: KeyBinding::new(DEFAULT_KEY_CHUNK_BORDERS, 0),
        }
    }
}

impl SuiteKeybinds {
    pub fn set(&mut self, id: &str, key: String, modifiers: u32) {
        let target = match id {
            KEY_MENU => &mut self.menu,
            KEY_FREECAM => &mut self.freecam,
            KEY_AUTOFISH => &mut self.autofish,
            KEY_XRAY => &mut self.xray,
            KEY_BRIDGING => &mut self.bridging,
            KEY_GAMMA => &mut self.gamma,
            KEY_NOFOG => &mut self.nofog,
            KEY_ESP => &mut self.esp,
            KEY_ELYTRA => &mut self.elytra,
            KEY_NEWCHUNKS => &mut self.newchunks,
            KEY_BOATFLY => &mut self.boatfly,
            KEY_TIMER => &mut self.timer,
            KEY_SCAFFOLD => &mut self.scaffold,
            KEY_BLOCK_ESP => &mut self.block_esp,
            KEY_WAYPOINTS => &mut self.waypoints,
            KEY_WAYPOINT_ADD => &mut self.waypoint_add,
            KEY_SAFE_MODE => &mut self.safe_mode,
            KEY_ZOOM => &mut self.zoom,
            KEY_AUTOCLICKER => &mut self.autoclicker,
            KEY_MOB_ESP => &mut self.mob_esp,
            KEY_CHUNK_BORDERS => &mut self.chunk_borders,
            _ => return,
        };
        target.key = key;
        target.modifiers = modifiers;
    }

    pub fn matches_menu_key(&self, key: &str) -> bool {
        !self.menu.is_unbound() && self.menu.key == key
    }

    pub fn matches_zoom_key(&self, key: &str) -> bool {
        !self.zoom.is_unbound() && self.zoom.key == key
    }
}

/// Formats a Horizon/Minecraft key id + modifier bitmask into a compact sidebar badge.
pub fn format_key_badge(key: &str, modifiers: u32) -> String {
    if key.is_empty() || key == "key.keyboard.unknown" {
        return "---".to_owned();
    }
    let base = compact_base_name(key);
    let mut prefix = String::new();
    if modifiers & MOD_CONTROL != 0 {
        prefix.push_str("C+");
    }
    if modifiers & MOD_ALT != 0 {
        prefix.push_str("A+");
    }
    if modifiers & MOD_SHIFT != 0 {
        prefix.push_str("S+");
    }
    if prefix.is_empty() {
        base
    } else {
        format!("{prefix}{base}")
    }
}

/// Formats a Horizon/Minecraft key id + modifier bitmask into a human-readable key name.
pub fn format_key_full(key: &str, modifiers: u32) -> String {
    if key.is_empty() || key == "key.keyboard.unknown" {
        return "Unbound".to_owned();
    }
    let mut parts: Vec<String> = Vec::new();
    if modifiers & MOD_CONTROL != 0 {
        parts.push("Ctrl".to_owned());
    }
    if modifiers & MOD_ALT != 0 {
        parts.push("Alt".to_owned());
    }
    if modifiers & MOD_SHIFT != 0 {
        parts.push("Shift".to_owned());
    }
    parts.push(full_base_name(key));
    parts.join(" + ")
}

fn compact_base_name(key: &str) -> String {
    if let Some(mouse) = key.strip_prefix("key.mouse.") {
        return match mouse {
            "left" => "LMB".to_owned(),
            "right" => "RMB".to_owned(),
            "middle" => "MMB".to_owned(),
            other => format!("M{}", other.to_ascii_uppercase()),
        };
    }
    let k = key.strip_prefix("key.keyboard.").unwrap_or(key);
    match k {
        "right.shift" => "RShift".to_owned(),
        "left.shift" => "LShift".to_owned(),
        "right.control" => "RCtrl".to_owned(),
        "left.control" => "LCtrl".to_owned(),
        "right.alt" => "RAlt".to_owned(),
        "left.alt" => "LAlt".to_owned(),
        "right.win" | "right.super" => "RSuper".to_owned(),
        "left.win" | "left.super" => "LSuper".to_owned(),
        "space" => "Space".to_owned(),
        "tab" => "Tab".to_owned(),
        "enter" => "Enter".to_owned(),
        "escape" => "Esc".to_owned(),
        "backspace" => "Bksp".to_owned(),
        "delete" => "Del".to_owned(),
        "insert" => "Ins".to_owned(),
        "home" => "Home".to_owned(),
        "end" => "End".to_owned(),
        "page.up" => "PgUp".to_owned(),
        "page.down" => "PgDn".to_owned(),
        "caps.lock" => "Caps".to_owned(),
        "scroll.lock" => "ScrLk".to_owned(),
        "num.lock" => "NumLk".to_owned(),
        "print.screen" => "PrtSc".to_owned(),
        "pause" => "Pause".to_owned(),
        "up" => "Up".to_owned(),
        "down" => "Down".to_owned(),
        "left" => "Left".to_owned(),
        "right" => "Right".to_owned(),
        "minus" => "-".to_owned(),
        "equal" => "=".to_owned(),
        "left.bracket" => "[".to_owned(),
        "right.bracket" => "]".to_owned(),
        "backslash" => "\\".to_owned(),
        "semicolon" => ";".to_owned(),
        "apostrophe" => "'".to_owned(),
        "grave.accent" => "`".to_owned(),
        "comma" => ",".to_owned(),
        "period" => ".".to_owned(),
        "slash" => "/".to_owned(),
        other => {
            if let Some(kp) = other.strip_prefix("keypad.") {
                return format!("KP{}", kp.to_ascii_uppercase());
            }
            if other.len() == 1
                || (other.starts_with('f') && other[1..].chars().all(|c| c.is_ascii_digit()))
            {
                other.to_ascii_uppercase()
            } else {
                title_case_dotted(other)
            }
        }
    }
}

fn full_base_name(key: &str) -> String {
    if let Some(mouse) = key.strip_prefix("key.mouse.") {
        return match mouse {
            "left" => "Left Click".to_owned(),
            "right" => "Right Click".to_owned(),
            "middle" => "Middle Click".to_owned(),
            other => format!("Mouse {}", other.to_ascii_uppercase()),
        };
    }
    let k = key.strip_prefix("key.keyboard.").unwrap_or(key);
    match k {
        "right.shift" => "Right Shift".to_owned(),
        "left.shift" => "Left Shift".to_owned(),
        "right.control" => "Right Ctrl".to_owned(),
        "left.control" => "Left Ctrl".to_owned(),
        "right.alt" => "Right Alt".to_owned(),
        "left.alt" => "Left Alt".to_owned(),
        "grave.accent" => "Grave (`)".to_owned(),
        "left.bracket" => "[".to_owned(),
        "right.bracket" => "]".to_owned(),
        "minus" => "-".to_owned(),
        "equal" => "=".to_owned(),
        "semicolon" => ";".to_owned(),
        "apostrophe" => "'".to_owned(),
        "comma" => ",".to_owned(),
        "period" => ".".to_owned(),
        "slash" => "/".to_owned(),
        "backslash" => "\\".to_owned(),
        other => {
            if other.len() == 1
                || (other.starts_with('f') && other[1..].chars().all(|c| c.is_ascii_digit()))
            {
                other.to_ascii_uppercase()
            } else {
                title_case_dotted(other)
            }
        }
    }
}

fn title_case_dotted(s: &str) -> String {
    s.split('.')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_letters_function_keys_mouse_modifiers_and_unbound() {
        assert_eq!(format_key_badge("key.keyboard.u", 0), "U");
        assert_eq!(format_key_badge("key.keyboard.f6", 0), "F6");
        assert_eq!(format_key_badge("key.keyboard.right.shift", 0), "RShift");
        assert_eq!(format_key_full("key.keyboard.right.shift", 0), "Right Shift");
        assert_eq!(
            format_key_badge("key.keyboard.x", MOD_CONTROL | MOD_SHIFT),
            "C+S+X"
        );
        assert_eq!(
            format_key_full("key.keyboard.x", MOD_CONTROL | MOD_SHIFT),
            "Ctrl + Shift + X"
        );
        assert_eq!(format_key_badge("key.mouse.4", 0), "M4");
        assert_eq!(format_key_full("key.mouse.4", 0), "Mouse 4");
        assert_eq!(format_key_badge("key.keyboard.unknown", 0), "---");
        assert_eq!(format_key_full("key.keyboard.unknown", 0), "Unbound");
    }

    #[test]
    fn suite_keybinds_updates_and_matches_rebound_menu_key() {
        let mut kb = SuiteKeybinds::default();
        assert!(kb.matches_menu_key("key.keyboard.right.shift"));
        assert!(!kb.matches_menu_key("key.keyboard.f8"));

        kb.set(KEY_MENU, "key.keyboard.f8".to_owned(), 0);
        kb.set(KEY_BOATFLY, "key.keyboard.z".to_owned(), MOD_ALT);
        assert!(kb.matches_menu_key("key.keyboard.f8"));
        assert!(!kb.matches_menu_key("key.keyboard.right.shift"));
        assert_eq!(kb.menu.full_name(), "F8");
        assert_eq!(kb.boatfly.badge(), "A+Z");
    }
}
