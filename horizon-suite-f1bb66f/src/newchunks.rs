//! NewChunks — highlights newly generated vs previously visited chunks on both
//! singleplayer and multiplayer servers.
//!
//! Detection strategy (high precision, minimal false positives):
//! 1. **Live flowing-liquid updates** (`BlockUpdate` / `SectionBlocksUpdate` setting
//!    `minecraft:water` or `minecraft:lava` with `level` in `1..=15`) indicate a chunk
//!    whose spring fluids just started flowing upon fresh terrain generation → **New Chunk**.
//! 2. **Pre-existing flowing liquids** already baked into a chunk's sections on initial load
//!    (`water`/`lava` with `level != 0` present when the chunk first arrives) indicate a chunk
//!    that was previously visited, simulated, and saved → **Old Chunk**.

use std::collections::HashSet;

pub const NEWCHUNKS_MIN_RANGE: f64 = 64.0;
pub const NEWCHUNKS_MAX_RANGE: f64 = 1024.0;
pub const NEWCHUNKS_RANGE_STEP: f64 = 32.0;
pub const NEWCHUNKS_DEFAULT_RANGE: f64 = 256.0;

pub const NEWCHUNKS_MIN_Y: f64 = -64.0;
pub const NEWCHUNKS_MAX_Y: f64 = 320.0;
pub const NEWCHUNKS_Y_STEP: f64 = 4.0;
pub const NEWCHUNKS_DEFAULT_Y: f64 = 0.0;

pub const NEWCHUNKS_MIN_FILL_ALPHA: f64 = 0.05;
pub const NEWCHUNKS_MAX_FILL_ALPHA: f64 = 0.80;
pub const NEWCHUNKS_FILL_ALPHA_STEP: f64 = 0.05;
pub const NEWCHUNKS_DEFAULT_FILL_ALPHA: f64 = 0.22;

pub const NEWCHUNKS_MIN_LINE_WIDTH: f64 = 1.0;
pub const NEWCHUNKS_MAX_LINE_WIDTH: f64 = 5.0;
pub const NEWCHUNKS_LINE_WIDTH_STEP: f64 = 0.5;
pub const NEWCHUNKS_DEFAULT_LINE_WIDTH: f64 = 2.0;

/// Default 24-bit RGB highlight colors.
pub const NEWCHUNKS_DEFAULT_NEW_COLOR: u32 = 0x00FF_4444; // Coral red (newly generated chunk)
pub const NEWCHUNKS_DEFAULT_OLD_COLOR: u32 = 0x0038_BDF8; // Sky blue (previously visited chunk)

/// Returns `true` when `(block_name, level_prop)` represents a non-source flowing or falling
/// water/lava block (`level` in `1..=15`).
pub fn is_flowing_fluid_state(block_name: &str, level_prop: Option<&str>) -> bool {
    let path = block_name.strip_prefix("minecraft:").unwrap_or(block_name);
    if path != "water" && path != "lava" {
        return false;
    }
    matches!(level_prop, Some(lvl) if lvl != "0" && !lvl.is_empty())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NewChunksSettings {
    pub enabled: bool,
    pub show_new: bool,
    pub show_old: bool,
    /// When true, renders chunk carpets just below the player's feet Y; otherwise uses `render_y`.
    pub follow_player_y: bool,
    pub render_y: f64,
    pub show_fill: bool,
    pub show_outline: bool,
    pub through_walls: bool,
    pub range: f64,
    pub fill_alpha: f32,
    pub line_width: f32,
    pub new_color: u32,
    pub old_color: u32,
}

impl Default for NewChunksSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            show_new: true,
            show_old: false,
            follow_player_y: true,
            render_y: NEWCHUNKS_DEFAULT_Y,
            show_fill: true,
            show_outline: true,
            through_walls: true,
            range: NEWCHUNKS_DEFAULT_RANGE,
            fill_alpha: NEWCHUNKS_DEFAULT_FILL_ALPHA as f32,
            line_width: NEWCHUNKS_DEFAULT_LINE_WIDTH as f32,
            new_color: NEWCHUNKS_DEFAULT_NEW_COLOR,
            old_color: NEWCHUNKS_DEFAULT_OLD_COLOR,
        }
    }
}

impl NewChunksSettings {
    pub fn clamp_range(value: f64) -> f64 {
        if value.is_finite() {
            value.clamp(NEWCHUNKS_MIN_RANGE, NEWCHUNKS_MAX_RANGE)
        } else {
            NEWCHUNKS_DEFAULT_RANGE
        }
    }

    pub fn clamp_render_y(value: f64) -> f64 {
        if value.is_finite() {
            value.clamp(NEWCHUNKS_MIN_Y, NEWCHUNKS_MAX_Y)
        } else {
            NEWCHUNKS_DEFAULT_Y
        }
    }

    pub fn clamp_fill_alpha(value: f64) -> f32 {
        if value.is_finite() {
            value.clamp(NEWCHUNKS_MIN_FILL_ALPHA, NEWCHUNKS_MAX_FILL_ALPHA) as f32
        } else {
            NEWCHUNKS_DEFAULT_FILL_ALPHA as f32
        }
    }

    pub fn clamp_line_width(value: f64) -> f32 {
        if value.is_finite() {
            value.clamp(NEWCHUNKS_MIN_LINE_WIDTH, NEWCHUNKS_MAX_LINE_WIDTH) as f32
        } else {
            NEWCHUNKS_DEFAULT_LINE_WIDTH as f32
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChunkAge {
    New,
    Old,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChunkRenderTarget {
    pub chunk: (i32, i32),
    pub age: ChunkAge,
    pub dist_horiz: f64,
}

#[derive(Clone, Debug, Default)]
pub struct NewChunksBatch {
    pub dimension: String,
    /// `(chunk_x, chunk_z, has_preexisting_flowing_fluid)` for chunks seen for the first time.
    pub initial_chunks: Vec<(i32, i32, bool)>,
}

#[derive(Default, Debug)]
pub struct NewChunksTracker {
    dimension: String,
    seen_chunks: HashSet<(i32, i32)>,
    new_chunks: HashSet<(i32, i32)>,
    old_chunks: HashSet<(i32, i32)>,
}

impl NewChunksTracker {
    pub fn reset(&mut self) {
        self.dimension.clear();
        self.seen_chunks.clear();
        self.new_chunks.clear();
        self.old_chunks.clear();
    }

    pub fn clear(&mut self) {
        self.seen_chunks.clear();
        self.new_chunks.clear();
        self.old_chunks.clear();
    }

    pub fn seen_snapshot(&self) -> HashSet<(i32, i32)> {
        self.seen_chunks.clone()
    }

    pub fn counts(&self) -> (usize, usize) {
        (self.new_chunks.len(), self.old_chunks.len())
    }

    pub fn apply_batch(&mut self, batch: NewChunksBatch) {
        if self.dimension.is_empty() {
            self.dimension = batch.dimension;
        } else if self.dimension != batch.dimension {
            self.clear();
            self.dimension = batch.dimension;
        }
        for (cx, cz, has_flowing) in batch.initial_chunks {
            let key = (cx, cz);
            if !self.seen_chunks.insert(key) {
                continue;
            }
            if has_flowing && !self.new_chunks.contains(&key) {
                self.old_chunks.insert(key);
            }
        }
    }

    /// Records a live server `BlockUpdate` / `SectionBlocksUpdate` carrying a flowing liquid.
    pub fn record_fluid_update(&mut self, cx: i32, cz: i32) {
        let key = (cx, cz);
        self.old_chunks.remove(&key);
        self.new_chunks.insert(key);
        self.seen_chunks.insert(key);
    }

    /// Returns chunks within `settings.range` sorted nearest-first for draw budget efficiency.
    pub fn visible_chunks(
        &self,
        settings: NewChunksSettings,
        origin: [f64; 3],
    ) -> Vec<ChunkRenderTarget> {
        if !settings.enabled || (!settings.show_new && !settings.show_old) {
            return Vec::new();
        }
        let max_range = NewChunksSettings::clamp_range(settings.range);
        let max_dist_sq = max_range * max_range;
        let mut out = Vec::new();

        if settings.show_new {
            for &(cx, cz) in &self.new_chunks {
                let dx = f64::from(cx * 16 + 8) - origin[0];
                let dz = f64::from(cz * 16 + 8) - origin[2];
                let d2 = dx * dx + dz * dz;
                if d2 <= max_dist_sq {
                    out.push(ChunkRenderTarget {
                        chunk: (cx, cz),
                        age: ChunkAge::New,
                        dist_horiz: d2.sqrt(),
                    });
                }
            }
        }

        if settings.show_old {
            for &(cx, cz) in &self.old_chunks {
                let dx = f64::from(cx * 16 + 8) - origin[0];
                let dz = f64::from(cz * 16 + 8) - origin[2];
                let d2 = dx * dx + dz * dz;
                if d2 <= max_dist_sq {
                    out.push(ChunkRenderTarget {
                        chunk: (cx, cz),
                        age: ChunkAge::Old,
                        dist_horiz: d2.sqrt(),
                    });
                }
            }
        }

        out.sort_by(|a, b| {
            a.dist_horiz
                .partial_cmp(&b.dist_horiz)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        out
    }

    /// Computes the horizontal Y plane at which chunk highlights should be rendered.
    pub fn resolved_render_y(settings: NewChunksSettings, player_y: f64) -> f64 {
        if settings.follow_player_y {
            (player_y - 1.5).floor() + 0.04
        } else {
            NewChunksSettings::clamp_render_y(settings.render_y) + 0.04
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flowing_fluid_classifier_distinguishes_sources_from_flowing() {
        assert!(!is_flowing_fluid_state("minecraft:water", Some("0")));
        assert!(!is_flowing_fluid_state("minecraft:lava", Some("0")));
        assert!(is_flowing_fluid_state("minecraft:water", Some("1")));
        assert!(is_flowing_fluid_state("minecraft:water", Some("8")));
        assert!(is_flowing_fluid_state("minecraft:lava", Some("4")));
        assert!(is_flowing_fluid_state("lava", Some("15")));
        assert!(!is_flowing_fluid_state("minecraft:stone", Some("1")));
        assert!(!is_flowing_fluid_state("minecraft:water", None));
    }

    #[test]
    fn initial_flowing_marks_old_and_fluid_update_promotes_new() {
        let mut tracker = NewChunksTracker::default();
        tracker.apply_batch(NewChunksBatch {
            dimension: "minecraft:overworld".to_owned(),
            initial_chunks: vec![(0, 0, true), (1, 0, false), (2, 0, true)],
        });
        assert_eq!(tracker.counts(), (0, 2));

        // Live fluid update promotes chunk (1, 0) to New and overrides (2, 0) to New.
        tracker.record_fluid_update(1, 0);
        tracker.record_fluid_update(2, 0);
        assert_eq!(tracker.counts(), (2, 1));

        // Re-reporting chunk (1, 0) does not downgrade it to Old.
        tracker.apply_batch(NewChunksBatch {
            dimension: "minecraft:overworld".to_owned(),
            initial_chunks: vec![(1, 0, true)],
        });
        assert_eq!(tracker.counts(), (2, 1));
    }

    #[test]
    fn dimension_change_clears_cached_chunks() {
        let mut tracker = NewChunksTracker::default();
        tracker.apply_batch(NewChunksBatch {
            dimension: "minecraft:overworld".to_owned(),
            initial_chunks: vec![(0, 0, true)],
        });
        tracker.record_fluid_update(3, 4);
        assert_eq!(tracker.counts(), (1, 1));

        tracker.apply_batch(NewChunksBatch {
            dimension: "minecraft:the_nether".to_owned(),
            initial_chunks: vec![],
        });
        assert_eq!(tracker.counts(), (0, 0));
    }

    #[test]
    fn visible_chunks_respects_range_and_filters() {
        let mut tracker = NewChunksTracker::default();
        tracker.record_fluid_update(0, 0); // center (8, 8)
        tracker.record_fluid_update(40, 0); // center (648, 8) -> out of 256 range
        tracker.apply_batch(NewChunksBatch {
            dimension: "minecraft:overworld".to_owned(),
            initial_chunks: vec![(2, 0, true)], // center (40, 8)
        });

        let mut cfg = NewChunksSettings {
            enabled: true,
            show_new: true,
            show_old: false,
            range: 256.0,
            ..NewChunksSettings::default()
        };
        let vis = tracker.visible_chunks(cfg, [0.0, 64.0, 0.0]);
        assert_eq!(vis.len(), 1);
        assert_eq!(vis[0].chunk, (0, 0));
        assert_eq!(vis[0].age, ChunkAge::New);

        cfg.show_old = true;
        let vis_both = tracker.visible_chunks(cfg, [0.0, 64.0, 0.0]);
        assert_eq!(vis_both.len(), 2);
        assert_eq!(vis_both[0].chunk, (0, 0));
        assert_eq!(vis_both[1].chunk, (2, 0));
    }
}
