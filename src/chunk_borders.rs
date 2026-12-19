//! F3+G style 3D Chunk Borders renderer (Render tweak — allowed in Safe Mode).

pub const CHUNK_BORDERS_MIN_RADIUS: u32 = 0;
pub const CHUNK_BORDERS_MAX_RADIUS: u32 = 3;
pub const CHUNK_BORDERS_DEFAULT_RADIUS: u32 = 1;

pub const CHUNK_BORDERS_MIN_LINE_WIDTH: f64 = 1.0;
pub const CHUNK_BORDERS_MAX_LINE_WIDTH: f64 = 4.0;
pub const CHUNK_BORDERS_DEFAULT_LINE_WIDTH: f32 = 1.5;
pub const CHUNK_BORDERS_LINE_WIDTH_STEP: f64 = 0.5;

pub const CHUNK_BORDERS_DEFAULT_CORNER_COLOR: u32 = 0x00FA_CC15; // Yellow (current chunk corners)
pub const CHUNK_BORDERS_DEFAULT_BORDER_COLOR: u32 = 0x0038_BDF8; // Cyan (section / neighbor edges)
pub const CHUNK_BORDERS_DEFAULT_SUBGRID_COLOR: u32 = 0x00EF_4444; // Red (2-block / 4-block subgrid)

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChunkBordersSettings {
    pub enabled: bool,
    /// Number of neighbor chunk rings around the player's chunk (`0` = current chunk only, `1..=3` = neighbors).
    pub radius: u32,
    /// Draw 16-block vertical section rings (`Y % 16 == 0`).
    pub show_sections: bool,
    /// Draw interior 4-block vertical & horizontal sub-grid lines on the current chunk's walls.
    pub show_subgrid: bool,
    /// Render chunk borders through solid terrain.
    pub through_walls: bool,
    pub line_width: f32,
    pub corner_color: u32,
    pub border_color: u32,
    pub subgrid_color: u32,
}

impl Default for ChunkBordersSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            radius: CHUNK_BORDERS_DEFAULT_RADIUS,
            show_sections: true,
            show_subgrid: true,
            through_walls: false,
            line_width: CHUNK_BORDERS_DEFAULT_LINE_WIDTH,
            corner_color: CHUNK_BORDERS_DEFAULT_CORNER_COLOR,
            border_color: CHUNK_BORDERS_DEFAULT_BORDER_COLOR,
            subgrid_color: CHUNK_BORDERS_DEFAULT_SUBGRID_COLOR,
        }
    }
}

impl ChunkBordersSettings {
    pub fn clamp_radius(v: f64) -> u32 {
        if v.is_finite() {
            v.round()
                .clamp(f64::from(CHUNK_BORDERS_MIN_RADIUS), f64::from(CHUNK_BORDERS_MAX_RADIUS))
                as u32
        } else {
            CHUNK_BORDERS_DEFAULT_RADIUS
        }
    }

    pub fn clamp_line_width(v: f64) -> f32 {
        if v.is_finite() {
            v.clamp(CHUNK_BORDERS_MIN_LINE_WIDTH, CHUNK_BORDERS_MAX_LINE_WIDTH) as f32
        } else {
            CHUNK_BORDERS_DEFAULT_LINE_WIDTH
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BorderSegment {
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub rgb: u32,
    pub alpha: f32,
}

/// Builds all 3D line segments for chunk borders centered on the player's world position.
pub fn build_border_segments(
    player_pos: [f64; 3],
    settings: ChunkBordersSettings,
    min_y: i32,
    max_y: i32,
) -> Vec<BorderSegment> {
    if !settings.enabled {
        return Vec::new();
    }
    let cx = (player_pos[0].floor() as i32).div_euclid(16);
    let cz = (player_pos[2].floor() as i32).div_euclid(16);
    let base_x = f64::from(cx * 16);
    let base_z = f64::from(cz * 16);
    let y0 = f64::from(min_y);
    let y1 = f64::from(max_y);

    let mut out = Vec::with_capacity(256);
    let r = settings.radius.min(CHUNK_BORDERS_MAX_RADIUS) as i32;

    // 1. Vertical chunk corner pillars across the chunk ring
    for gx in -r..=(r + 1) {
        for gz in -r..=(r + 1) {
            let wx = base_x + f64::from(gx * 16);
            let wz = base_z + f64::from(gz * 16);
            let is_current_corner = (gx == 0 || gx == 1) && (gz == 0 || gz == 1);
            let (rgb, alpha) = if is_current_corner {
                (settings.corner_color, 0.95)
            } else {
                (settings.border_color, 0.55)
            };
            out.push(BorderSegment {
                from: [wx, y0, wz],
                to: [wx, y1, wz],
                rgb,
                alpha,
            });
        }
    }

    // 2. Current chunk section rings (every 16 blocks vertically, bounded near player Y)
    let py = player_pos[1].floor() as i32;
    let sec_min = ((py - 64).div_euclid(16) * 16).max(min_y);
    let sec_max = ((py + 64).div_euclid(16) * 16).min(max_y);
    let x0 = base_x;
    let x1 = base_x + 16.0;
    let z0 = base_z;
    let z1 = base_z + 16.0;

    if settings.show_sections {
        let mut y = sec_min;
        while y <= sec_max {
            let yf = f64::from(y);
            let rgb = settings.border_color;
            let alpha = 0.85;
            out.push(BorderSegment { from: [x0, yf, z0], to: [x1, yf, z0], rgb, alpha });
            out.push(BorderSegment { from: [x1, yf, z0], to: [x1, yf, z1], rgb, alpha });
            out.push(BorderSegment { from: [x1, yf, z1], to: [x0, yf, z1], rgb, alpha });
            out.push(BorderSegment { from: [x0, yf, z1], to: [x0, yf, z0], rgb, alpha });
            y += 16;
        }
    }

    // 3. Current chunk 4-block sub-grid (vertical & horizontal lines around player's section)
    if settings.show_subgrid {
        let sub_y0 = f64::from((py.div_euclid(16) * 16 - 16).max(min_y));
        let sub_y1 = f64::from((py.div_euclid(16) * 16 + 32).min(max_y));
        let rgb = settings.subgrid_color;
        let alpha = 0.50;

        for step in [4.0, 8.0, 12.0] {
            // Vertical sub-grid on all 4 walls of current chunk
            out.push(BorderSegment { from: [x0 + step, sub_y0, z0], to: [x0 + step, sub_y1, z0], rgb, alpha });
            out.push(BorderSegment { from: [x0 + step, sub_y0, z1], to: [x0 + step, sub_y1, z1], rgb, alpha });
            out.push(BorderSegment { from: [x0, sub_y0, z0 + step], to: [x0, sub_y1, z0 + step], rgb, alpha });
            out.push(BorderSegment { from: [x1, sub_y0, z0 + step], to: [x1, sub_y1, z0 + step], rgb, alpha });
        }

        // Horizontal 4-block rings inside the player's active 16-block section
        let cur_sec = py.div_euclid(16) * 16;
        for dy in [4, 8, 12] {
            let yf = f64::from(cur_sec + dy);
            if yf > y0 && yf < y1 {
                out.push(BorderSegment { from: [x0, yf, z0], to: [x1, yf, z0], rgb, alpha });
                out.push(BorderSegment { from: [x1, yf, z0], to: [x1, yf, z1], rgb, alpha });
                out.push(BorderSegment { from: [x1, yf, z1], to: [x0, yf, z1], rgb, alpha });
                out.push(BorderSegment { from: [x0, yf, z1], to: [x0, yf, z0], rgb, alpha });
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_chunk_pillars_sections_and_subgrid_aligned_to_16() {
        let mut cfg = ChunkBordersSettings::default();
        assert!(build_border_segments([5.0, 64.0, -3.0], cfg, -64, 320).is_empty());

        cfg.enabled = true;
        cfg.radius = 0;
        cfg.show_sections = false;
        cfg.show_subgrid = false;
        let segs = build_border_segments([-1.0, 64.0, 17.0], cfg, -64, 320);
        // Chunk (-1, 1) -> x in [-16, 0], z in [16, 32] -> 4 vertical corner pillars
        assert_eq!(segs.len(), 4);
        assert!(segs.iter().any(|s| s.from == [-16.0, -64.0, 16.0] && s.to == [-16.0, 320.0, 16.0]));
        assert!(segs.iter().any(|s| s.from == [0.0, -64.0, 32.0] && s.to == [0.0, 320.0, 32.0]));

        // Enabling sections & subgrid adds horizontal & sub-wall geometry
        cfg.show_sections = true;
        cfg.show_subgrid = true;
        let full = build_border_segments([-1.0, 64.0, 17.0], cfg, -64, 320);
        assert!(full.len() > 30);
    }
}
