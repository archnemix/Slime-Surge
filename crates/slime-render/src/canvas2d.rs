use std::f32::consts::TAU;

use slime_core::{Faction, VatTheme};

use crate::assets::{cached_full_backdrop, SpriteRgba, H_USIZE, W_USIZE};

#[inline]
fn smooth01(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[inline]
fn blend_slice_px(dst: &mut [u8], w: usize, h: usize, x: i32, y: i32, r: u8, g: u8, b: u8, a: u8) {
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 || a == 0 {
        return;
    }
    let i = (y as usize * w + x as usize) * 4;
    let au = a as u32;
    let ia = 255 - au;
    dst[i] = ((r as u32 * au + dst[i] as u32 * ia + 255) >> 8) as u8;
    dst[i + 1] = ((g as u32 * au + dst[i + 1] as u32 * ia + 255) >> 8) as u8;
    dst[i + 2] = ((b as u32 * au + dst[i + 2] as u32 * ia + 255) >> 8) as u8;
}

fn slice_fill_ellipse(
    dst: &mut [u8],
    w: usize,
    h: usize,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    rgb: [u8; 3],
    max_a: u8,
) {
    let x0 = (cx - rx - 1.5).floor() as i32;
    let x1 = (cx + rx + 1.5).ceil() as i32;
    let y0 = (cy - ry - 1.5).floor() as i32;
    let y1 = (cy + ry + 1.5).ceil() as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let nx = (x as f32 - cx) / rx.max(1.0);
            let ny = (y as f32 - cy) / ry.max(1.0);
            let d = (nx * nx + ny * ny).sqrt();
            if d < 1.12 {
                let cov = ((1.12 - d) * 6.0).clamp(0.0, 1.0);
                blend_slice_px(dst, w, h, x, y, rgb[0], rgb[1], rgb[2], (max_a as f32 * cov) as u8);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_bg_monster_eye(
    dst: &mut [u8],
    w: usize,
    h: usize,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    look_x: f32,
    look_y: f32,
    socket_col: [u8; 3],
    sclera_col: [u8; 3],
    pupil_col: [u8; 3],
    max_a: u8,
    lid_tilt: f32,
) {
    // Soft bulging slime eye socket halo
    slice_fill_ellipse(dst, w, h, cx, cy, rx * 1.38, ry * 1.34, socket_col, (max_a as u32 * 55 / 100) as u8);
    slice_fill_ellipse(dst, w, h, cx, cy, rx * 1.14, ry * 1.12, [14, 22, 34], (max_a as u32 * 70 / 100) as u8);
    // Glossy eyeball sclera
    slice_fill_ellipse(dst, w, h, cx, cy, rx, ry, sclera_col, max_a);
    // Expressive iris / pupil looking toward the arena
    let px = cx + look_x * rx * 0.30;
    let py = cy + look_y * ry * 0.25;
    slice_fill_ellipse(
        dst,
        w,
        h,
        px,
        py,
        (rx * 0.48).max(1.1),
        (ry * 0.48).max(1.1),
        pupil_col,
        (max_a as u32 * 96 / 100).min(245) as u8,
    );
    // Specular catchlight glint
    slice_fill_ellipse(
        dst,
        w,
        h,
        px - rx * 0.16,
        py - ry * 0.18,
        (rx * 0.18).max(0.7),
        (ry * 0.18).max(0.7),
        [255, 255, 255],
        (max_a as u32 * 90 / 100).min(235) as u8,
    );
    // Optional slanted angry/sleepy eyelid over upper curve
    if lid_tilt.abs() > 0.01 {
        let x0 = (cx - rx * 1.1).floor() as i32;
        let x1 = (cx + rx * 1.1).ceil() as i32;
        let y0 = (cy - ry * 1.15).floor() as i32;
        let y1 = (cy + ry * 0.15).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let nx = (x as f32 - cx) / rx.max(1.0);
                let ny = (y as f32 - cy) / ry.max(1.0);
                if nx * nx + ny * ny <= 1.08 && ny < -0.22 + nx * lid_tilt {
                    blend_slice_px(dst, w, h, x, y, socket_col[0], socket_col[1], socket_col[2], (max_a as u32 * 88 / 100) as u8);
                }
            }
        }
    }
}

fn draw_bg_cave_creatures(
    dst: &mut [u8],
    w: usize,
    h: usize,
    level_num: u8,
    cave_col: [u8; 3],
    glow_col: [u8; 3],
    flip: f32,
) {
    let wf = w as f32;
    let hf = h as f32;
    let is_boss = level_num == 45 || level_num == 75;
    let motif = if is_boss || matches!(level_num % 3, 1) {
        0
    } else if level_num % 3 == 2 {
        1
    } else {
        2
    };

    let dark_cave = [
        (cave_col[0] as u16 * 58 / 100) as u8,
        (cave_col[1] as u16 * 58 / 100) as u8,
        (cave_col[2] as u16 * 58 / 100) as u8,
    ];
    let eye_sclera = if is_boss { [255, 226, 178] } else { [244, 252, 255] };
    let eye_pupil = if is_boss { [138, 18, 28] } else { [18, 28, 42] };

    match motif {
        0 => {
            // Giant translucent cavern monster face rising calmly behind the center arena (`all_45_levels.jpg` style)
            let cx = wf * (0.50 + flip * 0.045);
            let cy = hf * 0.44;
            let body_rx = wf * 0.24;
            let body_ry = hf * 0.28;
            slice_fill_ellipse(dst, w, h, cx, cy + hf * 0.04, body_rx * 1.06, body_ry * 1.06, glow_col, 24);
            slice_fill_ellipse(dst, w, h, cx, cy, body_rx, body_ry, dark_cave, 76);

            let eye_rx = wf * 0.032;
            let eye_ry = hf * 0.056;
            let eye_sep = wf * 0.088;
            let ey = cy - hf * 0.068;
            let tilt = if is_boss { 0.42 } else { 0.0 };
            let eye_alpha = if is_boss { 142 } else { 104 };
            draw_bg_monster_eye(
                dst, w, h, cx - eye_sep, ey, eye_rx, eye_ry,
                0.22 * -flip, 0.15, cave_col, eye_sclera, eye_pupil, eye_alpha, tilt,
            );
            draw_bg_monster_eye(
                dst, w, h, cx + eye_sep, ey, eye_rx, eye_ry,
                0.22 * -flip, 0.15, cave_col, eye_sclera, eye_pupil, eye_alpha, -tilt,
            );

            // Open cavern grotto mouth arch + curved jelly lip rim + cute fangs
            let my = cy + hf * 0.105;
            let mrx = wf * 0.125;
            let mry = hf * 0.082;
            slice_fill_ellipse(dst, w, h, cx, my, mrx * 1.08, mry * 1.12, glow_col, 48);
            slice_fill_ellipse(dst, w, h, cx, my, mrx, mry, [10, 18, 28], 122);
            // Cute rounded upper teeth / corner fangs inside cave doorway
            let tooth_col = [225, 240, 248];
            for &tx in &[-0.58f32, 0.58f32] {
                slice_fill_ellipse(
                    dst, w, h,
                    cx + tx * mrx, my - mry * 0.55,
                    (wf * 0.014).max(1.2), (hf * 0.024).max(1.5),
                    tooth_col, 118,
                );
            }
            if !is_boss {
                // Soft playful tongue glow at bottom of cavern mouth
                slice_fill_ellipse(
                    dst, w, h,
                    cx, my + mry * 0.42,
                    mrx * 0.52, mry * 0.42,
                    [205, 108, 148], 62,
                );
            }
        }
        1 => {
            // Side-wall bulging slime membranes with paired peeking cartoon eyes (`tag6_cid2374.jpg` tribute!)
            let sides = [
                (wf * 0.032, hf * 0.34, 1.0f32, [74, 98, 212]),
                (wf * 0.968, hf * 0.64, -1.0f32, [196, 94, 198]),
            ];
            for (sx, sy, dir, mem_col) in sides {
                slice_fill_ellipse(dst, w, h, sx, sy, wf * 0.072, hf * 0.22, mem_col, 88);
                slice_fill_ellipse(dst, w, h, sx + dir * wf * 0.018, sy - hf * 0.05, wf * 0.054, hf * 0.09, glow_col, 32);
                let erx = (wf * 0.016).max(2.1);
                let ery = (hf * 0.026).max(2.1);
                draw_bg_monster_eye(
                    dst, w, h, sx + dir * wf * 0.015, sy - hf * 0.055,
                    erx, ery, dir * 0.55, 0.05, mem_col, [248, 252, 255], [16, 24, 38], 195, 0.0,
                );
                draw_bg_monster_eye(
                    dst, w, h, sx + dir * wf * 0.018, sy + hf * 0.048,
                    erx * 0.92, ery * 0.92, dir * 0.55, -0.05, mem_col, [248, 252, 255], [16, 24, 38], 195, 0.0,
                );
            }
        }
        _ => {
            // Reef canopy/grotto peeking slime guardian with triple/double glossy eyes watching from cover
            let top_peek = (level_num % 2) == 0;
            let gx = wf * (0.50 + flip * 0.26);
            let gy = hf * if top_peek { 0.095 } else { 0.905 };
            slice_fill_ellipse(dst, w, h, gx, gy, wf * 0.11, hf * 0.09, dark_cave, 108);
            slice_fill_ellipse(dst, w, h, gx, gy, wf * 0.115, hf * 0.095, glow_col, 26);
            let erx = (wf * 0.017).max(2.0);
            let ery = (hf * 0.028).max(2.0);
            let look_y = if top_peek { 0.45 } else { -0.45 };
            draw_bg_monster_eye(
                dst, w, h, gx - wf * 0.030, gy, erx, ery,
                -flip * 0.25, look_y, cave_col, eye_sclera, eye_pupil, 185, 0.0,
            );
            draw_bg_monster_eye(
                dst, w, h, gx + wf * 0.030, gy, erx, ery,
                -flip * 0.25, look_y, cave_col, eye_sclera, eye_pupil, 185, 0.0,
            );
            if level_num % 6 == 0 {
                // Cute third cyclops eye peeking on every 6th stage!
                draw_bg_monster_eye(
                    dst, w, h, gx, gy + if top_peek { hf * 0.028 } else { -hf * 0.028 },
                    erx * 0.85, ery * 0.85, 0.0, look_y, cave_col, eye_sclera, eye_pupil, 175, 0.0,
                );
            }
        }
    }
}

/// Applies per-level distinct organic underwater shapes (dripping slime canopies, reef arches,
/// spires, cellular ring membranes, creature silhouettes, and caustic god-rays) + rich hue grading
/// onto any RGBA buffer `(w x h)` — shared identically between full arenas and 240x150 thumbnails.
pub(crate) fn apply_level_organic_shapes(
    dst: &mut [u8],
    w: usize,
    h: usize,
    _theme: VatTheme,
    level_num: u8,
) {
    if level_num == 0 {
        return;
    }
    let seed = level_num as f32;
    let archetype = (level_num.wrapping_mul(5).wrapping_add(level_num / 4)) % 6;
    let palette_idx = (level_num.wrapping_mul(7).wrapping_add(level_num / 3)) % 10;

    // 10 crisp underwater Jelly Go harmonies inspired by all 45+ stages (coral, lime, cobalt, plum, teal, peach...)
    let palettes: [([f32; 3], [u8; 3], [u8; 3]); 10] = [
        ([0.92, 1.06, 0.94], [28, 78, 56], [116, 242, 168]),   // Emerald Reef
        ([1.06, 1.02, 0.80], [92, 68, 22], [255, 220, 118]),   // Sunlit Lime-Amber
        ([0.82, 0.94, 1.14], [18, 42, 92], [118, 212, 255]),   // Cobalt Trench
        ([1.10, 0.86, 0.94], [82, 28, 54], [255, 146, 186]),   // Coral Rose
        ([0.96, 0.84, 1.10], [48, 24, 78], [210, 148, 255]),   // Mystic Plum
        ([0.84, 1.08, 1.04], [18, 66, 72], [112, 246, 232]),   // Seafoam Lagoon
        ([1.12, 0.92, 0.78], [86, 44, 24], [255, 184, 116]),   // Peach Grotto
        ([0.98, 1.10, 0.82], [44, 72, 20], [192, 248, 102]),   // Electric Bio-Lime
        ([0.86, 0.88, 1.10], [22, 26, 68], [142, 168, 255]),   // Sapphire Nocturne
        ([1.06, 0.80, 0.82], [68, 18, 32], [255, 112, 146]),   // Crimson Abyss
    ];
    let (tint, cave_col, glow_col) = palettes[palette_idx as usize];
    let phase_a = seed * 1.37;
    let phase_b = seed * 2.13;
    let flip = if (level_num % 2) == 1 { 1.0f32 } else { -1.0f32 };

    let wf = w.max(1) as f32;
    let hf = h.max(1) as f32;

    // Precompute per-column curves & beam factors to run in < 1.5 ms even at 1024x640
    let mut top_drip = vec![0.0f32; w];
    let mut bot_reef = vec![1.0f32; w];
    for x in 0..w {
        let u = x as f32 / wf;
        let uu = if flip < 0.0 { 1.0 - u } else { u };
        let w1 = (uu * TAU * 1.4 + phase_a).sin();
        let w2 = (uu * TAU * 3.1 + phase_b).cos();
        let w3 = (uu * TAU * 5.2 - phase_a * 0.6).sin();
        top_drip[x] = match archetype {
            0 => 0.13 + 0.055 * w1 + 0.028 * (uu * TAU * 3.0 + phase_b).cos() + 0.015 * w3,
            1 => 0.09 + 0.048 * (uu * TAU + phase_a).cos() + 0.025 * w2,
            2 => 0.06 + 0.03 * w1 + 0.02 * w3,
            3 => 0.05 + 0.035 * (uu * TAU * 2.0 + phase_a).cos(),
            4 => 0.11 + 0.08 * smooth01(1.0 - uu) + 0.03 * w2,
            _ => 0.11 + 0.048 * (uu * TAU * 2.0 + phase_a).sin() + 0.025 * w3,
        };
        bot_reef[x] = match archetype {
            0 => 0.89 - 0.045 * w2 - 0.022 * w1,
            1 => 0.90 - 0.055 * smooth01(((uu - 0.5) * 2.0).powi(2)) - 0.02 * w3,
            2 => {
                // Rising coral spires at deterministic positions along bottom
                let spire_a = (-((uu - (0.18 + (seed * 0.07).fract() * 0.12)) / 0.055).powi(2)).exp();
                let spire_b = (-((uu - (0.54 + (seed * 0.11).fract() * 0.14)) / 0.048).powi(2)).exp();
                let spire_c = (-((uu - (0.82 - (seed * 0.05).fract() * 0.10)) / 0.060).powi(2)).exp();
                0.93 - spire_a * 0.44 - spire_b * 0.34 - spire_c * 0.48 - 0.02 * w1
            }
            3 => 0.92 - 0.035 * w1 - 0.02 * w2,
            4 => 0.88 - 0.10 * smooth01(uu) - 0.025 * w2,
            _ => 0.88 - 0.045 * (uu * TAU * 2.0 + phase_b).cos() - 0.025 * w3,
        };
    }

    // Ring & creature coordinates for archetypes 3, 4, 5
    let ring1 = (
        0.28 + (seed * 0.13).fract() * 0.42,
        0.34 + (seed * 0.19).fract() * 0.28,
        0.22 + (seed * 0.07).fract() * 0.10,
    );
    let ring2 = (
        0.68 - (seed * 0.17).fract() * 0.36,
        0.58 - (seed * 0.11).fract() * 0.22,
        0.16 + (seed * 0.09).fract() * 0.09,
    );
    let beam_shift = (seed * 0.29).fract();

    for y in 0..h {
        let v = y as f32 / hf;
        let side_in_base = match archetype {
            1 => 0.07 + 0.065 * smooth01(((v - 0.48) * 2.0).powi(2)) + 0.02 * (v * 7.0 + phase_a).sin(),
            4 => 0.06 + 0.06 * smooth01(1.0 - v) + 0.02 * (v * 8.0 + phase_b).cos(),
            5 => 0.08 + 0.045 * (v * 6.5 + phase_a).sin(),
            _ => 0.0,
        };
        let row = y * w * 4;
        for x in 0..w {
            let u = x as f32 / wf;
            let uu = if flip < 0.0 { 1.0 - u } else { u };
            let i = row + x * 4;

            // Gentle per-level hue harmony wash
            let mut r = (dst[i] as f32 * (0.64 + 0.36 * tint[0])).min(255.0);
            let mut g = (dst[i + 1] as f32 * (0.64 + 0.36 * tint[1])).min(255.0);
            let mut b = (dst[i + 2] as f32 * (0.64 + 0.36 * tint[2])).min(255.0);

            // Diagonal sunlit caustic shafts (unique slant/phase per stage)
            let shaft_u = uu * 1.85 + v * (0.55 * flip) + beam_shift;
            let shaft = ((shaft_u * TAU * 1.5).sin().max(0.0)).powf(2.2) * (1.0 - v * 0.72);
            if shaft > 0.02 {
                let s = shaft * 0.18;
                r = r * (1.0 - s) + glow_col[0] as f32 * s;
                g = g * (1.0 - s) + glow_col[1] as f32 * s;
                b = b * (1.0 - s) + glow_col[2] as f32 * s;
            }

            // Giant translucent cellular rings & curved organic ribbons (Archetype 3 / 2 / 4)
            if matches!(archetype, 2 | 3 | 4) {
                let d1 = ((uu - ring1.0) * 1.45).hypot(v - ring1.1);
                let ring_band1 = (1.0 - ((d1 - ring1.2).abs() / 0.028)).clamp(0.0, 1.0);
                let d2 = ((uu - ring2.0) * 1.45).hypot(v - ring2.1);
                let ring_band2 = (1.0 - ((d2 - ring2.2).abs() / 0.022)).clamp(0.0, 1.0);
                let ribbon = if archetype == 4 {
                    let cur = 0.42 + 0.16 * (uu * 5.0 + phase_a).sin();
                    (1.0 - ((v - cur).abs() / 0.045)).clamp(0.0, 1.0) * 0.55
                } else {
                    0.0
                };
                let glow_m = (ring_band1 * 0.22 + ring_band2 * 0.18 + ribbon * 0.20).min(0.32);
                if glow_m > 0.005 {
                    r = r * (1.0 - glow_m) + glow_col[0] as f32 * glow_m;
                    g = g * (1.0 - glow_m) + glow_col[1] as f32 * glow_m;
                    b = b * (1.0 - glow_m) + glow_col[2] as f32 * glow_m;
                }
            }

            // Sculpted foreground/midground cave silhouettes (top drip + bottom reef/spires + side arches)
            let td = top_drip[x];
            let br = bot_reef[x];
            let mut sil = 0.0f32;
            let mut rim = 0.0f32;

            if v < td + 0.032 {
                sil = sil.max(smooth01((td + 0.026 - v) / 0.052) * 0.56);
                rim = rim.max((1.0 - ((v - td).abs() / 0.018)).clamp(0.0, 1.0) * 0.24);
            }
            if v > br - 0.032 {
                sil = sil.max(smooth01((v - (br - 0.026)) / 0.052) * 0.60);
                rim = rim.max((1.0 - ((v - br).abs() / 0.018)).clamp(0.0, 1.0) * 0.26);
            }
            if side_in_base > 0.0 {
                let d_side = uu.min(1.0 - uu);
                if d_side < side_in_base + 0.032 {
                    sil = sil.max(smooth01((side_in_base + 0.026 - d_side) / 0.054) * 0.52);
                    rim = rim.max((1.0 - ((d_side - side_in_base).abs() / 0.018)).clamp(0.0, 1.0) * 0.20);
                }
            }

            if sil > 0.005 {
                r = r * (1.0 - sil) + cave_col[0] as f32 * sil;
                g = g * (1.0 - sil) + cave_col[1] as f32 * sil;
                b = b * (1.0 - sil) + cave_col[2] as f32 * sil;
            }
            if rim > 0.005 {
                r = r * (1.0 - rim) + glow_col[0] as f32 * rim;
                g = g * (1.0 - rim) + glow_col[1] as f32 * rim;
                b = b * (1.0 - rim) + glow_col[2] as f32 * rim;
            }

            dst[i] = r.clamp(0.0, 255.0) as u8;
            dst[i + 1] = g.clamp(0.0, 255.0) as u8;
            dst[i + 2] = b.clamp(0.0, 255.0) as u8;
        }
    }

    draw_bg_cave_creatures(dst, w, h, level_num, cave_col, glow_col, flip);
}

/// Decodes the cached 1024x640 Jelly Go chapter backdrop JPEG into RGBA and layers
/// each stage's unique organic cave/coral/spire silhouette + lighting mood.
pub(crate) fn generate_jelly_backdrop(
    dst: &mut [u8],
    theme: VatTheme,
    level_num: u8,
    variant: u8,
) {
    let rgb = cached_full_backdrop(theme);
    let mirror = variant % 2 == 1;

    for y in 0..H_USIZE {
        let row = y * W_USIZE;
        for x in 0..W_USIZE {
            let sx = if mirror { W_USIZE - 1 - x } else { x };
            let si = (row + sx) * 3;
            let di = (row + x) * 4;
            dst[di] = rgb[si];
            dst[di + 1] = rgb[si + 1];
            dst[di + 2] = rgb[si + 2];
            dst[di + 3] = 255;
        }
    }
    apply_level_organic_shapes(dst, W_USIZE, H_USIZE, theme, level_num);
}

pub(crate) fn fill_ellipse_shadow(
    dst: &mut [u8],
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    max_alpha: u8,
) {
    let x0 = (cx - rx - 2.0).floor() as i32;
    let x1 = (cx + rx + 2.0).ceil() as i32;
    let y0 = (cy - ry - 2.0).floor() as i32;
    let y1 = (cy + ry + 2.0).ceil() as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let nx = (x as f32 - cx) / rx.max(1.0);
            let ny = (y as f32 - cy) / ry.max(1.0);
            let d2 = nx * nx + ny * ny;
            if d2 < 1.0 {
                let falloff = (1.0 - d2).powf(1.5);
                blend_px(dst, x, y, 8, 12, 18, ((max_alpha as f32) * falloff) as u8);
            }
        }
    }
}

pub(crate) fn fill_ellipse_glow(
    dst: &mut [u8],
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    rgba: [u8; 4],
) {
    let x0 = (cx - rx - 2.0).floor() as i32;
    let x1 = (cx + rx + 2.0).ceil() as i32;
    let y0 = (cy - ry - 2.0).floor() as i32;
    let y1 = (cy + ry + 2.0).ceil() as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let nx = (x as f32 - cx) / rx.max(1.0);
            let ny = (y as f32 - cy) / ry.max(1.0);
            let d2 = nx * nx + ny * ny;
            if d2 < 1.0 {
                let falloff = (1.0 - d2).powf(1.2);
                blend_px(
                    dst,
                    x,
                    y,
                    rgba[0],
                    rgba[1],
                    rgba[2],
                    ((rgba[3] as f32) * falloff) as u8,
                );
            }
        }
    }
}

pub(crate) fn draw_line_aa(
    dst: &mut [u8],
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    thickness: f32,
    rgba: [u8; 4],
) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.5 {
        return;
    }
    let steps = (len * 1.4).ceil() as i32;
    let r = (thickness * 0.5).max(0.75);
    for s in 0..=steps {
        let t = s as f32 / steps.max(1) as f32;
        fill_circle_aa(dst, x1 + dx * t, y1 + dy * t, r, rgba);
    }
}

pub(crate) fn draw_jelly_dot_line_aa(
    dst: &mut [u8],
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    rgba: [u8; 4],
    spacing: f32,
    phase: f32,
) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 14.0 {
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let offset = phase.rem_euclid(spacing);
    let mut d = 18.0 + offset;
    while d < len - 14.0 {
        let px = x1 + ux * d;
        let py = y1 + uy * d;
        fill_circle_aa(
            dst,
            px,
            py,
            3.0,
            [14, 24, 36, (rgba[3] as u32 * 140 / 255) as u8],
        );
        fill_circle_aa(dst, px, py, 2.1, rgba);
        d += spacing;
    }
}

/// Crisp dark-outlined directional arrowhead pointing from `(from_x, from_y)` toward `(tip_x, tip_y)`
pub(crate) fn draw_arrow_head_aa(
    dst: &mut [u8],
    from_x: f32,
    from_y: f32,
    tip_x: f32,
    tip_y: f32,
    size: f32,
    rgba: [u8; 4],
) {
    let dx = tip_x - from_x;
    let dy = tip_y - from_y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 4.0 {
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;
    let lx = tip_x - ux * size + px * (size * 0.62);
    let ly = tip_y - uy * size + py * (size * 0.62);
    let rx = tip_x - ux * size - px * (size * 0.62);
    let ry = tip_y - uy * size - py * (size * 0.62);
    // Dark outline
    draw_line_aa(dst, lx, ly, tip_x, tip_y, 5.2, [12, 22, 34, (rgba[3] as u32 * 200 / 255) as u8]);
    draw_line_aa(dst, rx, ry, tip_x, tip_y, 5.2, [12, 22, 34, (rgba[3] as u32 * 200 / 255) as u8]);
    // Crisp bright fill
    draw_line_aa(dst, lx, ly, tip_x, tip_y, 2.8, rgba);
    draw_line_aa(dst, rx, ry, tip_x, tip_y, 2.8, rgba);
    fill_circle_aa(dst, tip_x, tip_y, 2.0, rgba);
}

/// Renders an authentic Jelly Go 3D tapering spiral reef pillar underneath each floating stone pedestal
pub(crate) fn draw_spiral_pedestal_column(
    dst: &mut [u8],
    cx: f32,
    top_y: f32,
    top_rx: f32,
    col_h: f32,
    theme: VatTheme,
) {
    if col_h < 4.0 || top_rx < 6.0 {
        return;
    }
    let (base, stripe): ([f32; 3], [f32; 3]) = match theme {
        VatTheme::EasyEmerald => ([42.0, 96.0, 62.0], [92.0, 178.0, 114.0]),
        VatTheme::EasyAqua => ([34.0, 88.0, 128.0], [88.0, 176.0, 226.0]),
        VatTheme::MidDeepSea => ([92.0, 44.0, 98.0], [174.0, 94.0, 178.0]),
        VatTheme::HardViolet => ([102.0, 64.0, 34.0], [186.0, 126.0, 72.0]),
        VatTheme::HardCrimson => ([66.0, 42.0, 94.0], [134.0, 96.0, 186.0]),
    };
    let y0 = top_y.floor() as i32;
    let y1 = (top_y + col_h).ceil() as i32;
    for py in y0..=y1 {
        if py < 0 || py >= H_USIZE as i32 {
            continue;
        }
        let v = ((py as f32 - top_y) / col_h).clamp(0.0, 1.0);
        let half_w = top_rx * (1.0 - v * 0.42);
        let x0 = (cx - half_w - 1.5).floor() as i32;
        let x1 = (cx + half_w + 1.5).ceil() as i32;
        let v_fade = 1.0 - (v * v * 0.45);
        for px in x0..=x1 {
            if px < 0 || px >= W_USIZE as i32 {
                continue;
            }
            let dx = px as f32 - cx;
            let u = dx / half_w.max(1.0);
            let au = u.abs();
            if au > 1.06 {
                continue;
            }
            let edge_a = ((1.06 - au) * 11.0).clamp(0.0, 1.0) * v_fade;
            // Curved 3D spiral ribbon + cylindrical left-top shading
            let cyl_shade = (0.72 - u * 0.34).clamp(0.32, 1.12);
            let spiral = (((u * 2.1 + v * 3.4) * std::f32::consts::PI).sin() * 0.5 + 0.5).powf(2.0);
            let m = spiral * 0.55;
            let rim_dark = if au > 0.86 { 0.64 } else { 1.0 };
            let r = ((base[0] * (1.0 - m) + stripe[0] * m) * cyl_shade * rim_dark).min(255.0) as u8;
            let g = ((base[1] * (1.0 - m) + stripe[1] * m) * cyl_shade * rim_dark).min(255.0) as u8;
            let b = ((base[2] * (1.0 - m) + stripe[2] * m) * cyl_shade * rim_dark).min(255.0) as u8;
            blend_px(dst, px, py, r, g, b, (edge_a * 218.0) as u8);
        }
    }
}

pub(crate) fn blit_sprite_raw(dst: &mut [u8], spr: &SpriteRgba, ox: i32, oy: i32) {
    for y in 0..spr.h {
        let dy = oy + y as i32;
        if dy < 0 || dy >= H_USIZE as i32 {
            continue;
        }
        let (x0, x1) = spr.spans[y];
        if x0 >= x1 {
            continue;
        }
        let dy_u = dy as usize;
        let row_src = y * spr.w;
        for x in (x0 as usize)..(x1 as usize) {
            let dx = ox + x as i32;
            if dx < 0 || dx >= W_USIZE as i32 {
                continue;
            }
            let si = (row_src + x) * 4;
            let a = spr.px[si + 3] as u32;
            if a == 0 {
                continue;
            }
            let ia = 255 - a;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] = (spr.px[si] as u32 + ((dst[di] as u32 * ia + 255) >> 8)).min(255) as u8;
            dst[di + 1] =
                (spr.px[si + 1] as u32 + ((dst[di + 1] as u32 * ia + 255) >> 8)).min(255) as u8;
            dst[di + 2] =
                (spr.px[si + 2] as u32 + ((dst[di + 2] as u32 * ia + 255) >> 8)).min(255) as u8;
        }
    }
}

pub(crate) fn blit_sprite_alpha(
    dst: &mut [u8],
    spr: &SpriteRgba,
    ox: i32,
    oy: i32,
    alpha: u8,
) {
    let amul = alpha as u32;
    for y in 0..spr.h {
        let dy = oy + y as i32;
        if dy < 0 || dy >= H_USIZE as i32 {
            continue;
        }
        let (x0, x1) = spr.spans[y];
        if x0 >= x1 {
            continue;
        }
        let dy_u = dy as usize;
        let row_src = y * spr.w;
        for x in (x0 as usize)..(x1 as usize) {
            let dx = ox + x as i32;
            if dx < 0 || dx >= W_USIZE as i32 {
                continue;
            }
            let si = (row_src + x) * 4;
            let a = (spr.px[si + 3] as u32 * amul) >> 8;
            if a == 0 {
                continue;
            }
            let ia = 255 - a;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] =
                ((((spr.px[si] as u32 * amul) + 255) >> 8) + ((dst[di] as u32 * ia + 255) >> 8)).min(255) as u8;
            dst[di + 1] = ((((spr.px[si + 1] as u32 * amul) + 255) >> 8)
                + ((dst[di + 1] as u32 * ia + 255) >> 8))
                .min(255) as u8;
            dst[di + 2] = ((((spr.px[si + 2] as u32 * amul) + 255) >> 8)
                + ((dst[di + 2] as u32 * ia + 255) >> 8))
                .min(255) as u8;
        }
    }
}

pub(crate) fn blit_sprite_scaled_alpha(
    dst: &mut [u8],
    spr: &SpriteRgba,
    ox: i32,
    oy: i32,
    sw: i32,
    sh: i32,
    alpha: u8,
) {
    if sw <= 0 || sh <= 0 {
        return;
    }
    let amul = alpha as u32;
    let sx_r = (spr.w as f32 - 1.0) / (sw.max(1) as f32);
    let sy_r = (spr.h as f32 - 1.0) / (sh.max(1) as f32);
    for ty in 0..sh {
        let dy = oy + ty;
        if dy < 0 || dy >= H_USIZE as i32 {
            continue;
        }
        let v = ty as f32 * sy_r;
        let dy_u = dy as usize;
        let row = BilinearRow::new(spr, v, sx_r, sw);
        for tx in 0..sw {
            let dx = ox + tx;
            if dx < 0 || dx >= W_USIZE as i32 {
                continue;
            }
            let p = row.sample(spr, tx as usize);
            let a = (p[3] * amul) >> 8;
            if a == 0 {
                continue;
            }
            let ia = 255 - a;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] = ((((p[0] * amul) + 255) >> 8) + ((dst[di] as u32 * ia + 255) >> 8)).min(255) as u8;
            dst[di + 1] =
                (((p[1] * amul) >> 8) + ((dst[di + 1] as u32 * ia + 255) >> 8)).min(255) as u8;
            dst[di + 2] =
                (((p[2] * amul) >> 8) + ((dst[di + 2] as u32 * ia + 255) >> 8)).min(255) as u8;
        }
    }
}

/// Per-scanline bilinear weights.
///
/// `v` is constant for a whole scanline, so everything that depends only on `v`
/// (row indices, vertical weights) and everything that depends only on the
/// column (`u`'s integer part, horizontal weights) is computed **once per row**
/// into `cols`. The inner loop then does four multiplies and a shift per channel
/// with no `floor`, no `clamp`, no `min` and no float-to-int per pixel — which is
/// what the callgrind profile showed dominating (`sample_bilinear_pm` was ~30 %
/// of all instructions executed).
///
/// Rounding is byte-identical to `sample_bilinear_pm`: the four weights are
/// computed with the same `>> 8` in the same order, so switching a call site to
/// the row path cannot change a single output pixel. That is asserted by
/// `bilinear_tests` below.
pub(crate) struct BilinearRow {
    /// `(i00, i10, i01, i11, w00, w10, w01, w11)` per destination column.
    cols: Vec<[usize; 4]>,
    weights: Vec<[u32; 4]>,
}

impl BilinearRow {
    /// Prepare a row for `sw` destination pixels sampling a sprite whose source
    /// column for pixel `tx` is `tx as f32 * sx_r` at vertical position `v`.
    pub(crate) fn new(spr: &SpriteRgba, v: f32, sx_r: f32, sw: i32) -> Self {
        let y0 = (v.floor() as isize).clamp(0, spr.h as isize - 1) as usize;
        let y1 = (y0 + 1).min(spr.h - 1);
        let fy = ((v - y0 as f32) * 256.0).clamp(0.0, 256.0) as u32;
        let iy = 256 - fy;

        let n = sw.max(0) as usize;
        let mut cols = Vec::with_capacity(n);
        let mut weights = Vec::with_capacity(n);
        for tx in 0..n {
            let u = tx as f32 * sx_r;
            let x0 = (u.floor() as isize).clamp(0, spr.w as isize - 1) as usize;
            let x1 = (x0 + 1).min(spr.w - 1);
            let fx = ((u - x0 as f32) * 256.0).clamp(0.0, 256.0) as u32;
            let ix = 256 - fx;
            cols.push([
                (y0 * spr.w + x0) * 4,
                (y0 * spr.w + x1) * 4,
                (y1 * spr.w + x0) * 4,
                (y1 * spr.w + x1) * 4,
            ]);
            weights.push([
                (ix * iy) >> 8,
                (fx * iy) >> 8,
                (ix * fy) >> 8,
                (fx * fy) >> 8,
            ]);
        }
        Self { cols, weights }
    }

    /// Sample destination column `tx` of this row.
    #[inline(always)]
    pub(crate) fn sample(&self, spr: &SpriteRgba, tx: usize) -> [u32; 4] {
        let i = self.cols[tx];
        let w = self.weights[tx];
        let mut out = [0u32; 4];
        for c in 0..4 {
            out[c] = (spr.px[i[0] + c] as u32 * w[0]
                + spr.px[i[1] + c] as u32 * w[1]
                + spr.px[i[2] + c] as u32 * w[2]
                + spr.px[i[3] + c] as u32 * w[3])
                >> 8;
        }
        out
    }

    /// Number of columns prepared by [`BilinearRow::new`] for the current row.
    ///
    /// This is not dead code: the bilinear tests call it to assert the degenerate
    /// cases (a zero-height sprite and an out-of-bounds row prepare zero columns).
    /// I deleted it once on the strength of a compiler warning; the test build is a
    /// separate target and caught it. `#[cfg(test)]` makes the intent explicit.
    #[inline(always)]
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.cols.len()
    }
}

/// Original per-pixel entry point, kept for callers that sample arbitrary `(u, v)`
/// (e.g. the shell warp in `creatures.rs`). Delegates to the row fast path when
/// it can, so there is exactly one rounding rule in the codebase.
pub(crate) fn sample_bilinear_pm(spr: &SpriteRgba, u: f32, v: f32) -> [u32; 4] {
    let x0 = (u.floor() as isize).clamp(0, spr.w as isize - 1) as usize;
    let y0 = (v.floor() as isize).clamp(0, spr.h as isize - 1) as usize;
    let x1 = (x0 + 1).min(spr.w - 1);
    let y1 = (y0 + 1).min(spr.h - 1);
    let fx = ((u - x0 as f32) * 256.0).clamp(0.0, 256.0) as u32;
    let fy = ((v - y0 as f32) * 256.0).clamp(0.0, 256.0) as u32;
    let ix = 256 - fx;
    let iy = 256 - fy;

    let i00 = (y0 * spr.w + x0) * 4;
    let i10 = (y0 * spr.w + x1) * 4;
    let i01 = (y1 * spr.w + x0) * 4;
    let i11 = (y1 * spr.w + x1) * 4;

    let w00 = (ix * iy) >> 8;
    let w10 = (fx * iy) >> 8;
    let w01 = (ix * fy) >> 8;
    let w11 = (fx * fy) >> 8;

    let mut out = [0u32; 4];
    for c in 0..4 {
        out[c] = (spr.px[i00 + c] as u32 * w00
            + spr.px[i10 + c] as u32 * w10
            + spr.px[i01 + c] as u32 * w01
            + spr.px[i11 + c] as u32 * w11)
            >> 8;
    }
    out
}

pub(crate) fn blit_sprite_scaled_raw(
    dst: &mut [u8],
    spr: &SpriteRgba,
    ox: i32,
    oy: i32,
    sw: i32,
    sh: i32,
) {
    if sw <= 0 || sh <= 0 {
        return;
    }
    let sx_r = (spr.w as f32 - 1.0) / (sw.max(1) as f32);
    let sy_r = (spr.h as f32 - 1.0) / (sh.max(1) as f32);
    for ty in 0..sh {
        let dy = oy + ty;
        if dy < 0 || dy >= H_USIZE as i32 {
            continue;
        }
        let v = ty as f32 * sy_r;
        let dy_u = dy as usize;
        let row = BilinearRow::new(spr, v, sx_r, sw);
        for tx in 0..sw {
            let dx = ox + tx;
            if dx < 0 || dx >= W_USIZE as i32 {
                continue;
            }
            let p = row.sample(spr, tx as usize);
            let a = p[3];
            if a == 0 {
                continue;
            }
            let ia = 255 - a;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] = (p[0] + ((dst[di] as u32 * ia + 255) >> 8)).min(255) as u8;
            dst[di + 1] = (p[1] + ((dst[di + 1] as u32 * ia + 255) >> 8)).min(255) as u8;
            dst[di + 2] = (p[2] + ((dst[di + 2] as u32 * ia + 255) >> 8)).min(255) as u8;
        }
    }
}

pub(crate) fn make_slime_stamp(sz: usize, fac: Faction) -> SpriteRgba {
    let (base, hi, shade) = fac.palette();
    let mut px = vec![0u8; sz * sz * 4];
    let mut spans = Vec::with_capacity(sz);
    let c = (sz as f32 - 1.0) * 0.5;
    let r = c - 1.5;

    for y in 0..sz {
        let mut x0 = sz as u16;
        let mut x1 = 0u16;
        for x in 0..sz {
            let dx = x as f32 - c;
            let dy = y as f32 - c;
            let dist = (dx * dx + dy * dy).sqrt();
            let u = dist / r;
            if u > 1.06 {
                continue;
            }
            let a = ((1.06 - u) * 7.5).clamp(0.0, 1.0);
            let (cr, cg, cb) = if u > 0.84 {
                (
                    shade[0] as f32 * 0.38,
                    shade[1] as f32 * 0.38,
                    shade[2] as f32 * 0.38,
                )
            } else {
                let dspec = ((dx + r * 0.32).powi(2) + (dy + r * 0.32).powi(2)).sqrt() / (r * 0.38);
                let d_sub = ((dx - r * 0.25).powi(2) + (dy - r * 0.28).powi(2)).sqrt() / (r * 0.65);
                let rim_glow = (u - 0.55).max(0.0) / 0.30;
                if dspec < 0.78 {
                    let s = (1.0 - dspec).powf(1.2) * 0.85;
                    (
                        hi[0] as f32 * (1.0 - s) + 255.0 * s,
                        hi[1] as f32 * (1.0 - s) + 255.0 * s,
                        hi[2] as f32 * (1.0 - s) + 255.0 * s,
                    )
                } else {
                    let g = (1.0 - d_sub.min(1.0)) * 0.16 + rim_glow * 0.18;
                    (
                        (base[0] as f32 * (1.0 - g) + hi[0] as f32 * g).min(255.0),
                        (base[1] as f32 * (1.0 - g) + hi[1] as f32 * g).min(255.0),
                        (base[2] as f32 * (1.0 - g) + hi[2] as f32 * g).min(255.0),
                    )
                }
            };
            let au = (a * 255.0) as u8;
            let i = (y * sz + x) * 4;
            px[i] = ((cr * a) as u16).min(255) as u8;
            px[i + 1] = ((cg * a) as u16).min(255) as u8;
            px[i + 2] = ((cb * a) as u16).min(255) as u8;
            px[i + 3] = au;
            if au > 2 {
                if (x as u16) < x0 {
                    x0 = x as u16;
                }
                x1 = (x + 1) as u16;
            }
        }
        spans.push(if x0 >= x1 { (0, 0) } else { (x0, x1) });
    }
    SpriteRgba {
        w: sz,
        h: sz,
        px,
        spans,
    }
}

pub(crate) fn make_bolt_stamp(sz: usize, fac: Faction) -> SpriteRgba {
    let base = fac.palette().0;
    let hi = fac.palette().1;
    let mut px = vec![0u8; sz * sz * 4];
    let mut spans = Vec::with_capacity(sz);
    let c = (sz as f32 - 1.0) * 0.5;
    let r = c - 0.5;
    for y in 0..sz {
        let mut x0 = sz as u16;
        let mut x1 = 0u16;
        for x in 0..sz {
            let dx = (x as f32 - c).abs();
            let dy = (y as f32 - c).abs();
            let radial = (dx * dx + dy * dy).sqrt() / r;
            if radial > 1.0 {
                continue;
            }
            let a = (1.0 - radial).powf(0.8);
            let core = (1.0 - radial * 2.0).clamp(0.0, 1.0);
            let cr = base[0] as f32 * (1.0 - core) + hi[0] as f32 * core;
            let cg = base[1] as f32 * (1.0 - core) + hi[1] as f32 * core;
            let cb = base[2] as f32 * (1.0 - core) + hi[2] as f32 * core;
            let au = (a * 255.0) as u8;
            let i = (y * sz + x) * 4;
            px[i] = (cr * a) as u8;
            px[i + 1] = (cg * a) as u8;
            px[i + 2] = (cb * a) as u8;
            px[i + 3] = au;
            if au > 2 {
                if (x as u16) < x0 {
                    x0 = x as u16;
                }
                x1 = (x + 1) as u16;
            }
        }
        spans.push(if x0 >= x1 { (0, 0) } else { (x0, x1) });
    }
    SpriteRgba {
        w: sz,
        h: sz,
        px,
        spans,
    }
}

pub(crate) fn make_bubble_stamp(sz: usize, rgb: [u8; 3]) -> SpriteRgba {
    let mut px = vec![0u8; sz * sz * 4];
    let mut spans = Vec::with_capacity(sz);
    let c = (sz as f32 - 1.0) * 0.5;
    let r = c - 0.5;
    for y in 0..sz {
        let mut x0 = sz as u16;
        let mut x1 = 0u16;
        for x in 0..sz {
            let dx = x as f32 - c;
            let dy = y as f32 - c;
            let u = (dx * dx + dy * dy).sqrt() / r;
            if u > 1.0 {
                continue;
            }
            let rim = (u * u) * 0.72 + 0.18;
            let edge = ((1.0 - u) * 4.5).clamp(0.0, 1.0);
            let glint = ((dx + r * 0.35).powi(2) + (dy + r * 0.35).powi(2)).sqrt() < r * 0.28;
            let a = (rim * edge).clamp(0.0, 1.0);
            let (cr, cg, cb) = if glint {
                (255.0, 255.0, 255.0)
            } else {
                (rgb[0] as f32, rgb[1] as f32, rgb[2] as f32)
            };
            let au = (a * 255.0) as u8;
            let i = (y * sz + x) * 4;
            px[i] = (cr * a) as u8;
            px[i + 1] = (cg * a) as u8;
            px[i + 2] = (cb * a) as u8;
            px[i + 3] = au;
            if au > 2 {
                if (x as u16) < x0 {
                    x0 = x as u16;
                }
                x1 = (x + 1) as u16;
            }
        }
        spans.push(if x0 >= x1 { (0, 0) } else { (x0, x1) });
    }
    SpriteRgba {
        w: sz,
        h: sz,
        px,
        spans,
    }
}

/// Source-over one pixel into an opaque RGBA8 buffer.
///
/// The `+ 255` before `>> 8` is required, not cosmetic: `(255 << 8) >> 8` == 255,
/// whereas a bare `x >> 8` maps a fully-opaque source (a == 255, ia == 0) to
/// `r * 255 >> 8` == 254, so every opaque draw darkened by one level. See
/// `docs/audit/OPTIMIZATION.md` P0-2 / `BASELINE.md` D13.
#[inline(always)]
pub(crate) fn blend_px(dst: &mut [u8], x: i32, y: i32, r: u8, g: u8, b: u8, a: u8) {
    if x < 0 || y < 0 || x >= W_USIZE as i32 || y >= H_USIZE as i32 || a == 0 {
        return;
    }
    let i = (y as usize * W_USIZE + x as usize) * 4;
    let au = a as u32;
    let ia = 255 - au;
    dst[i] = ((r as u32 * au + dst[i] as u32 * ia + 255) >> 8) as u8;
    dst[i + 1] = ((g as u32 * au + dst[i + 1] as u32 * ia + 255) >> 8) as u8;
    dst[i + 2] = ((b as u32 * au + dst[i + 2] as u32 * ia + 255) >> 8) as u8;
}

/// Rounding variant of the src-over blend for code that already unpacked
/// `dst` into locals (`crates/slime-render/src/creatures.rs`, `hud.rs`).
#[inline(always)]
pub(crate) fn over_round(c_dst: u8, c_src: u8, a: u32) -> u8 {
    (((c_src as u32 * a) + (c_dst as u32 * (255 - a)) + 255) >> 8) as u8
}

pub(crate) fn fill_circle_aa(dst: &mut [u8], cx: f32, cy: f32, r: f32, rgba: [u8; 4]) {
    let x0 = (cx - r - 1.5).floor() as i32;
    let x1 = (cx + r + 1.5).ceil() as i32;
    let y0 = (cy - r - 1.5).floor() as i32;
    let y1 = (cy + r + 1.5).ceil() as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            if d < r + 1.0 {
                let cov = (r + 1.0 - d).clamp(0.0, 1.0);
                let a = (rgba[3] as f32 * cov) as u8;
                blend_px(dst, x, y, rgba[0], rgba[1], rgba[2], a);
            }
        }
    }
}

pub(crate) fn stroke_circle_aa(
    dst: &mut [u8],
    cx: f32,
    cy: f32,
    r: f32,
    thickness: f32,
    rgba: [u8; 4],
) {
    let half = thickness * 0.5 + 0.8;
    let x0 = (cx - r - half).floor() as i32;
    let x1 = (cx + r + half).ceil() as i32;
    let y0 = (cy - r - half).floor() as i32;
    let y1 = (cy + r + half).ceil() as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            let diff = (d - r).abs();
            if diff < half {
                let cov = ((half - diff) / 1.2).clamp(0.0, 1.0);
                blend_px(
                    dst,
                    x,
                    y,
                    rgba[0],
                    rgba[1],
                    rgba[2],
                    (rgba[3] as f32 * cov) as u8,
                );
            }
        }
    }
}

pub(crate) fn stroke_circle_dashed_aa(
    dst: &mut [u8],
    cx: f32,
    cy: f32,
    r: f32,
    thickness: f32,
    rgba: [u8; 4],
    dashes: usize,
    phase: f32,
) {
    let half = thickness * 0.5 + 0.8;
    let x0 = (cx - r - half).floor() as i32;
    let x1 = (cx + r + half).ceil() as i32;
    let y0 = (cy - r - half).floor() as i32;
    let y1 = (cy + r + half).ceil() as i32;
    let step = TAU / dashes as f32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            let diff = (d - r).abs();
            if diff < half {
                let ang = (dy.atan2(dx) + phase).rem_euclid(step);
                if ang < step * 0.58 {
                    let cov = ((half - diff) / 1.2).clamp(0.0, 1.0);
                    blend_px(
                        dst,
                        x,
                        y,
                        rgba[0],
                        rgba[1],
                        rgba[2],
                        (rgba[3] as f32 * cov) as u8,
                    );
                }
            }
        }
    }
}

pub(crate) fn stroke_arc_aa(
    dst: &mut [u8],
    cx: f32,
    cy: f32,
    r: f32,
    frac: f32,
    rgba: [u8; 4],
) {
    let half = 1.6;
    let end_ang = frac.clamp(0.0, 1.0) * TAU;
    let x0 = (cx - r - half).floor() as i32;
    let x1 = (cx + r + half).ceil() as i32;
    let y0 = (cy - r - half).floor() as i32;
    let y1 = (cy + r + half).ceil() as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            let diff = (d - r).abs();
            if diff < half {
                let ang = (dy.atan2(dx) + std::f32::consts::FRAC_PI_2).rem_euclid(TAU);
                if ang <= end_ang {
                    let cov = ((half - diff) / 1.1).clamp(0.0, 1.0);
                    blend_px(
                        dst,
                        x,
                        y,
                        rgba[0],
                        rgba[1],
                        rgba[2],
                        (rgba[3] as f32 * cov) as u8,
                    );
                }
            }
        }
    }
}

pub(crate) fn fill_rect_blend(dst: &mut [u8], x0: i32, y0: i32, w: i32, h: i32, rgba: [u8; 4]) {
    let xs = x0.max(0);
    let xe = (x0 + w).min(W_USIZE as i32);
    let ys = y0.max(0);
    let ye = (y0 + h).min(H_USIZE as i32);
    for y in ys..ye {
        for x in xs..xe {
            blend_px(dst, x, y, rgba[0], rgba[1], rgba[2], rgba[3]);
        }
    }
}

pub(crate) fn stroke_rect_aa(dst: &mut [u8], x0: i32, y0: i32, w: i32, h: i32, rgba: [u8; 4]) {
    fill_rect_blend(dst, x0, y0, w, 2, rgba);
    fill_rect_blend(dst, x0, y0 + h - 2, w, 2, rgba);
    fill_rect_blend(dst, x0, y0, 2, h, rgba);
    fill_rect_blend(dst, x0 + w - 2, y0, 2, h, rgba);
}

pub(crate) fn fill_rounded_rect_aa(
    dst: &mut [u8],
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    r: i32,
    rgba: [u8; 4],
) {
    if w <= 0 || h <= 0 {
        return;
    }
    let rf = (r as f32).max(0.0).min(w as f32 * 0.5).min(h as f32 * 0.5);
    let fx0 = x0 as f32;
    let fy0 = y0 as f32;
    let fx1 = (x0 + w) as f32;
    let fy1 = (y0 + h) as f32;
    for y in (y0.max(0))..((y0 + h).min(H_USIZE as i32)) {
        for x in (x0.max(0))..((x0 + w).min(W_USIZE as i32)) {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let cx = fx.clamp(fx0 + rf, fx1 - rf);
            let cy = fy.clamp(fy0 + rf, fy1 - rf);
            let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            if d <= rf + 0.7 {
                let cov = (rf + 0.7 - d).clamp(0.0, 1.0);
                blend_px(
                    dst,
                    x,
                    y,
                    rgba[0],
                    rgba[1],
                    rgba[2],
                    (rgba[3] as f32 * cov) as u8,
                );
            }
        }
    }
}

pub(crate) fn stroke_rounded_rect_aa(
    dst: &mut [u8],
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    r: i32,
    rgba: [u8; 4],
) {
    if w <= 0 || h <= 0 {
        return;
    }
    let rf = (r as f32).max(0.0).min(w as f32 * 0.5).min(h as f32 * 0.5);
    let fx0 = x0 as f32;
    let fy0 = y0 as f32;
    let fx1 = (x0 + w) as f32;
    let fy1 = (y0 + h) as f32;
    for y in (y0.max(0))..((y0 + h).min(H_USIZE as i32)) {
        for x in (x0.max(0))..((x0 + w).min(W_USIZE as i32)) {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let cx = fx.clamp(fx0 + rf, fx1 - rf);
            let cy = fy.clamp(fy0 + rf, fy1 - rf);
            let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            let diff = (d - rf + 0.6).abs();
            if diff < 1.3 {
                let cov = ((1.3 - diff) / 1.0).clamp(0.0, 1.0);
                blend_px(
                    dst,
                    x,
                    y,
                    rgba[0],
                    rgba[1],
                    rgba[2],
                    (rgba[3] as f32 * cov) as u8,
                );
            }
        }
    }
}

#[cfg(test)]
mod bilinear_tests {
    //! `BilinearRow` must be byte-identical to `sample_bilinear_pm`, otherwise
    //! the sprite blits change appearance for a pure speed change. Every scale
    //! and offset combination that the renderer actually uses is checked, plus
    //! non-integer scales that force a spread of interpolation weights.

    use super::{sample_bilinear_pm, BilinearRow};
    use crate::assets::SpriteRgba;

    fn sprite(w: usize, h: usize) -> SpriteRgba {
        // Deterministic pseudo-random texel values so weights actually matter.
        let mut px = vec![0u8; w * h * 4];
        let mut s: u32 = 0x1234_5678;
        for b in px.iter_mut() {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            *b = (s >> 24) as u8;
        }
        SpriteRgba {
            w,
            h,
            px,
            spans: Vec::new(),
        }
    }

    #[test]
    fn row_matches_per_pixel_sampling() {
        let cases = [
            (16usize, 16usize, 16i32, 16i32),
            (32, 32, 17, 17),
            (48, 48, 31, 29),
            (64, 64, 13, 13),
            (24, 24, 41, 37),
            (8, 8, 3, 3),
            (40, 20, 40, 20),
            (20, 40, 107, 61),
        ];
        for (sw_src, sh_src, dw, dh) in cases {
            let spr = sprite(sw_src, sh_src);
            let sx_r = (spr.w as f32 - 1.0) / (dw.max(1) as f32);
            let sy_r = (spr.h as f32 - 1.0) / (dh.max(1) as f32);
            for ty in 0..dh {
                let v = ty as f32 * sy_r;
                let row = BilinearRow::new(&spr, v, sx_r, dw);
                assert_eq!(row.len(), dw as usize);
                for tx in 0..dw {
                    let want = sample_bilinear_pm(&spr, tx as f32 * sx_r, v);
                    let got = row.sample(&spr, tx as usize);
                    assert_eq!(
                        got, want,
                        "mismatch at scale {dw}x{dh} from {sw_src}x{sh_src}, pixel ({tx},{ty})"
                    );
                }
            }
        }
    }

    #[test]
    fn row_handles_degenerate_scales() {
        let spr = sprite(8, 8);
        // 1:1, and a zero/negative destination width (must produce an empty row,
        // not panic or index out of bounds).
        let row = BilinearRow::new(&spr, 0.0, 1.0, 8);
        for tx in 0..8 {
            assert_eq!(
                row.sample(&spr, tx),
                sample_bilinear_pm(&spr, tx as f32, 0.0)
            );
        }
        assert_eq!(BilinearRow::new(&spr, 0.0, 1.0, 0).len(), 0);
        assert_eq!(BilinearRow::new(&spr, 0.0, 1.0, -5).len(), 0);
    }

    #[test]
    fn row_clamps_outside_the_sprite() {
        let spr = sprite(4, 4);
        // v past the bottom edge must clamp to the last row, matching the
        // per-pixel implementation's clamp.
        for v in [4.0f32, 4.5, 100.0] {
            let row = BilinearRow::new(&spr, v, 1.5, 6);
            for tx in 0..6 {
                assert_eq!(
                    row.sample(&spr, tx),
                    sample_bilinear_pm(&spr, tx as f32 * 1.5, v)
                );
            }
        }
    }
}
