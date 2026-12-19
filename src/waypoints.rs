//! Waypoints system with 3D world markers, Nether/Overworld coordinate sync,
//! TOML persistence (`config/souvenir/waypoints.toml`), rolling TOML backup
//! (`config/souvenir/waypoints-backup.toml`), human-readable coordinate ledger
//! (`config/souvenir/coords-backup.txt`), and timestamped snapshots under
//! `config/souvenir/backups/`.

use std::time::{SystemTime, UNIX_EPOCH};

/// Primary waypoint database inside `<game_folder>/config/`.
pub const WAYPOINTS_FILE: &str = "souvenir/waypoints.toml";
/// Rolling TOML backup written automatically before destructive edits and on backup.
pub const WAYPOINTS_BACKUP_FILE: &str = "souvenir/waypoints-backup.toml";
/// Human-readable coordinate backup ledger inside `<game_folder>/config/`.
pub const COORDS_BACKUP_FILE: &str = "souvenir/coords-backup.txt";
/// Subfolder for timestamped manual snapshots (`config/souvenir/backups/`).
pub const BACKUPS_DIR: &str = "souvenir/backups";

pub const DIM_OVERWORLD: &str = "minecraft:overworld";
pub const DIM_NETHER: &str = "minecraft:the_nether";
pub const DIM_END: &str = "minecraft:the_end";

pub const DEFAULT_MAX_DISTANCE: f64 = 0.0;
pub const MIN_MAX_DISTANCE: f64 = 0.0;
pub const MAX_MAX_DISTANCE: f64 = 10_000.0;

pub const DEFAULT_LINE_WIDTH: f32 = 2.0;
pub const MIN_LINE_WIDTH: f32 = 1.0;
pub const MAX_LINE_WIDTH: f32 = 5.0;

pub const DEFAULT_COLOR: u32 = 0x0000_F5FF; // Cyan
pub const DEATH_COLOR: u32 = 0x00FF_5555; // Red

pub const MAX_WAYPOINT_NAME_LEN: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaypointSettings {
    pub enabled: bool,
    pub show_labels: bool,
    pub show_coords: bool,
    pub show_beacon: bool,
    pub show_box: bool,
    pub show_tracers: bool,
    pub through_walls: bool,
    pub current_world_only: bool,
    pub nether_sync: bool,
    pub auto_death: bool,
    pub max_distance: f64,
    pub line_width: f32,
    pub default_color: u32,
}

impl Default for WaypointSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            show_labels: true,
            show_coords: true,
            show_beacon: true,
            show_box: true,
            show_tracers: false,
            through_walls: true,
            current_world_only: true,
            nether_sync: true,
            auto_death: true,
            max_distance: DEFAULT_MAX_DISTANCE,
            line_width: DEFAULT_LINE_WIDTH,
            default_color: DEFAULT_COLOR,
        }
    }
}

impl WaypointSettings {
    pub fn clamped(mut self) -> Self {
        self.max_distance = if self.max_distance.is_finite() {
            self.max_distance.clamp(MIN_MAX_DISTANCE, MAX_MAX_DISTANCE)
        } else {
            DEFAULT_MAX_DISTANCE
        };
        self.line_width = if self.line_width.is_finite() {
            self.line_width.clamp(MIN_LINE_WIDTH, MAX_LINE_WIDTH)
        } else {
            DEFAULT_LINE_WIDTH
        };
        self.default_color &= 0x00FF_FFFF;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waypoint {
    pub id: u64,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub dimension: String,
    pub world: String,
    pub color: u32,
    pub visible: bool,
    pub created_unix: u64,
}

impl Waypoint {
    pub fn dim_short_tag(dim: &str) -> &'static str {
        match dim {
            DIM_OVERWORLD => "OW",
            DIM_NETHER => "N",
            DIM_END => "End",
            _ => "Dim",
        }
    }

    pub fn dim_display_name(dim: &str) -> &str {
        match dim {
            DIM_OVERWORLD => "Overworld",
            DIM_NETHER => "Nether",
            DIM_END => "The End",
            other => other.strip_prefix("minecraft:").unwrap_or(other),
        }
    }

    fn dedup_key(&self) -> (&str, &str, &str, i32, i32, i32) {
        (
            self.world.as_str(),
            self.dimension.as_str(),
            self.name.as_str(),
            self.x,
            self.y,
            self.z,
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedWaypoint {
    pub id: u64,
    pub name: String,
    pub world_pos: [f64; 3],
    pub coords: [i32; 3],
    pub color: u32,
    pub dist: f64,
    pub dim_tag: &'static str,
    pub cross_dim_tag: Option<&'static str>,
}

/// Compact row snapshot passed into the in-game config panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelWaypointEntry {
    pub id: u64,
    pub name: String,
    pub dim_tag: &'static str,
    pub coords: String,
    pub dist: String,
    pub color: u32,
    pub visible: bool,
}

#[derive(Clone, Debug)]
pub struct WaypointStore {
    waypoints: Vec<Waypoint>,
    next_id: u64,
    current_world: String,
    current_dimension: String,
}

impl Default for WaypointStore {
    fn default() -> Self {
        Self {
            waypoints: Vec::new(),
            next_id: 1,
            current_world: "global".to_owned(),
            current_dimension: DIM_OVERWORLD.to_owned(),
        }
    }
}

impl WaypointStore {
    #[cfg(test)]
    pub fn waypoints(&self) -> &[Waypoint] {
        &self.waypoints
    }

    pub fn len(&self) -> usize {
        self.waypoints.len()
    }

    pub fn current_world(&self) -> &str {
        &self.current_world
    }

    pub fn current_dimension(&self) -> &str {
        &self.current_dimension
    }

    pub fn set_world(&mut self, world: String) {
        let cleaned = sanitize_world_key(&world);
        if !cleaned.is_empty() {
            self.current_world = cleaned;
        }
    }

    pub fn set_dimension(&mut self, dim: &str) {
        if !dim.is_empty() && self.current_dimension != dim {
            self.current_dimension = dim.to_owned();
        }
    }

    pub fn replace_all(&mut self, mut list: Vec<Waypoint>) {
        let mut next = 1u64;
        for wp in &mut list {
            wp.id = next;
            wp.color &= 0x00FF_FFFF;
            next += 1;
        }
        self.waypoints = list;
        self.next_id = next;
    }

    pub fn add(
        &mut self,
        name: Option<&str>,
        pos: [i32; 3],
        color: u32,
        now_unix: u64,
    ) -> Waypoint {
        let trimmed = name.map(str::trim).unwrap_or("");
        let final_name = if trimmed.is_empty() {
            self.next_auto_name()
        } else {
            truncate_name(trimmed)
        };
        let wp = Waypoint {
            id: self.next_id,
            name: final_name,
            x: pos[0],
            y: pos[1],
            z: pos[2],
            dimension: self.current_dimension.clone(),
            world: self.current_world.clone(),
            color: color & 0x00FF_FFFF,
            visible: true,
            created_unix: now_unix,
        };
        self.next_id += 1;
        self.waypoints.push(wp.clone());
        wp
    }

    /// Records a `Death` waypoint at `pos`, replacing any previous `Death` waypoint in the same
    /// world & dimension at nearly the same location so respawning doesn't duplicate it.
    pub fn add_death(&mut self, pos: [i32; 3], now_unix: u64) -> Waypoint {
        if let Some(existing) = self.waypoints.iter_mut().rev().find(|w| {
            w.world == self.current_world
                && w.dimension == self.current_dimension
                && w.name == "Death"
        }) {
            existing.x = pos[0];
            existing.y = pos[1];
            existing.z = pos[2];
            existing.visible = true;
            existing.color = DEATH_COLOR;
            existing.created_unix = now_unix;
            return existing.clone();
        }
        self.add(Some("Death"), pos, DEATH_COLOR, now_unix)
    }

    pub fn toggle_visible(&mut self, id: u64) -> Option<bool> {
        let wp = self.waypoints.iter_mut().find(|w| w.id == id)?;
        wp.visible = !wp.visible;
        Some(wp.visible)
    }

    pub fn toggle_by_name(&mut self, name: &str) -> Option<(String, bool)> {
        let needle = name.trim();
        if needle.is_empty() {
            return None;
        }
        // Prefer active world match first, then any world.
        let idx = self
            .waypoints
            .iter()
            .position(|w| w.world == self.current_world && w.name.eq_ignore_ascii_case(needle))
            .or_else(|| {
                self.waypoints
                    .iter()
                    .position(|w| w.name.eq_ignore_ascii_case(needle))
            })?;
        self.waypoints[idx].visible = !self.waypoints[idx].visible;
        Some((self.waypoints[idx].name.clone(), self.waypoints[idx].visible))
    }

    pub fn remove(&mut self, id: u64) -> Option<Waypoint> {
        let idx = self.waypoints.iter().position(|w| w.id == id)?;
        Some(self.waypoints.remove(idx))
    }

    pub fn remove_by_name(&mut self, name: &str) -> Option<Waypoint> {
        let needle = name.trim();
        if needle.is_empty() {
            return None;
        }
        let idx = self
            .waypoints
            .iter()
            .position(|w| w.world == self.current_world && w.name.eq_ignore_ascii_case(needle))
            .or_else(|| {
                self.waypoints
                    .iter()
                    .position(|w| w.name.eq_ignore_ascii_case(needle))
            })?;
        Some(self.waypoints.remove(idx))
    }

    /// Merges waypoints from a backup without duplicating identical entries. Returns count added.
    pub fn restore_merge(&mut self, backup: Vec<Waypoint>) -> usize {
        let mut added = 0usize;
        for mut wp in backup {
            let exists = self.waypoints.iter().any(|cur| {
                cur.dedup_key() == wp.dedup_key()
            });
            if !exists {
                wp.id = self.next_id;
                wp.color &= 0x00FF_FFFF;
                self.next_id += 1;
                self.waypoints.push(wp);
                added += 1;
            }
        }
        added
    }

    fn next_auto_name(&self) -> String {
        let mut n = self
            .waypoints
            .iter()
            .filter(|w| w.world == self.current_world)
            .count()
            + 1;
        loop {
            let candidate = format!("Waypoint #{n}");
            if !self
                .waypoints
                .iter()
                .any(|w| w.world == self.current_world && w.name == candidate)
            {
                return candidate;
            }
            n += 1;
        }
    }

    /// Returns visible waypoints resolved into the active dimension's coordinate space,
    /// sorted nearest-first.
    pub fn visible_for_render(
        &self,
        cfg: WaypointSettings,
        origin: [f64; 3],
    ) -> Vec<ResolvedWaypoint> {
        if !cfg.enabled {
            return Vec::new();
        }
        let mut out = Vec::new();
        for wp in &self.waypoints {
            if !wp.visible {
                continue;
            }
            if cfg.current_world_only && wp.world != self.current_world {
                continue;
            }
            let Some((coords, cross_tag)) =
                resolve_coords_for_dim(wp, &self.current_dimension, cfg.nether_sync)
            else {
                continue;
            };
            let world_pos = [
                f64::from(coords[0]) + 0.5,
                f64::from(coords[1]) + 0.5,
                f64::from(coords[2]) + 0.5,
            ];
            let dx = world_pos[0] - origin[0];
            let dy = world_pos[1] - origin[1];
            let dz = world_pos[2] - origin[2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            if cfg.max_distance > 0.0 && dist > cfg.max_distance {
                continue;
            }
            out.push(ResolvedWaypoint {
                id: wp.id,
                name: wp.name.clone(),
                world_pos,
                coords,
                color: wp.color & 0x00FF_FFFF,
                dist,
                dim_tag: Waypoint::dim_short_tag(&wp.dimension),
                cross_dim_tag: cross_tag,
            });
        }
        out.sort_by(|a, b| a.dist.total_cmp(&b.dist));
        out
    }

    /// Returns panel rows for all waypoints matching the world filter (including hidden ones so
    /// the user can re-enable them in the GUI), sorted with active-dimension entries first.
    pub fn panel_entries(
        &self,
        cfg: WaypointSettings,
        origin: Option<[f64; 3]>,
    ) -> Vec<PanelWaypointEntry> {
        let mut items: Vec<(&Waypoint, bool, f64)> = self
            .waypoints
            .iter()
            .filter(|w| !cfg.current_world_only || w.world == self.current_world)
            .map(|w| {
                let same_dim = w.dimension == self.current_dimension;
                let dist = if let Some(orig) = origin {
                    if let Some((coords, _)) =
                        resolve_coords_for_dim(w, &self.current_dimension, cfg.nether_sync)
                    {
                        let dx = f64::from(coords[0]) + 0.5 - orig[0];
                        let dy = f64::from(coords[1]) + 0.5 - orig[1];
                        let dz = f64::from(coords[2]) + 0.5 - orig[2];
                        (dx * dx + dy * dy + dz * dz).sqrt()
                    } else {
                        f64::INFINITY
                    }
                } else {
                    f64::INFINITY
                };
                (w, same_dim, dist)
            })
            .collect();

        items.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| a.2.total_cmp(&b.2))
                .then_with(|| a.0.id.cmp(&b.0.id))
        });

        items
            .into_iter()
            .map(|(w, _, dist)| PanelWaypointEntry {
                id: w.id,
                name: w.name.clone(),
                dim_tag: Waypoint::dim_short_tag(&w.dimension),
                coords: format!("{}, {}, {}", w.x, w.y, w.z),
                dist: if dist.is_finite() {
                    format!("{}m", dist.round() as i64)
                } else {
                    "-".to_owned()
                },
                color: w.color & 0x00FF_FFFF,
                visible: w.visible,
            })
            .collect()
    }

    /// Serializes all waypoints to a clean, human-editable TOML file.
    pub fn to_toml(&self) -> String {
        let mut out = String::with_capacity(256 + self.waypoints.len() * 140);
        out.push_str("# Souvenir waypoints database\n");
        out.push_str("# Stored in <game_folder>/config/souvenir/waypoints.toml\n");
        out.push_str("# Backed up automatically to config/souvenir/waypoints-backup.toml and coords-backup.txt\n\n");

        for wp in &self.waypoints {
            out.push_str("[[waypoint]]\n");
            out.push_str(&format!("name = \"{}\"\n", escape_toml_str(&wp.name)));
            out.push_str(&format!("x = {}\n", wp.x));
            out.push_str(&format!("y = {}\n", wp.y));
            out.push_str(&format!("z = {}\n", wp.z));
            out.push_str(&format!(
                "dimension = \"{}\"\n",
                escape_toml_str(&wp.dimension)
            ));
            out.push_str(&format!("world = \"{}\"\n", escape_toml_str(&wp.world)));
            out.push_str(&format!("color = \"#{:06X}\"\n", wp.color & 0x00FF_FFFF));
            out.push_str(&format!("visible = {}\n", wp.visible));
            out.push_str(&format!("created_unix = {}\n\n", wp.created_unix));
        }
        out
    }

    /// Parses waypoints from TOML (tolerant of partial/edited files).
    pub fn from_toml(input: &str) -> Vec<Waypoint> {
        let mut out = Vec::new();
        let mut current: Option<PartialWaypoint> = None;

        for raw_line in input.lines() {
            let line = strip_toml_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }
            if line == "[[waypoint]]" {
                if let Some(p) = current.take()
                    && let Some(wp) = p.finish((out.len() + 1) as u64)
                {
                    out.push(wp);
                }
                current = Some(PartialWaypoint::default());
                continue;
            }
            let Some(p) = current.as_mut() else {
                continue;
            };
            let Some((raw_k, raw_v)) = line.split_once('=') else {
                continue;
            };
            let key = raw_k.trim();
            let val = raw_v.trim();
            match key {
                "name" => p.name = Some(unescape_toml_str(val)),
                "x" => {
                    if let Ok(v) = val.parse::<i32>() {
                        p.x = Some(v);
                    }
                }
                "y" => {
                    if let Ok(v) = val.parse::<i32>() {
                        p.y = Some(v);
                    }
                }
                "z" => {
                    if let Ok(v) = val.parse::<i32>() {
                        p.z = Some(v);
                    }
                }
                "dimension" => p.dimension = Some(unescape_toml_str(val)),
                "world" => p.world = Some(unescape_toml_str(val)),
                "color" => {
                    if let Some(c) = parse_hex_color(val) {
                        p.color = c;
                    }
                }
                "visible" => {
                    if let Ok(v) = val.parse::<bool>() {
                        p.visible = v;
                    }
                }
                "created_unix" => {
                    if let Ok(v) = val.parse::<u64>() {
                        p.created_unix = v;
                    }
                }
                _ => {}
            }
        }

        if let Some(p) = current.take()
            && let Some(wp) = p.finish((out.len() + 1) as u64)
        {
            out.push(wp);
        }
        out
    }

    /// Generates a clean, plain-text coordinate backup ledger readable in any text editor.
    pub fn to_coords_backup_txt(&self, now_unix: u64) -> String {
        let mut out = String::with_capacity(256 + self.waypoints.len() * 120);
        out.push_str("====================================================================\n");
        out.push_str("  SOUVENIR WAYPOINTS - COORDINATE BACKUP\n");
        out.push_str(&format!(
            "  Updated: {}  |  Total: {} waypoint(s)\n",
            format_timestamp_iso(now_unix),
            self.waypoints.len()
        ));
        out.push_str("====================================================================\n\n");

        if self.waypoints.is_empty() {
            out.push_str("(No waypoints saved yet.)\n");
            return out;
        }

        // Collect unique worlds in insertion order.
        let mut worlds: Vec<&str> = Vec::new();
        for wp in &self.waypoints {
            if !worlds.contains(&wp.world.as_str()) {
                worlds.push(&wp.world);
            }
        }

        for world in worlds {
            out.push_str(&format!("[World: {world}]\n"));
            for wp in self.waypoints.iter().filter(|w| w.world == world) {
                let dim_label = Waypoint::dim_display_name(&wp.dimension);
                let vis = if wp.visible { "" } else { " [HIDDEN]" };
                let equiv = match wp.dimension.as_str() {
                    DIM_OVERWORLD => format!(
                        "  (Nether: {}, {}, {})",
                        wp.x.div_euclid(8),
                        wp.y,
                        wp.z.div_euclid(8)
                    ),
                    DIM_NETHER => format!(
                        "  (Overworld: {}, {}, {})",
                        wp.x.saturating_mul(8),
                        wp.y,
                        wp.z.saturating_mul(8)
                    ),
                    _ => String::new(),
                };
                out.push_str(&format!(
                    "  - {:<20} | {:<9} | X={:<7} Y={:<4} Z={:<7} | #{:06X}{}{}\n",
                    wp.name,
                    dim_label,
                    wp.x,
                    wp.y,
                    wp.z,
                    wp.color & 0x00FF_FFFF,
                    vis,
                    equiv,
                ));
            }
            out.push('\n');
        }
        out
    }
}

#[derive(Default)]
struct PartialWaypoint {
    name: Option<String>,
    x: Option<i32>,
    y: Option<i32>,
    z: Option<i32>,
    dimension: Option<String>,
    world: Option<String>,
    color: u32,
    visible: bool,
    created_unix: u64,
}

impl PartialWaypoint {
    fn finish(self, id: u64) -> Option<Waypoint> {
        let x = self.x?;
        let y = self.y?;
        let z = self.z?;
        let name = self
            .name
            .map(|s| truncate_name(s.trim()))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("Waypoint #{id}"));
        let dimension = self
            .dimension
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DIM_OVERWORLD.to_owned());
        let world = self
            .world
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "global".to_owned());
        let color = if self.color == 0 {
            DEFAULT_COLOR
        } else {
            self.color & 0x00FF_FFFF
        };
        Some(Waypoint {
            id,
            name,
            x,
            y,
            z,
            dimension,
            world,
            color,
            visible: self.visible,
            created_unix: self.created_unix,
        })
    }
}

fn resolve_coords_for_dim(
    wp: &Waypoint,
    active_dim: &str,
    nether_sync: bool,
) -> Option<([i32; 3], Option<&'static str>)> {
    if wp.dimension == active_dim {
        return Some(([wp.x, wp.y, wp.z], None));
    }
    if !nether_sync {
        return None;
    }
    match (wp.dimension.as_str(), active_dim) {
        (DIM_OVERWORLD, DIM_NETHER) => Some((
            [wp.x.div_euclid(8), wp.y, wp.z.div_euclid(8)],
            Some("OW->N"),
        )),
        (DIM_NETHER, DIM_OVERWORLD) => Some((
            [wp.x.saturating_mul(8), wp.y, wp.z.saturating_mul(8)],
            Some("N->OW"),
        )),
        _ => None,
    }
}

/// Client-side chat commands parsed from `.wp ...` or `.waypoint ...`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WpCommand {
    Add {
        name: Option<String>,
        coords: Option<[i32; 3]>,
    },
    Remove(String),
    Toggle(String),
    List,
    Backup,
    Restore,
    Help,
}

/// Parses `.wp` / `.waypoint` client chat commands. Returns `None` for normal chat messages.
pub fn parse_chat_command(input: &str) -> Option<Result<WpCommand, String>> {
    let trimmed = input.trim();
    let rest = if let Some(r) = trimmed.strip_prefix(".wp") {
        if !r.is_empty() && !r.starts_with(char::is_whitespace) {
            return None;
        }
        r.trim()
    } else if let Some(r) = trimmed.strip_prefix(".waypoint") {
        if !r.is_empty() && !r.starts_with(char::is_whitespace) {
            return None;
        }
        r.trim()
    } else {
        return None;
    };

    if rest.is_empty() {
        return Some(Ok(WpCommand::Help));
    }

    let mut parts = rest.split_whitespace();
    let sub = parts.next().unwrap_or("").to_ascii_lowercase();
    let remainder: Vec<&str> = parts.collect();

    match sub.as_str() {
        "add" | "new" | "set" => {
            if remainder.is_empty() {
                return Some(Ok(WpCommand::Add {
                    name: None,
                    coords: None,
                }));
            }
            // Check if the last 3 tokens are integers `<x> <y> <z>`.
            if remainder.len() >= 3 {
                let n = remainder.len();
                if let (Ok(x), Ok(y), Ok(z)) = (
                    remainder[n - 3].parse::<i32>(),
                    remainder[n - 2].parse::<i32>(),
                    remainder[n - 1].parse::<i32>(),
                ) {
                    let name_tokens = &remainder[..n - 3];
                    let name = if name_tokens.is_empty() {
                        None
                    } else {
                        Some(name_tokens.join(" "))
                    };
                    return Some(Ok(WpCommand::Add {
                        name,
                        coords: Some([x, y, z]),
                    }));
                }
            }
            Some(Ok(WpCommand::Add {
                name: Some(remainder.join(" ")),
                coords: None,
            }))
        }
        "del" | "delete" | "rm" | "remove" => {
            if remainder.is_empty() {
                Some(Err("Usage: .wp del <name>".to_owned()))
            } else {
                Some(Ok(WpCommand::Remove(remainder.join(" "))))
            }
        }
        "toggle" | "show" | "hide" => {
            if remainder.is_empty() {
                Some(Err("Usage: .wp toggle <name>".to_owned()))
            } else {
                Some(Ok(WpCommand::Toggle(remainder.join(" "))))
            }
        }
        "list" | "ls" => Some(Ok(WpCommand::List)),
        "backup" | "export" | "save" => Some(Ok(WpCommand::Backup)),
        "restore" | "import" => Some(Ok(WpCommand::Restore)),
        "help" | "?" => Some(Ok(WpCommand::Help)),
        _ => Some(Err(
            "Unknown .wp subcommand. Try: .wp add [name] [x y z] | del <name> | toggle <name> | list | backup | restore"
                .to_owned(),
        )),
    }
}

/// Builds a stable, safe world identifier from Horizon's `ClientServer` fields.
pub fn build_world_key(
    save_folder: Option<&str>,
    address: Option<&str>,
    name: Option<&str>,
    integrated_local: bool,
) -> String {
    if let Some(folder) = save_folder.map(str::trim).filter(|s| !s.is_empty()) {
        return format!("local/{}", sanitize_world_key(folder));
    }
    if let Some(addr) = address.map(str::trim).filter(|s| !s.is_empty()) {
        return format!("server/{}", sanitize_world_key(addr));
    }
    if let Some(n) = name.map(str::trim).filter(|s| !s.is_empty()) {
        let prefix = if integrated_local { "local" } else { "server" };
        return format!("{prefix}/{}", sanitize_world_key(n));
    }
    "global".to_owned()
}

fn sanitize_world_key(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|c| !c.is_control() && *c != '"' && *c != '\\')
        .take(64)
        .collect()
}

pub fn truncate_name(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_control())
        .take(MAX_WAYPOINT_NAME_LEN)
        .collect()
}

pub fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Converts Unix epoch seconds to UTC `(year, month, day, hour, minute, second)`.
fn unix_to_utc(unix_secs: u64) -> (i32, u32, u32, u32, u32, u32) {
    let days = (unix_secs / 86_400) as i64;
    let rem = (unix_secs % 86_400) as u32;
    let hour = rem / 3600;
    let min = (rem % 3600) / 60;
    let sec = rem % 60;

    // Howard Hinnant's civil-from-days algorithm (exact for all proleptic Gregorian dates).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let year = (y + i64::from(m <= 2)) as i32;
    (year, m, d, hour, min, sec)
}

/// Formats Unix seconds as `YYYYMMDD-HHMMSS` (safe for snapshot filenames).
pub fn format_timestamp_compact(unix_secs: u64) -> String {
    let (y, m, d, hh, mm, ss) = unix_to_utc(unix_secs);
    format!("{y:04}{m:02}{d:02}-{hh:02}{mm:02}{ss:02}")
}

/// Formats Unix seconds as `YYYY-MM-DD HH:MM:SS UTC`.
pub fn format_timestamp_iso(unix_secs: u64) -> String {
    let (y, m, d, hh, mm, ss) = unix_to_utc(unix_secs);
    format!("{y:04}-{m:02}-{d:02} {hh:02}:{mm:02}:{ss:02} UTC")
}

fn escape_toml_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            other => out.push(other),
        }
    }
    out
}

fn unescape_toml_str(raw: &str) -> String {
    let trimmed = raw.trim();
    let inner = trimmed
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| trimmed.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .unwrap_or(trimmed);
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push(' '),
                Some(other) => out.push(other),
                None => break,
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_quotes = false;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_quotes => escaped = true,
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn parse_hex_color(raw: &str) -> Option<u32> {
    let s = raw
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim_start_matches('#')
        .trim_start_matches("0x")
        .trim_start_matches("0X");
    if s.len() != 6 {
        return None;
    }
    u32::from_str_radix(s, 16).ok().map(|c| c & 0x00FF_FFFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_clamping_handles_out_of_range_and_non_finite() {
        let s = WaypointSettings {
            max_distance: f64::NAN,
            line_width: 99.0,
            default_color: 0xFF12_3456,
            ..WaypointSettings::default()
        }
        .clamped();
        assert_eq!(s.max_distance, DEFAULT_MAX_DISTANCE);
        assert_eq!(s.line_width, MAX_LINE_WIDTH);
        assert_eq!(s.default_color, 0x0012_3456);
    }

    #[test]
    fn toml_round_trip_and_coords_backup_work() {
        let mut store = WaypointStore::default();
        store.set_world("local/Survival".to_owned());
        store.set_dimension(DIM_OVERWORLD);
        store.add(Some("Home \"Base\""), [120, 64, -340], 0x0022_C55E, 1_700_000_000);
        store.set_dimension(DIM_NETHER);
        let nether_wp = store.add(Some("Blaze Farm"), [-40, 72, 18], 0x00FF_5555, 1_700_000_050);
        store.toggle_visible(nether_wp.id);

        let toml = store.to_toml();
        let parsed = WaypointStore::from_toml(&toml);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].name, "Home \"Base\"");
        assert_eq!([parsed[0].x, parsed[0].y, parsed[0].z], [120, 64, -340]);
        assert_eq!(parsed[0].dimension, DIM_OVERWORLD);
        assert_eq!(parsed[0].world, "local/Survival");
        assert_eq!(parsed[0].color, 0x0022_C55E);
        assert!(parsed[0].visible);
        assert!(!parsed[1].visible);
        assert_eq!(parsed[1].dimension, DIM_NETHER);

        let txt = store.to_coords_backup_txt(1_700_000_050);
        assert!(txt.contains("Home \"Base\""));
        assert!(txt.contains("X=120"));
        assert!(txt.contains("Nether: 15, 64, -43"));
        assert!(txt.contains("Overworld: -320, 72, 144"));
        assert!(txt.contains("[HIDDEN]"));
        assert_eq!(format_timestamp_compact(0), "19700101-000000");
        assert_eq!(format_timestamp_iso(1_700_000_000), "2023-11-14 22:13:20 UTC");
    }

    #[test]
    fn nether_overworld_sync_world_filter_and_backup_restore_merge() {
        let mut store = WaypointStore::default();
        store.set_world("server/smp.example.net".to_owned());
        store.set_dimension(DIM_OVERWORLD);
        let base = store.add(Some("Spawn"), [800, 70, -160], DEFAULT_COLOR, 100);
        store.set_world("local/Other".to_owned());
        store.add(Some("Other World"), [0, 64, 0], DEFAULT_COLOR, 101);

        // Switch back to SMP Nether: should see Spawn scaled /8 -> (100, 70, -20).
        store.set_world("server/smp.example.net".to_owned());
        store.set_dimension(DIM_NETHER);
        let cfg = WaypointSettings::default();
        let vis = store.visible_for_render(cfg, [0.0, 70.0, 0.0]);
        assert_eq!(vis.len(), 1);
        assert_eq!(vis[0].name, "Spawn");
        assert_eq!(vis[0].coords, [100, 70, -20]);
        assert_eq!(vis[0].cross_dim_tag, Some("OW->N"));

        // Backup, delete, and restore without duplicating Other World.
        let backup = store.waypoints().to_vec();
        assert!(store.remove(base.id).is_some());
        assert_eq!(store.len(), 1);
        let restored = store.restore_merge(backup);
        assert_eq!(restored, 1);
        assert_eq!(store.len(), 2);
    }

    #[test]
    fn chat_command_parser_handles_all_subcommands_and_ignores_normal_chat() {
        assert_eq!(parse_chat_command("hello world"), None);
        assert_eq!(parse_chat_command(".wps"), None);
        assert_eq!(
            parse_chat_command(".wp add Stronghold"),
            Some(Ok(WpCommand::Add {
                name: Some("Stronghold".to_owned()),
                coords: None,
            }))
        );
        assert_eq!(
            parse_chat_command(".wp add End Portal 1200 32 -840"),
            Some(Ok(WpCommand::Add {
                name: Some("End Portal".to_owned()),
                coords: Some([1200, 32, -840]),
            }))
        );
        assert_eq!(
            parse_chat_command(".wp del Stronghold"),
            Some(Ok(WpCommand::Remove("Stronghold".to_owned())))
        );
        assert_eq!(parse_chat_command(".wp backup"), Some(Ok(WpCommand::Backup)));
        assert_eq!(parse_chat_command(".wp restore"), Some(Ok(WpCommand::Restore)));
        assert_eq!(parse_chat_command(".wp list"), Some(Ok(WpCommand::List)));
    }
}
