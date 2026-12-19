//! Elytra Dungeon Finder — discovers End Ships (Elytra item frames, Dragon Heads, Brewing Stands)
//! and End Cities across loaded chunks on both singleplayer and multiplayer servers, plus optional
//! vanilla seed-based End City grid prediction far beyond render distance.

use std::collections::{HashMap, HashSet};

pub const ELYTRA_MIN_RANGE: f64 = 128.0;
pub const ELYTRA_MAX_RANGE: f64 = 5000.0;
pub const ELYTRA_RANGE_STEP: f64 = 128.0;
pub const ELYTRA_DEFAULT_RANGE: f64 = 2048.0;

pub const ELYTRA_MIN_LINE_WIDTH: f64 = 1.0;
pub const ELYTRA_MAX_LINE_WIDTH: f64 = 6.0;
pub const ELYTRA_LINE_WIDTH_STEP: f64 = 0.5;
pub const ELYTRA_DEFAULT_LINE_WIDTH: f64 = 2.5;

/// Default 24-bit RGB highlight colors.
pub const ELYTRA_DEFAULT_COLOR: u32 = 0x0000_F5FF; // Bright cyan (confirmed Elytra item frame)
pub const SHIP_DEFAULT_COLOR: u32 = 0x00FF_AA00; // Gold (End Ship prow / cabin)
pub const CITY_DEFAULT_COLOR: u32 = 0x00D9_46EF; // Magenta/purple (End City)
pub const PREDICTED_COLOR: u32 = 0x0060_A5FA; // Sky blue (seed-predicted candidate)

pub const END_DIMENSION_ID: &str = "minecraft:the_end";
pub const ELYTRA_ITEM_ID: &str = "minecraft:elytra";

/// Block classification tags stored in the L1-cache-friendly `BlockStateId -> u8` lookup table.
pub const TAG_NONE: u8 = 0;
pub const TAG_DRAGON_HEAD: u8 = 1;
pub const TAG_BREWING_STAND: u8 = 2;
pub const TAG_PURPUR: u8 = 3;
pub const TAG_CITY_ACCENT: u8 = 4;

// Vanilla Minecraft `minecraft:end_cities` structure set placement parameters.
const END_CITY_SPACING: i32 = 20;
const END_CITY_SEPARATION: i32 = 11;
const END_CITY_SALT: i32 = 10_387_313;
const END_OUTER_ISLAND_MIN_DIST_SQ: i64 = 1008 * 1008;

// Clustering radii (blocks) so sprawling cities / ships produce clean deduplicated markers.
const ELYTRA_MERGE_DIST_SQ: f64 = 6.0 * 6.0;
const ELYTRA_UPGRADE_DIST_SQ: f64 = 48.0 * 48.0;
const SHIP_MERGE_DIST_SQ: f64 = 48.0 * 48.0;
const CITY_MERGE_DIST_SQ: f64 = 96.0 * 96.0;
const PREDICTED_DISCOVERED_SUPPRESS_SQ: f64 = 144.0 * 144.0;

/// Minimum purpur blocks in a single chunk to identify an End City structure (sensitive to edge chunks).
const MIN_PURPUR_PER_CITY_CHUNK: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElytraSettings {
    pub enabled: bool,
    /// When true, scanning, prediction, ESP, and HUD only activate in `minecraft:the_end`.
    pub end_only: bool,
    pub show_elytra: bool,
    pub show_ships: bool,
    pub show_cities: bool,
    pub show_predicted: bool,
    pub show_box: bool,
    pub show_beacon: bool,
    pub show_tracers: bool,
    pub show_hud: bool,
    pub chat_alerts: bool,
    pub through_walls: bool,
    pub range: f64,
    pub line_width: f32,
    pub elytra_color: u32,
    pub ship_color: u32,
    pub city_color: u32,
    /// Optional explicit world seed for multiplayer servers (singleplayer auto-reads terrain/level seed).
    pub custom_seed: Option<i64>,
}

impl Default for ElytraSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            end_only: true,
            show_elytra: true,
            show_ships: true,
            show_cities: true,
            show_predicted: true,
            show_box: true,
            show_beacon: true,
            show_tracers: true,
            show_hud: true,
            chat_alerts: true,
            through_walls: true,
            range: ELYTRA_DEFAULT_RANGE,
            line_width: ELYTRA_DEFAULT_LINE_WIDTH as f32,
            elytra_color: ELYTRA_DEFAULT_COLOR,
            ship_color: SHIP_DEFAULT_COLOR,
            city_color: CITY_DEFAULT_COLOR,
            custom_seed: None,
        }
    }
}

impl ElytraSettings {
    pub fn clamp_range(value: f64) -> f64 {
        if value.is_finite() {
            value.clamp(ELYTRA_MIN_RANGE, ELYTRA_MAX_RANGE)
        } else {
            ELYTRA_DEFAULT_RANGE
        }
    }

    pub fn clamp_line_width(value: f64) -> f32 {
        if value.is_finite() {
            value.clamp(ELYTRA_MIN_LINE_WIDTH, ELYTRA_MAX_LINE_WIDTH) as f32
        } else {
            ELYTRA_DEFAULT_LINE_WIDTH as f32
        }
    }

    pub fn color_for(self, kind: SiteKind) -> u32 {
        match kind {
            SiteKind::Elytra => self.elytra_color & 0x00FF_FFFF,
            SiteKind::EndShip => self.ship_color & 0x00FF_FFFF,
            SiteKind::EndCity => self.city_color & 0x00FF_FFFF,
            SiteKind::Predicted => PREDICTED_COLOR,
        }
    }

    pub fn shows(self, kind: SiteKind) -> bool {
        match kind {
            SiteKind::Elytra => self.show_elytra,
            SiteKind::EndShip => self.show_ships,
            SiteKind::EndCity => self.show_cities,
            SiteKind::Predicted => self.show_predicted,
        }
    }
}

/// Classifies a vanilla block identifier into an Elytra Finder scan tag.
pub fn classify_block_name(name: &str) -> u8 {
    match name {
        "minecraft:dragon_wall_head" | "minecraft:dragon_head" => TAG_DRAGON_HEAD,
        "minecraft:brewing_stand" => TAG_BREWING_STAND,
        "minecraft:purpur_block"
        | "minecraft:purpur_pillar"
        | "minecraft:purpur_stairs"
        | "minecraft:purpur_slab" => TAG_PURPUR,
        "minecraft:end_stone_bricks"
        | "minecraft:end_rod"
        | "minecraft:magenta_stained_glass" => TAG_CITY_ACCENT,
        _ => TAG_NONE,
    }
}

/// Parses a numeric or text seed string using Minecraft's exact Java `String.hashCode()` fallback.
pub fn parse_seed_str(raw: &str) -> Option<i64> {
    let trimmed = raw.trim().trim_matches('"').trim_matches('\'').trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(num) = trimmed.parse::<i64>() {
        return Some(num);
    }
    let mut hash: i32 = 0;
    for unit in trimmed.encode_utf16() {
        hash = hash.wrapping_mul(31).wrapping_add(i32::from(unit));
    }
    Some(i64::from(hash))
}

/// Projects a distant 3D point onto a sphere of radius `max_dist` around `origin`
/// so markers beyond the GPU far clip plane remain visible along the exact true ray.
pub fn project_within_far(origin: [f64; 3], target: [f64; 3], max_dist: f64) -> ([f64; 3], bool) {
    let dx = target[0] - origin[0];
    let dy = target[1] - origin[1];
    let dz = target[2] - origin[2];
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    if dist <= max_dist || dist <= 1e-6 {
        return (target, false);
    }
    let scale = max_dist / dist;
    (
        [
            origin[0] + dx * scale,
            origin[1] + dy * scale,
            origin[2] + dz * scale,
        ],
        true,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SiteKind {
    /// Live item frame holding `minecraft:elytra`.
    Elytra = 0,
    /// Confirmed End Ship (Dragon Head on bow or Brewing Stand + Purpur in cabin).
    EndShip = 1,
    /// Loaded End City (Purpur / End Stone Bricks cluster).
    EndCity = 2,
    /// Seed-predicted End City candidate beyond loaded chunks.
    Predicted = 3,
}

impl SiteKind {
    pub fn short_tag(self) -> &'static str {
        match self {
            SiteKind::Elytra => "ELYTRA",
            SiteKind::EndShip => "SHIP",
            SiteKind::EndCity => "CITY",
            SiteKind::Predicted => "SEED?",
        }
    }

    pub fn alert_label(self) -> &'static str {
        match self {
            SiteKind::Elytra => "ELYTRA",
            SiteKind::EndShip => "END SHIP (Elytra Dungeon)",
            SiteKind::EndCity => "END CITY",
            SiteKind::Predicted => "END CITY CANDIDATE",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    pub kind: SiteKind,
    pub pos: [i32; 3],
    pub bounds: [[f64; 3]; 2],
    pub alerted: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChunkObservation {
    pub chunk: (i32, i32),
    pub stamp: usize,
    pub dragon_heads: Vec<[i32; 3]>,
    pub brewing_stands: Vec<[i32; 3]>,
    pub purpur_count: u32,
    pub accent_count: u32,
    pub purpur_min: [i32; 3],
    pub purpur_max: [i32; 3],
}

impl ChunkObservation {
    pub fn is_empty(&self) -> bool {
        self.dragon_heads.is_empty()
            && self.brewing_stands.is_empty()
            && self.purpur_count == 0
            && self.accent_count == 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct ScanBatch {
    pub dimension: String,
    pub auto_seed: Option<i64>,
    pub elytra_frames: Vec<[i32; 3]>,
    pub chunks: Vec<ChunkObservation>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryAlert {
    pub kind: SiteKind,
    pub pos: [i32; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct RenderTarget {
    pub kind: SiteKind,
    pub pos: [i32; 3],
    pub bounds: [[f64; 3]; 2],
    pub dist_horiz: f64,
    pub dist_3d: f64,
}

#[derive(Default, Debug)]
pub struct ElytraTracker {
    dimension: String,
    auto_seed: Option<i64>,
    sites: Vec<Site>,
    scanned_chunks: HashMap<(i32, i32), usize>,
    empty_chunks: HashSet<(i32, i32)>,
    pending_alerts: Vec<DiscoveryAlert>,
}

impl ElytraTracker {
    pub fn reset(&mut self) {
        self.dimension.clear();
        self.auto_seed = None;
        self.sites.clear();
        self.scanned_chunks.clear();
        self.empty_chunks.clear();
        self.pending_alerts.clear();
    }

    /// Clears discovered sites and chunk caches so loaded chunks are scanned fresh.
    pub fn clear_found(&mut self) {
        self.sites.clear();
        self.scanned_chunks.clear();
        self.empty_chunks.clear();
        self.pending_alerts.clear();
    }

    pub fn active_for_dimension(&self, settings: ElytraSettings) -> bool {
        settings.enabled && (!settings.end_only || self.dimension == END_DIMENSION_ID)
    }

    pub fn effective_seed(&self, settings: ElytraSettings) -> Option<i64> {
        settings.custom_seed.or(self.auto_seed)
    }

    pub fn set_auto_seed(&mut self, seed: i64) {
        self.auto_seed = Some(seed);
    }

    pub fn seed_status_label(&self, settings: ElytraSettings) -> &'static str {
        if settings.custom_seed.is_some() {
            "Custom (Config)"
        } else if self.auto_seed.is_some() {
            "Auto (Singleplayer)"
        } else {
            "None (Loaded Chunks Only)"
        }
    }

    pub fn chunk_stamps(&self) -> HashMap<(i32, i32), usize> {
        self.scanned_chunks.clone()
    }

    pub fn counts(&self) -> (usize, usize, usize) {
        let mut elytras = 0;
        let mut ships = 0;
        let mut cities = 0;
        for s in &self.sites {
            match s.kind {
                SiteKind::Elytra => elytras += 1,
                SiteKind::EndShip => ships += 1,
                SiteKind::EndCity => cities += 1,
                SiteKind::Predicted => {}
            }
        }
        (elytras, ships, cities)
    }

    pub fn take_alerts(&mut self) -> Vec<DiscoveryAlert> {
        std::mem::take(&mut self.pending_alerts)
    }

    pub fn apply_scan(&mut self, batch: ScanBatch, settings: ElytraSettings) {
        if self.dimension != batch.dimension {
            self.clear_found();
            self.dimension = batch.dimension;
        }
        if batch.auto_seed.is_some() {
            self.auto_seed = batch.auto_seed;
        }

        if !self.active_for_dimension(settings) {
            return;
        }

        // 1. Ingest newly loaded / changed chunks.
        for obs in batch.chunks {
            self.scanned_chunks.insert(obs.chunk, obs.stamp);
            let is_city_chunk = obs.purpur_count >= MIN_PURPUR_PER_CITY_CHUNK
                || (obs.purpur_count >= 1 && obs.accent_count >= 1);

            if obs.dragon_heads.is_empty()
                && !(is_city_chunk && !obs.brewing_stands.is_empty())
                && !is_city_chunk
            {
                if obs.is_empty() {
                    self.empty_chunks.insert(obs.chunk);
                }
                continue;
            }
            self.empty_chunks.remove(&obs.chunk);

            // End Ship via Dragon Head (unmistakable ship prow).
            for head in &obs.dragon_heads {
                self.record_ship(*head, block_box(*head, 2.0));
            }

            // End Ship via Brewing Stand paired with Purpur blocks in the same chunk.
            if is_city_chunk {
                for stand in &obs.brewing_stands {
                    self.record_ship(*stand, block_box(*stand, 2.0));
                }
            }

            // End City via Purpur cluster.
            if is_city_chunk {
                let center = [
                    (obs.purpur_min[0] + obs.purpur_max[0]) / 2,
                    (obs.purpur_min[1] + obs.purpur_max[1]) / 2,
                    (obs.purpur_min[2] + obs.purpur_max[2]) / 2,
                ];
                let bounds = [
                    [
                        f64::from(obs.purpur_min[0]),
                        f64::from(obs.purpur_min[1]),
                        f64::from(obs.purpur_min[2]),
                    ],
                    [
                        f64::from(obs.purpur_max[0] + 1),
                        f64::from(obs.purpur_max[1] + 1),
                        f64::from(obs.purpur_max[2] + 1),
                    ],
                ];
                self.record_city(center, bounds);
            }
        }

        // 2. Ingest live Elytra item frames (highest priority).
        for pos in batch.elytra_frames {
            self.record_elytra(pos);
        }
    }

    fn record_elytra(&mut self, pos: [i32; 3]) {
        let p = [f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2])];
        let b = block_box(pos, 0.5);

        if self
            .sites
            .iter()
            .any(|s| s.kind == SiteKind::Elytra && dist_sq_pos(s.pos, p) <= ELYTRA_MERGE_DIST_SQ)
        {
            return;
        }

        if let Some(site) = self
            .sites
            .iter_mut()
            .filter(|s| {
                matches!(s.kind, SiteKind::EndShip | SiteKind::EndCity)
                    && dist_sq_pos(s.pos, p) <= ELYTRA_UPGRADE_DIST_SQ
            })
            .min_by(|a, b| {
                dist_sq_pos(a.pos, p)
                    .partial_cmp(&dist_sq_pos(b.pos, p))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        {
            site.kind = SiteKind::Elytra;
            site.pos = pos;
            site.bounds = b;
            site.alerted = true;
            self.pending_alerts.push(DiscoveryAlert {
                kind: SiteKind::Elytra,
                pos,
            });
            return;
        }

        self.sites.push(Site {
            kind: SiteKind::Elytra,
            pos,
            bounds: b,
            alerted: true,
        });
        self.pending_alerts.push(DiscoveryAlert {
            kind: SiteKind::Elytra,
            pos,
        });
    }

    fn record_ship(&mut self, pos: [i32; 3], bounds: [[f64; 3]; 2]) {
        let p = [f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2])];

        if self.sites.iter().any(|s| {
            matches!(s.kind, SiteKind::Elytra | SiteKind::EndShip)
                && dist_sq_pos(s.pos, p) <= SHIP_MERGE_DIST_SQ
        }) {
            return;
        }

        if let Some(site) = self
            .sites
            .iter_mut()
            .filter(|s| s.kind == SiteKind::EndCity && dist_sq_pos(s.pos, p) <= CITY_MERGE_DIST_SQ)
            .min_by(|a, b| {
                dist_sq_pos(a.pos, p)
                    .partial_cmp(&dist_sq_pos(b.pos, p))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        {
            site.kind = SiteKind::EndShip;
            site.pos = pos;
            site.bounds = bounds;
            site.alerted = true;
            self.pending_alerts.push(DiscoveryAlert {
                kind: SiteKind::EndShip,
                pos,
            });
            return;
        }

        self.sites.push(Site {
            kind: SiteKind::EndShip,
            pos,
            bounds,
            alerted: true,
        });
        self.pending_alerts.push(DiscoveryAlert {
            kind: SiteKind::EndShip,
            pos,
        });
    }

    fn record_city(&mut self, center: [i32; 3], bounds: [[f64; 3]; 2]) {
        let p = [f64::from(center[0]), f64::from(center[1]), f64::from(center[2])];

        if self.sites.iter().any(|s| {
            matches!(s.kind, SiteKind::Elytra | SiteKind::EndShip)
                && dist_sq_pos(s.pos, p) <= CITY_MERGE_DIST_SQ
        }) {
            return;
        }

        if let Some(site) = self
            .sites
            .iter_mut()
            .filter(|s| s.kind == SiteKind::EndCity && dist_sq_pos(s.pos, p) <= CITY_MERGE_DIST_SQ)
            .min_by(|a, b| {
                dist_sq_pos(a.pos, p)
                    .partial_cmp(&dist_sq_pos(b.pos, p))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        {
            for axis in 0..3 {
                site.bounds[0][axis] = site.bounds[0][axis].min(bounds[0][axis]);
                site.bounds[1][axis] = site.bounds[1][axis].max(bounds[1][axis]);
            }
            site.pos = [
                ((site.bounds[0][0] + site.bounds[1][0]) * 0.5).floor() as i32,
                ((site.bounds[0][1] + site.bounds[1][1]) * 0.5).floor() as i32,
                ((site.bounds[0][2] + site.bounds[1][2]) * 0.5).floor() as i32,
            ];
            return;
        }

        self.sites.push(Site {
            kind: SiteKind::EndCity,
            pos: center,
            bounds,
            alerted: true,
        });
        self.pending_alerts.push(DiscoveryAlert {
            kind: SiteKind::EndCity,
            pos: center,
        });
    }

    /// Returns active targets sorted by priority (`Elytra` > `EndShip` > `EndCity` > `Predicted`)
    /// and then by horizontal distance from `origin`.
    pub fn visible_targets(
        &self,
        settings: ElytraSettings,
        origin: [f64; 3],
        max_predicted: usize,
    ) -> Vec<RenderTarget> {
        if !self.active_for_dimension(settings) {
            return Vec::new();
        }

        let mut out: Vec<RenderTarget> = self
            .sites
            .iter()
            .filter(|s| settings.shows(s.kind))
            .map(|s| {
                let (dh, d3) = distances(origin, s.pos);
                RenderTarget {
                    kind: s.kind,
                    pos: s.pos,
                    bounds: s.bounds,
                    dist_horiz: dh,
                    dist_3d: d3,
                }
            })
            .collect();

        if settings.show_predicted
            && max_predicted > 0
            && self.dimension == END_DIMENSION_ID
            && let Some(seed) = self.effective_seed(settings)
        {
            let range = ElytraSettings::clamp_range(settings.range);
            let region_radius = ((range / 320.0).ceil() as i32 + 2).clamp(5, 18);
            let candidates = predict_end_cities(seed, origin, region_radius);
            let mut added = 0;
            for (cx, cz) in candidates {
                if added >= max_predicted {
                    break;
                }
                if self.empty_chunks.contains(&(cx, cz)) {
                    continue;
                }
                let pos = [cx * 16 + 7, 70, cz * 16 + 7];
                let p = [f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2])];
                if self
                    .sites
                    .iter()
                    .any(|s| dist_sq_horiz(s.pos, p) <= PREDICTED_DISCOVERED_SUPPRESS_SQ)
                {
                    continue;
                }
                let (dh, d3) = distances(origin, pos);
                if dh > range {
                    break;
                }
                out.push(RenderTarget {
                    kind: SiteKind::Predicted,
                    pos,
                    bounds: [
                        [f64::from(cx * 16), 60.0, f64::from(cz * 16)],
                        [f64::from(cx * 16 + 16), 92.0, f64::from(cz * 16 + 16)],
                    ],
                    dist_horiz: dh,
                    dist_3d: d3,
                });
                added += 1;
            }
        }

        out.sort_by(|a, b| {
            a.kind.cmp(&b.kind).then_with(|| {
                a.dist_horiz
                    .partial_cmp(&b.dist_horiz)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        });
        out
    }
}

/// Vanilla Java 48-bit LCG (`java.util.Random` / `LegacyRandom`) used by Minecraft's
/// `RandomSpreadStructurePlacement` for End Cities.
#[derive(Clone, Copy, Debug)]
struct LegacyRandom {
    state: u64,
}

impl LegacyRandom {
    const MULTIPLIER: u64 = 0x5DEE_CE66D;
    const ADDEND: u64 = 0xB;
    const MASK: u64 = (1u64 << 48) - 1;

    fn from_large_feature_with_salt(seed: i64, gx: i32, gz: i32, salt: i32) -> Self {
        let s = i64::from(gx)
            .wrapping_mul(341_873_128_712)
            .wrapping_add(i64::from(gz).wrapping_mul(132_897_987_541))
            .wrapping_add(seed)
            .wrapping_add(i64::from(salt));
        Self {
            state: ((s as u64) ^ Self::MULTIPLIER) & Self::MASK,
        }
    }

    fn next_bits(&mut self, bits: u32) -> i32 {
        self.state = (self
            .state
            .wrapping_mul(Self::MULTIPLIER)
            .wrapping_add(Self::ADDEND))
            & Self::MASK;
        (self.state >> (48 - bits)) as i32
    }

    fn next_int_bound(&mut self, bound: i32) -> i32 {
        debug_assert!(bound > 0);
        if (bound & (bound - 1)) == 0 {
            return ((i64::from(bound) * i64::from(self.next_bits(31))) >> 31) as i32;
        }
        loop {
            let bits = self.next_bits(31);
            let val = bits % bound;
            if bits - val + (bound - 1) >= 0 {
                return val;
            }
        }
    }
}

/// Computes the exact vanilla End City candidate chunk for structure region `(gx, gz)`.
pub fn end_city_chunk_in_region(seed: i64, gx: i32, gz: i32) -> (i32, i32) {
    let mut rng = LegacyRandom::from_large_feature_with_salt(seed, gx, gz, END_CITY_SALT);
    let limit = END_CITY_SPACING - END_CITY_SEPARATION; // 9
    let sx = (rng.next_int_bound(limit) + rng.next_int_bound(limit)) / 2;
    let sz = (rng.next_int_bound(limit) + rng.next_int_bound(limit)) / 2;
    (gx * END_CITY_SPACING + sx, gz * END_CITY_SPACING + sz)
}

/// Predicts End City grid candidate chunks in a `(2 * region_radius + 1)^2` neighborhood
/// around `origin`, filtered to the outer End islands (`r >= 1008` blocks) and sorted by distance.
pub fn predict_end_cities(seed: i64, origin: [f64; 3], region_radius: i32) -> Vec<(i32, i32)> {
    let chunk_x = (origin[0].floor() as i32) >> 4;
    let chunk_z = (origin[2].floor() as i32) >> 4;
    let base_gx = chunk_x.div_euclid(END_CITY_SPACING);
    let base_gz = chunk_z.div_euclid(END_CITY_SPACING);

    let mut out = Vec::new();
    for dz in -region_radius..=region_radius {
        for dx in -region_radius..=region_radius {
            let (cx, cz) = end_city_chunk_in_region(seed, base_gx + dx, base_gz + dz);
            let bx = i64::from(cx) * 16 + 7;
            let bz = i64::from(cz) * 16 + 7;
            if bx * bx + bz * bz < END_OUTER_ISLAND_MIN_DIST_SQ {
                continue;
            }
            out.push((cx, cz));
        }
    }

    out.sort_by(|&(ax, az), &(bx, bz)| {
        let da = (f64::from(ax * 16 + 7) - origin[0]).hypot(f64::from(az * 16 + 7) - origin[2]);
        let db = (f64::from(bx * 16 + 7) - origin[0]).hypot(f64::from(bz * 16 + 7) - origin[2]);
        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

/// World compass direction from `(dx, dz)` where `-Z` is North and `+X` is East.
pub fn cardinal_dir(dx: f64, dz: f64) -> &'static str {
    let angle = dx.atan2(-dz).to_degrees();
    let norm = (angle + 360.0) % 360.0;
    match ((norm + 22.5) / 45.0).floor() as i32 % 8 {
        0 => "N",
        1 => "NE",
        2 => "E",
        3 => "SE",
        4 => "S",
        5 => "SW",
        6 => "W",
        _ => "NW",
    }
}

/// Computes a compact directional arrow + relative turn label from Minecraft camera `yaw`
/// (`0 = +Z South`, `+90 = -X West`, `180 = -Z North`, `-90 = +X East`).
pub fn relative_bearing(player_yaw: f32, dx: f64, dz: f64) -> (&'static str, String) {
    if dx * dx + dz * dz < 1.0 {
        return ("*", "HERE".to_owned());
    }
    let target_yaw = (-dx).atan2(dz).to_degrees();
    let mut delta = (target_yaw - f64::from(player_yaw)) % 360.0;
    if delta > 180.0 {
        delta -= 360.0;
    } else if delta <= -180.0 {
        delta += 360.0;
    }
    let abs_deg = delta.abs().round() as i32;
    if abs_deg <= 15 {
        ("^", "AHEAD".to_owned())
    } else if abs_deg >= 165 {
        ("v", "BEHIND".to_owned())
    } else if delta > 0.0 {
        let arrow = if abs_deg <= 60 { "/" } else if abs_deg <= 120 { ">" } else { "\\" };
        (arrow, format!("R {abs_deg}d"))
    } else {
        let arrow = if abs_deg <= 60 { "\\" } else if abs_deg <= 120 { "<" } else { "/" };
        (arrow, format!("L {abs_deg}d"))
    }
}

fn block_box(pos: [i32; 3], pad: f64) -> [[f64; 3]; 2] {
    [
        [
            f64::from(pos[0]) - pad,
            f64::from(pos[1]) - pad,
            f64::from(pos[2]) - pad,
        ],
        [
            f64::from(pos[0] + 1) + pad,
            f64::from(pos[1] + 1) + pad,
            f64::from(pos[2] + 1) + pad,
        ],
    ]
}

fn dist_sq_pos(a: [i32; 3], b: [f64; 3]) -> f64 {
    let dx = f64::from(a[0]) - b[0];
    let dy = f64::from(a[1]) - b[1];
    let dz = f64::from(a[2]) - b[2];
    dx * dx + dy * dy + dz * dz
}

fn dist_sq_horiz(a: [i32; 3], b: [f64; 3]) -> f64 {
    let dx = f64::from(a[0]) - b[0];
    let dz = f64::from(a[2]) - b[2];
    dx * dx + dz * dz
}

fn distances(origin: [f64; 3], pos: [i32; 3]) -> (f64, f64) {
    let dx = f64::from(pos[0]) + 0.5 - origin[0];
    let dy = f64::from(pos[1]) + 0.5 - origin[1];
    let dz = f64::from(pos[2]) + 0.5 - origin[2];
    let horiz = (dx * dx + dz * dz).sqrt();
    let d3 = (dx * dx + dy * dy + dz * dz).sqrt();
    (horiz, d3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_end_ship_and_end_city_blocks_accurately() {
        assert_eq!(classify_block_name("minecraft:dragon_wall_head"), TAG_DRAGON_HEAD);
        assert_eq!(classify_block_name("minecraft:dragon_head"), TAG_DRAGON_HEAD);
        assert_eq!(classify_block_name("minecraft:brewing_stand"), TAG_BREWING_STAND);
        assert_eq!(classify_block_name("minecraft:purpur_block"), TAG_PURPUR);
        assert_eq!(classify_block_name("minecraft:purpur_pillar"), TAG_PURPUR);
        assert_eq!(classify_block_name("minecraft:purpur_stairs"), TAG_PURPUR);
        assert_eq!(classify_block_name("minecraft:purpur_slab"), TAG_PURPUR);
        assert_eq!(classify_block_name("minecraft:end_stone_bricks"), TAG_CITY_ACCENT);
        assert_eq!(classify_block_name("minecraft:end_stone"), TAG_NONE);
        assert_eq!(classify_block_name("minecraft:obsidian"), TAG_NONE);
    }

    #[test]
    fn tracker_discovers_and_upgrades_city_to_ship_to_elytra_without_duplicates() {
        let mut tracker = ElytraTracker::default();
        let mut settings = ElytraSettings::default();
        settings.enabled = true;
        settings.show_predicted = false;

        tracker.apply_scan(
            ScanBatch {
                dimension: END_DIMENSION_ID.to_owned(),
                auto_seed: None,
                elytra_frames: Vec::new(),
                chunks: vec![ChunkObservation {
                    chunk: (80, -40),
                    stamp: 1,
                    dragon_heads: Vec::new(),
                    brewing_stands: Vec::new(),
                    purpur_count: 24,
                    accent_count: 8,
                    purpur_min: [1280, 62, -640],
                    purpur_max: [1295, 88, -625],
                }],
            },
            settings,
        );
        assert_eq!(tracker.counts(), (0, 0, 1));
        assert_eq!(tracker.take_alerts().len(), 1);

        tracker.apply_scan(
            ScanBatch {
                dimension: END_DIMENSION_ID.to_owned(),
                auto_seed: None,
                elytra_frames: Vec::new(),
                chunks: vec![ChunkObservation {
                    chunk: (81, -40),
                    stamp: 2,
                    dragon_heads: vec![[1304, 102, -632]],
                    brewing_stands: vec![[1300, 99, -632]],
                    purpur_count: 16,
                    accent_count: 2,
                    purpur_min: [1296, 95, -638],
                    purpur_max: [1305, 106, -626],
                }],
            },
            settings,
        );
        assert_eq!(tracker.counts(), (0, 1, 0));
        let alerts = tracker.take_alerts();
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].kind, SiteKind::EndShip);

        tracker.apply_scan(
            ScanBatch {
                dimension: END_DIMENSION_ID.to_owned(),
                auto_seed: None,
                elytra_frames: vec![[1299, 100, -632]],
                chunks: Vec::new(),
            },
            settings,
        );
        assert_eq!(tracker.counts(), (1, 0, 0));
        let alerts = tracker.take_alerts();
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].kind, SiteKind::Elytra);
        assert_eq!(alerts[0].pos, [1299, 100, -632]);

        tracker.apply_scan(
            ScanBatch {
                dimension: END_DIMENSION_ID.to_owned(),
                auto_seed: None,
                elytra_frames: vec![[1299, 100, -632]],
                chunks: Vec::new(),
            },
            settings,
        );
        assert!(tracker.take_alerts().is_empty());
    }

    #[test]
    fn seed_predictor_matches_vanilla_bounds_and_prunes_empty_chunks() {
        let seed = 123456789i64;
        let (cx, cz) = end_city_chunk_in_region(seed, 4, -3);
        assert!((80..89).contains(&cx));
        assert!((-60..-51).contains(&cz));
        assert_eq!(end_city_chunk_in_region(seed, 4, -3), (cx, cz));

        let origin = [1400.0, 80.0, -900.0];
        let predicted = predict_end_cities(seed, origin, 2);
        assert!(!predicted.is_empty());
        for &(px, pz) in &predicted {
            let bx = i64::from(px) * 16 + 7;
            let bz = i64::from(pz) * 16 + 7;
            assert!(bx * bx + bz * bz >= END_OUTER_ISLAND_MIN_DIST_SQ);
        }

        let mut tracker = ElytraTracker::default();
        let mut settings = ElytraSettings::default();
        settings.enabled = true;
        settings.show_predicted = true;

        let nearest = predicted[0];
        tracker.apply_scan(
            ScanBatch {
                dimension: END_DIMENSION_ID.to_owned(),
                auto_seed: Some(seed),
                elytra_frames: Vec::new(),
                chunks: vec![ChunkObservation {
                    chunk: nearest,
                    stamp: 99,
                    dragon_heads: Vec::new(),
                    brewing_stands: Vec::new(),
                    purpur_count: 0,
                    accent_count: 0,
                    purpur_min: [0; 3],
                    purpur_max: [0; 3],
                }],
            },
            settings,
        );
        let visible = tracker.visible_targets(settings, origin, 6);
        assert!(
            !visible.iter().any(|t| {
                t.kind == SiteKind::Predicted
                    && t.pos[0] == nearest.0 * 16 + 7
                    && t.pos[2] == nearest.1 * 16 + 7
            }),
            "scanned empty chunk must be pruned from seed predictions"
        );
    }

    #[test]
    fn long_range_prediction_finds_outer_cities_from_main_end_island() {
        let mut tracker = ElytraTracker::default();
        let mut settings = ElytraSettings::default();
        settings.enabled = true;
        settings.show_predicted = true;

        tracker.apply_scan(
            ScanBatch {
                dimension: END_DIMENSION_ID.to_owned(),
                auto_seed: Some(424242),
                elytra_frames: Vec::new(),
                chunks: Vec::new(),
            },
            settings,
        );
        assert_eq!(tracker.seed_status_label(settings), "Auto (Singleplayer)");

        // Even standing at (0, 64, 0) on the main End island, default 2048m range sees outer cities!
        let visible = tracker.visible_targets(settings, [0.0, 64.0, 0.0], 12);
        assert!(!visible.is_empty());
        assert!(visible.iter().all(|t| t.dist_horiz >= 1000.0 && t.dist_horiz <= settings.range));
    }

    #[test]
    fn far_plane_projection_clamps_distant_targets_along_exact_ray() {
        let origin = [0.0, 70.0, 0.0];
        let near = [100.0, 70.0, 0.0];
        assert_eq!(project_within_far(origin, near, 300.0), (near, false));

        let far = [2000.0, 70.0, 0.0];
        let (proj, clamped) = project_within_far(origin, far, 300.0);
        assert!(clamped);
        assert!((proj[0] - 300.0).abs() < 1e-6);
        assert!((proj[1] - 70.0).abs() < 1e-6);
        assert!(proj[2].abs() < 1e-6);
    }

    #[test]
    fn bearing_and_cardinal_directions_follow_minecraft_yaw_convention() {
        assert_eq!(cardinal_dir(0.0, -100.0), "N");
        assert_eq!(cardinal_dir(100.0, 0.0), "E");
        assert_eq!(cardinal_dir(0.0, 100.0), "S");
        assert_eq!(cardinal_dir(-100.0, 0.0), "W");

        assert_eq!(relative_bearing(0.0, 0.0, 50.0).0, "^");
        assert_eq!(relative_bearing(0.0, 0.0, -50.0).0, "v");
        let (arrow_r, label_r) = relative_bearing(0.0, -50.0, 0.0);
        assert_eq!(arrow_r, ">");
        assert_eq!(label_r, "R 90d");
        let (arrow_l, label_l) = relative_bearing(0.0, 50.0, 0.0);
        assert_eq!(arrow_l, "<");
        assert_eq!(label_l, "L 90d");
    }

    #[test]
    fn parses_numeric_and_text_seeds() {
        assert_eq!(parse_seed_str(""), None);
        assert_eq!(parse_seed_str("\"\""), None);
        assert_eq!(parse_seed_str("-4201234567890"), Some(-4201234567890));
        assert_eq!(parse_seed_str("hello"), Some(99_162_322));
    }
}
