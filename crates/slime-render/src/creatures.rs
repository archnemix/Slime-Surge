use slime_core::levels::LevelAi;
use slime_core::{Faction, Generator, GeneratorKind, SlimeWall, VatTheme};

use crate::assets::{ChamberMask, SpriteRgba, H_USIZE, W_USIZE};
use crate::canvas2d::{
    BilinearRow,
    blend_px, draw_line_aa, fill_circle_aa, fill_rect_blend, fill_rounded_rect_aa,
    sample_bilinear_pm, stroke_circle_aa,
};

/// Color-grades the olive floating pedestal stone smoothly per biome chapter while retaining full rim/bevel lighting.
pub(crate) fn blit_pedestal_tinted(
    dst: &mut [u8],
    spr: &SpriteRgba,
    ox: i32,
    oy: i32,
    sw: i32,
    sh: i32,
    theme: VatTheme,
) {
    if sw <= 0 || sh <= 0 {
        return;
    }
    let tint: [f32; 3] = match theme {
        VatTheme::EasyEmerald => [0.56, 0.96, 0.68],
        VatTheme::EasyAqua => [0.46, 0.88, 1.06],
        VatTheme::MidDeepSea => [0.96, 0.56, 0.90],
        VatTheme::HardViolet => [1.08, 0.78, 0.44],
        VatTheme::HardCrimson => [0.78, 0.58, 1.04],
    };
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
            let lum = (p[0] as f32 * 0.30 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11) / 255.0;
            let tr = (p[0] as f32 * 0.34 + lum * 255.0 * tint[0] * 0.72).min(a as f32) as u32;
            let tg = (p[1] as f32 * 0.34 + lum * 255.0 * tint[1] * 0.72).min(a as f32) as u32;
            let tb = (p[2] as f32 * 0.34 + lum * 255.0 * tint[2] * 0.72).min(a as f32) as u32;
            let ia = 255 - a;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] = (tr + ((dst[di] as u32 * ia + 255) >> 8)).min(255) as u8;
            dst[di + 1] = (tg + ((dst[di + 1] as u32 * ia + 255) >> 8)).min(255) as u8;
            dst[di + 2] = (tb + ((dst[di + 2] as u32 * ia + 255) >> 8)).min(255) as u8;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_single_eye(
    dst: &mut [u8],
    ex: f32,
    ey: f32,
    r: f32,
    gx: f32,
    gy: f32,
    blink: bool,
    frozen: bool,
    infected: bool,
    hostile_brow: i8,
) {
    if blink || frozen {
        let lid_col = if frozen {
            [180, 245, 255, 240]
        } else {
            [18, 28, 38, 235]
        };
        draw_line_aa(dst, ex - r * 0.85, ey, ex + r * 0.85, ey, 2.0, lid_col);
        return;
    }
    fill_circle_aa(dst, ex, ey, r + 1.25, [16, 26, 36, 235]);
    fill_circle_aa(dst, ex, ey, r, [250, 253, 255, 255]);
    let iris_col = if infected {
        [112, 224, 38, 255]
    } else {
        [14, 22, 32, 255]
    };
    let px = ex + gx * (r * 0.32);
    let py = ey + gy * (r * 0.28);
    fill_circle_aa(dst, px, py, r * 0.48, iris_col);
    fill_circle_aa(
        dst,
        px - r * 0.16,
        py - r * 0.18,
        (r * 0.18).max(1.0),
        [255, 255, 255, 245],
    );

    if hostile_brow != 0 {
        let dir = hostile_brow as f32;
        let y_out = ey - r * 1.18;
        let y_in = ey - r * 0.66;
        draw_line_aa(
            dst,
            ex - dir * r * 0.90,
            y_in,
            ex + dir * r * 0.95,
            y_out,
            2.1,
            [18, 26, 36, 235],
        );
    }
}

pub(crate) fn draw_creature_eyes(
    dst: &mut [u8],
    g: &Generator,
    draw_y: f32,
    sx: f32,
    sy: f32,
    time: f32,
    is_focused: bool,
    gaze_target: Option<(f32, f32)>,
) {
    let blink = !g.frozen && !is_focused && ((time + (g.id as f32) * 1.73).rem_euclid(4.5) < 0.13);
    let (gx, gy) = if g.kind == GeneratorKind::Fort {
        (g.aim_angle.cos(), g.aim_angle.sin() * 0.7)
    } else if let Some((tx, ty)) = gaze_target.filter(|_| g.faction == Faction::Blue) {
        let dx = tx - g.x;
        let dy = ty - draw_y;
        let d = (dx * dx + dy * dy).sqrt().max(1.0);
        ((dx / d).clamp(-1.0, 1.0) * 0.82, (dy / d).clamp(-1.0, 1.0) * 0.65)
    } else if g.faction == Faction::Blue {
        ((time * 0.9 + g.phase).sin() * 0.35, -0.15)
    } else if g.faction == Faction::Neutral {
        (0.0, 0.0)
    } else {
        (-(time * 0.8 + g.phase).cos() * 0.35, 0.1)
    };
    let fierce = matches!(g.faction, Faction::Red | Faction::Black) && !g.frozen;
    let spirited = g.faction == Faction::Orange && !g.frozen;
    let calm_lid = g.faction == Faction::Green && !g.frozen;

    match g.kind {
        GeneratorKind::House => {
            let ey = draw_y - 11.5 * sy;
            let sep = 5.4 * sx;
            let r = 3.9 * sx;
            let lb = if fierce { -1 } else if spirited { 1 } else { 0 };
            let rb = if fierce { 1 } else if spirited { -1 } else { 0 };
            draw_single_eye(dst, g.x - sep, ey, r, gx, gy, blink, g.frozen, g.infected, lb);
            draw_single_eye(dst, g.x + sep, ey, r, gx, gy, blink, g.frozen, g.infected, rb);
            if calm_lid && !blink {
                draw_line_aa(dst, g.x - sep - r, ey - r * 0.55, g.x - sep + r, ey - r * 0.55, 1.8, [18, 28, 36, 220]);
                draw_line_aa(dst, g.x + sep - r, ey - r * 0.55, g.x + sep + r, ey - r * 0.55, 1.8, [18, 28, 36, 220]);
            }
        }
        GeneratorKind::Barracks => {
            let ey = draw_y - (10.5 + g.level as f32 * 0.8) * sy;
            let sep = (5.6 + g.level as f32 * 0.45) * sx;
            let r = (3.9 + g.level as f32 * 0.22) * sx;
            let lb = if fierce { -1 } else { 0 };
            let rb = if fierce { 1 } else { 0 };
            draw_single_eye(dst, g.x - sep, ey, r, gx, gy, blink, g.frozen, g.infected, lb);
            draw_single_eye(dst, g.x + sep, ey, r, gx, gy, blink, g.frozen, g.infected, rb);
            if calm_lid && !blink {
                draw_line_aa(dst, g.x - sep - r, ey - r * 0.55, g.x - sep + r, ey - r * 0.55, 1.8, [18, 28, 36, 220]);
                draw_line_aa(dst, g.x + sep - r, ey - r * 0.55, g.x + sep + r, ey - r * 0.55, 1.8, [18, 28, 36, 220]);
            }
        }
        GeneratorKind::Fort => {
            let ey = draw_y - (12.5 + g.level as f32 * 1.2) * sy;
            let r = (5.4 + g.level as f32 * 0.32) * sx;
            draw_single_eye(dst, g.x, ey, r, gx, gy, blink, g.frozen, g.infected, 0);
        }
        GeneratorKind::Lab => {
            let ey = draw_y - (16.5 + g.level as f32 * 2.0) * sy;
            let hw = (11.2 + g.level as f32 * 1.1) * sx;
            draw_line_aa(
                dst,
                g.x - hw,
                ey,
                g.x + hw,
                ey,
                3.6 * sy,
                [24, 30, 38, 240],
            );
            let r = (5.4 + g.level as f32 * 0.35) * sx;
            fill_circle_aa(dst, g.x, ey, r + 2.4, [212, 168, 72, 240]);
            fill_circle_aa(dst, g.x, ey, r + 1.5, [74, 86, 98, 250]);
            draw_single_eye(dst, g.x, ey, r, gx, gy, blink, g.frozen, g.infected, 0);
            if let Some(w) = g.active_lab_weapon() {
                let wc = w.fume_rgb();
                fill_circle_aa(dst, g.x - r * 0.35, ey - r * 0.35, (r * 0.25).max(1.2), [wc[0], wc[1], wc[2], 145]);
            }
        }
        GeneratorKind::Boss => {
            let ey = draw_y - 19.5 * sy;
            let sep = 10.5 * sx;
            let r = 6.1 * sx;
            draw_single_eye(dst, g.x - sep, ey, r, gx, gy, blink, g.frozen, g.infected, -1);
            draw_single_eye(dst, g.x + sep, ey, r, gx, gy, blink, g.frozen, g.infected, 1);
        }
    }

    // Subtle expressive miniature mouth matching faction temperament & live unit status
    let my = match g.kind {
        GeneratorKind::House => draw_y - 4.8 * sy,
        GeneratorKind::Barracks => draw_y - (4.2 + g.level as f32 * 0.4) * sy,
        GeneratorKind::Fort => draw_y - (5.6 + g.level as f32 * 0.7) * sy,
        GeneratorKind::Lab => draw_y - (8.8 + g.level as f32 * 1.1) * sy,
        GeneratorKind::Boss => draw_y - 10.5 * sy,
    };
    let mouth_col = [16, 26, 36, 210];
    let mw = if g.kind == GeneratorKind::Boss { 6.2 * sx } else { 3.2 * sx };
    if g.frozen {
        stroke_circle_aa(dst, g.x, my, (2.2 * sx).max(1.5), 1.4, [180, 244, 255, 220]);
    } else if g.infected {
        draw_line_aa(dst, g.x - mw, my + 1.0, g.x - mw * 0.3, my - 1.2, 1.5, [118, 228, 42, 225]);
        draw_line_aa(dst, g.x - mw * 0.3, my - 1.2, g.x + mw * 0.3, my + 1.2, 1.5, [118, 228, 42, 225]);
        draw_line_aa(dst, g.x + mw * 0.3, my + 1.2, g.x + mw, my - 1.0, 1.5, [118, 228, 42, 225]);
    } else if g.faction == Faction::Blue {
        if is_focused {
            fill_circle_aa(dst, g.x, my, (2.3 * sx).max(1.6), mouth_col);
            fill_circle_aa(dst, g.x, my + 0.6, (1.2 * sx).max(0.9), [245, 130, 148, 220]);
        } else {
            draw_line_aa(dst, g.x - mw * 0.75, my - 0.6, g.x, my + 1.1, 1.5, mouth_col);
            draw_line_aa(dst, g.x, my + 1.1, g.x + mw * 0.75, my - 0.6, 1.5, mouth_col);
        }
    } else if matches!(g.faction, Faction::Red | Faction::Black) || g.kind == GeneratorKind::Boss {
        draw_line_aa(dst, g.x - mw, my + 0.8, g.x + mw * 0.8, my - 0.9, 1.8, mouth_col);
    } else if g.faction == Faction::Neutral {
        draw_line_aa(dst, g.x - mw * 0.65, my, g.x + mw * 0.65, my, 1.4, [24, 34, 44, 175]);
    }
}

pub(crate) fn draw_boss_pirate_crest(
    dst: &mut [u8],
    cx: f32,
    top_y: f32,
    s: f32,
    fac: Faction,
) {
    let base_col = if fac == Faction::Black {
        [32, 34, 42, 255]
    } else {
        [46, 26, 32, 255]
    };
    let trim_col = if fac == Faction::Black {
        [245, 200, 72, 255]
    } else {
        [255, 86, 86, 255]
    };
    let anchor_y = top_y + 11.5 * s;
    for row in 0..17 {
        let p = row as f32 / 16.0;
        let y = anchor_y - (row as f32) * s;
        let hw = (22.0 * (1.0 - p * 0.68)).max(4.5) * s;
        fill_rounded_rect_aa(
            dst,
            (cx - hw) as i32,
            y as i32,
            (hw * 2.0) as i32,
            (2.2 * s).max(1.5) as i32,
            2,
            base_col,
        );
    }
    fill_rounded_rect_aa(
        dst,
        (cx - 25.0 * s) as i32,
        (anchor_y - 1.5 * s) as i32,
        (50.0 * s) as i32,
        (4.0 * s) as i32,
        2,
        trim_col,
    );
    fill_circle_aa(dst, cx, anchor_y - 8.5 * s, 4.0 * s, [248, 250, 252, 255]);
    fill_circle_aa(
        dst,
        cx - 1.4 * s,
        anchor_y - 8.8 * s,
        1.0 * s,
        [20, 24, 30, 255],
    );
    fill_circle_aa(
        dst,
        cx + 1.4 * s,
        anchor_y - 8.8 * s,
        1.0 * s,
        [20, 24, 30, 255],
    );
}

/// Renders each Jelly Go AI archetype's signature headgear (`_-Kb/_-KL.as`: Crown, Napoleon, Wizard, Helmet, Pirate, Horns)
pub(crate) fn draw_ai_hat(
    dst: &mut [u8],
    cx: f32,
    top_y: f32,
    s: f32,
    ai: LevelAi,
    fac: Faction,
) {
    match ai {
        LevelAi::Expand => {
            // Golden 3-prong King Crown
            draw_hat(dst, cx, top_y + 1.5 * s, s * 1.04, 1);
        }
        LevelAi::Balanced => {
            // Napoleon Commander Bicorne (dark navy silhouette + gold rim & cockade)
            let anchor_y = top_y + 2.5 * s;
            for row in 0..14 {
                let p = row as f32 / 13.0;
                let y = anchor_y - (row as f32) * s;
                let curve = (1.0 - p * 0.72).max(0.28);
                let hw = (20.5 * curve * (0.86 + 0.18 * (1.0 - (p - 0.35).abs()))).max(3.5) * s;
                let col = if row == 0 || row >= 12 {
                    [20, 26, 36, 255]
                } else if row == 2 {
                    [246, 202, 68, 255]
                } else {
                    [34, 42, 64, 255]
                };
                fill_rounded_rect_aa(
                    dst,
                    (cx - hw) as i32,
                    y as i32,
                    (hw * 2.0) as i32,
                    (2.2 * s).max(1.5) as i32,
                    2,
                    col,
                );
            }
            fill_circle_aa(dst, cx, anchor_y - 6.5 * s, 3.2 * s, [242, 74, 82, 255]);
            fill_circle_aa(dst, cx, anchor_y - 6.5 * s, 1.8 * s, [252, 236, 130, 255]);
        }
        LevelAi::Tactical => {
            // Star-studded Indigo Wizard Hat
            let anchor_y = top_y + 2.0 * s;
            fill_rounded_rect_aa(
                dst,
                (cx - 18.0 * s) as i32,
                (anchor_y - 2.2 * s) as i32,
                (36.0 * s) as i32,
                (4.2 * s).max(2.0) as i32,
                2,
                [42, 48, 138, 255],
            );
            for row in 0..19 {
                let p = row as f32 / 18.0;
                let y = anchor_y - (row as f32) * s;
                let slant = p * p * 3.5 * s;
                let hw = (13.5 * (1.0 - p * 0.90)).max(1.4) * s;
                let col = if row <= 2 {
                    [248, 204, 72, 255]
                } else {
                    [58, 66, 186, 255]
                };
                fill_rounded_rect_aa(
                    dst,
                    (cx + slant - hw) as i32,
                    y as i32,
                    (hw * 2.0) as i32,
                    (2.2 * s).max(1.5) as i32,
                    1,
                    col,
                );
            }
            fill_circle_aa(dst, cx - 1.5 * s, anchor_y - 9.0 * s, 1.9 * s, [255, 226, 98, 255]);
            fill_circle_aa(dst, cx + 3.8 * s, anchor_y - 12.5 * s, 1.4 * s, [255, 226, 98, 255]);
        }
        LevelAi::Defensive => {
            // Rounded Olive Army Combat Helmet + Front Star Emblem
            let anchor_y = top_y + 3.5 * s;
            for row in 0..13 {
                let p = row as f32 / 12.0;
                let y = anchor_y - (row as f32) * s;
                let dome = (1.0 - p * p).max(0.0).sqrt();
                let hw = (16.5 * dome + if row <= 2 { 2.5 } else { 0.0 }).max(3.0) * s;
                let col = if row <= 1 {
                    [34, 46, 32, 255]
                } else if p > 0.65 {
                    [112, 154, 92, 255]
                } else {
                    [78, 114, 66, 255]
                };
                fill_rounded_rect_aa(
                    dst,
                    (cx - hw) as i32,
                    y as i32,
                    (hw * 2.0) as i32,
                    (2.2 * s).max(1.5) as i32,
                    2,
                    col,
                );
            }
            fill_circle_aa(dst, cx, anchor_y - 6.0 * s, 2.8 * s, [252, 222, 92, 255]);
            fill_circle_aa(dst, cx, anchor_y - 6.0 * s, 1.2 * s, [255, 252, 215, 255]);
        }
        LevelAi::Siege => {
            // Pirate Tricorn with Skull Emblem
            draw_boss_pirate_crest(dst, cx, top_y - 5.5 * s, s * 0.72, fac);
        }
        LevelAi::Rush => {
            // Twin Sweeping Boss Devil Horns (`_-JE`)
            let horn_col = if fac == Faction::Black {
                [235, 198, 128, 255]
            } else {
                [248, 232, 196, 255]
            };
            let base_col = [36, 22, 28, 255];
            for side in [-1.0f32, 1.0f32] {
                for step in 0..14 {
                    let t = step as f32 / 13.0;
                    let hx = cx + side * (8.5 + t * 13.5 - t * t * 3.8) * s;
                    let hy = top_y + (2.5 - t * 14.5 + (t - 0.5).powi(2) * 3.0) * s;
                    let r = ((1.0 - t * 0.78) * 4.8 * s).max(1.2);
                    fill_circle_aa(dst, hx, hy, r + 1.0, base_col);
                    fill_circle_aa(
                        dst,
                        hx,
                        hy,
                        r,
                        if t < 0.28 {
                            [148, 42, 54, 255]
                        } else {
                            horn_col
                        },
                    );
                }
            }
        }
    }
}

/// Renders cute cosmetic hats unlocked by achievements (1..=16) right onto Blue player jellies.
pub(crate) fn draw_hat(dst: &mut [u8], cx: f32, top_y: f32, s: f32, hat_id: u8) {
    match hat_id {
        1 => {
            let bw = 13.0 * s;
            for py in 0..(13.0 * s) as i32 {
                let pf = py as f32 / (12.0 * s).max(1.0);
                let y = top_y - (py as f32);
                for px in (-bw as i32 - 2)..=(bw as i32 + 2) {
                    let xf = px as f32 / bw.max(1.0);
                    let peak = if pf < 0.45 {
                        1.0
                    } else {
                        let t = (pf - 0.45) / 0.55;
                        let side_ok = xf.abs() > 0.42 && xf.abs() < 1.0 - t * 0.25;
                        let mid_ok = xf.abs() < (1.0 - t) * 0.36;
                        if side_ok || mid_ok { 1.0 } else { 0.0 }
                    };
                    if peak > 0.0 {
                        let rim = xf.abs() > 0.88 || pf < 0.14 || pf > 0.88;
                        let col = if rim {
                            [28, 34, 42, 245]
                        } else {
                            [255, 212, 54, 255]
                        };
                        blend_px(dst, cx as i32 + px, y as i32, col[0], col[1], col[2], col[3]);
                    }
                }
            }
            for &jx in &[-8.5, 0.0, 8.5] {
                fill_circle_aa(
                    dst,
                    cx + jx * s,
                    top_y - 12.0 * s,
                    2.2 * s,
                    [255, 232, 92, 255],
                );
            }
        }
        2 => {
            for row in 0..16 {
                let p = row as f32 / 15.0;
                let y = top_y - (row as f32) * s;
                let hw = (14.0 * (1.0 - p)).max(1.5) * s;
                fill_rect_blend(
                    dst,
                    (cx - hw) as i32,
                    y as i32,
                    (hw * 2.0) as i32,
                    2,
                    [64, 72, 185, 250],
                );
            }
            fill_rect_blend(
                dst,
                (cx - 17.0 * s) as i32,
                (top_y - 2.0 * s) as i32,
                (34.0 * s) as i32,
                (4.0 * s) as i32,
                [48, 54, 150, 255],
            );
        }
        3 => {
            stroke_circle_aa(dst, cx, top_y - 7.0 * s, 12.0 * s, 2.5, [255, 232, 102, 240]);
        }
        4 => {
            fill_rect_blend(
                dst,
                (cx - 15.0 * s) as i32,
                (top_y - 2.0 * s) as i32,
                (30.0 * s) as i32,
                (3.0 * s) as i32,
                [30, 34, 42, 255],
            );
            fill_rect_blend(
                dst,
                (cx - 10.0 * s) as i32,
                (top_y - 14.0 * s) as i32,
                (20.0 * s) as i32,
                (12.0 * s) as i32,
                [34, 38, 48, 255],
            );
            fill_rect_blend(
                dst,
                (cx - 10.0 * s) as i32,
                (top_y - 4.0 * s) as i32,
                (20.0 * s) as i32,
                (2.0 * s) as i32,
                [215, 52, 62, 255],
            );
        }
        5 => {
            fill_circle_aa(dst, cx, top_y - 1.0 * s, 12.0 * s, [224, 58, 68, 250]);
            fill_circle_aa(dst, cx, top_y - 13.0 * s, 4.0 * s, [255, 255, 255, 255]);
        }
        6..=10 => {
            let cols = [
                [245, 190, 50],
                [88, 215, 110],
                [245, 96, 168],
                [76, 198, 255],
                [175, 110, 245],
            ];
            let c = cols[((hat_id - 6) as usize) % 5];
            fill_circle_aa(
                dst,
                cx - 8.0 * s,
                top_y - 4.0 * s,
                5.0 * s,
                [c[0], c[1], c[2], 250],
            );
            fill_circle_aa(
                dst,
                cx + 8.0 * s,
                top_y - 4.0 * s,
                5.0 * s,
                [c[0], c[1], c[2], 250],
            );
            fill_circle_aa(dst, cx, top_y - 7.0 * s, 4.0 * s, [255, 255, 255, 245]);
        }
        _ => {
            fill_circle_aa(dst, cx, top_y - 6.0 * s, 7.5 * s, [255, 216, 62, 255]);
            stroke_circle_aa(dst, cx, top_y - 6.0 * s, 7.5 * s, 1.5, [28, 36, 44, 225]);
        }
    }
}

/// Sculpted organic dark-tar obsidian SlimeWall tendrils with bulbous joints, drips & glossy rim
pub(crate) fn bake_slime_barrier(dst: &mut [u8], w: &SlimeWall) {
    let dx = w.x2 - w.x1;
    let dy = w.y2 - w.y1;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let pad = (w.thickness + 18.0) as i32;
    let min_x = (w.x1.min(w.x2) as i32 - pad).max(0);
    let max_x = (w.x1.max(w.x2) as i32 + pad).min(W_USIZE as i32 - 1);
    let min_y = (w.y1.min(w.y2) as i32 - pad).max(0);
    let max_y = (w.y1.max(w.y2) as i32 + pad).min(H_USIZE as i32 - 1);

    // Deterministic organic slime drips hanging off horizontal/slanted spans
    let drip_count = ((len / 52.0).floor() as usize).clamp(1, 5);

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let fx = px as f32 - 2.0;
            let fy = py as f32 - 5.0;
            let t = (((fx - w.x1) * dx + (fy - w.y1) * dy) / (len * len)).clamp(0.0, 1.0);
            let cx = w.x1 + dx * t;
            let cy = w.y1 + dy * t;
            let dist = ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy)).sqrt();
            let srad = w.thickness + 4.5;
            if dist < srad {
                let sa = ((1.0 - dist / srad).powf(1.5) * 102.0) as u8;
                blend_px(dst, px, py, 6, 10, 16, sa);
            }
        }
    }

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let fx = px as f32;
            let fy = py as f32;
            let t = (((fx - w.x1) * dx + (fy - w.y1) * dy) / (len * len)).clamp(0.0, 1.0);
            let cx = w.x1 + dx * t;
            let cy = w.y1 + dy * t;

            // Bulbous organic joint swell at ends & gentle slime wave along length
            let end_swell = (1.0 - (t.min(1.0 - t) * 7.5).min(1.0)) * 2.8;
            let wave = (t * std::f32::consts::PI * (len / 28.0).max(2.0)).sin() * 1.1;
            let rad = w.thickness + end_swell + wave;

            let dist = ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy)).sqrt();
            if dist > rad + 1.6 {
                continue;
            }
            let edge_a = ((rad + 1.2 - dist) / 1.5).clamp(0.0, 1.0);
            let u = dist / rad.max(1.0);
            let hl = ((fx - cx) * -0.45 + (fy - cy) * -0.82) / rad.max(1.0);
            let (r, g, b) = if u > 0.78 {
                (12.0, 17.0, 25.0)
            } else if hl > 0.36 && u < 0.68 {
                (108.0, 128.0, 154.0)
            } else {
                (
                    24.0 + (1.0 - u) * 20.0,
                    32.0 + (1.0 - u) * 24.0,
                    44.0 + (1.0 - u) * 30.0,
                )
            };
            let di = (py as usize * W_USIZE + px as usize) * 4;
            let ia = 1.0 - edge_a;
            dst[di] = (r * edge_a + dst[di] as f32 * ia) as u8;
            dst[di + 1] = (g * edge_a + dst[di + 1] as f32 * ia) as u8;
            dst[di + 2] = (b * edge_a + dst[di + 2] as f32 * ia) as u8;
        }
    }

    // Hanging dark-slime droplets beneath horizontal/slanted barriers
    if dx.abs() > dy.abs() * 0.45 {
        for k in 0..drip_count {
            let t = (k as f32 + 0.5) / (drip_count as f32);
            let bx = w.x1 + dx * t;
            let by = w.y1 + dy * t + w.thickness * 0.62;
            let dl = 5.5 + ((k * 7) % 4) as f32 * 1.8;
            draw_line_aa(dst, bx, by, bx, by + dl, 3.6, [24, 32, 44, 238]);
            fill_circle_aa(dst, bx, by + dl + 1.0, 2.7, [24, 32, 44, 245]);
            fill_circle_aa(dst, bx - 0.6, by + dl + 0.2, 0.9, [108, 128, 154, 155]);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn composite_jelly_creature(
    dst: &mut [u8],
    shell: &SpriteRgba,
    mask: &ChamberMask,
    ox: i32,
    oy: i32,
    fill_pct: f32,
    phase: f32,
    base: [u8; 3],
    hi: [u8; 3],
    shade: [u8; 3],
    infected: bool,
    wave_buf: &mut [f32],
) {
    let span_h = (mask.y_max - mask.y_min).max(1) as f32;
    let clamped_fill = fill_pct.clamp(0.08, 1.02);
    let y_cut_base = mask.y_max as f32 - span_h * clamped_fill;
    for x in 0..shell.w.min(wave_buf.len()) {
        let fx = x as f32;
        wave_buf[x] = y_cut_base
            + (fx * 0.17 + phase).sin() * 1.6
            + (fx * 0.09 - phase * 1.2).cos() * 0.7;
    }

    for y in 0..shell.h {
        let dy = oy + y as i32;
        if dy < 0 || dy >= H_USIZE as i32 {
            continue;
        }
        let (x0, x1) = shell.spans[y];
        if x0 >= x1 {
            continue;
        }
        let dy_u = dy as usize;
        let fy = y as f32;
        let row_src = y * shell.w;

        for x in (x0 as usize)..(x1 as usize) {
            let dx = ox + x as i32;
            if dx < 0 || dx >= W_USIZE as i32 {
                continue;
            }
            let si = (row_src + x) * 4;
            let sa = shell.px[si + 3] as u32;
            if sa == 0 {
                continue;
            }
            let ma = mask.alpha[row_src + x] as u32;
            let sr = shell.px[si] as f32 / sa.max(1) as f32;
            let sg = shell.px[si + 1] as f32 / sa.max(1) as f32;
            let sb = shell.px[si + 2] as f32 / sa.max(1) as f32;

            let di = (dy_u * W_USIZE + dx as usize) * 4;
            if ma == 0 {
                let ia = 255 - sa;
                dst[di] = (shell.px[si] as u32 + ((dst[di] as u32 * ia + 255) >> 8)).min(255) as u8;
                dst[di + 1] =
                    (shell.px[si + 1] as u32 + ((dst[di + 1] as u32 * ia + 255) >> 8)).min(255) as u8;
                dst[di + 2] =
                    (shell.px[si + 2] as u32 + ((dst[di + 2] as u32 * ia + 255) >> 8)).min(255) as u8;
                continue;
            }

            let l = (0.299 * sr + 0.587 * sg + 0.114 * sb).clamp(0.0, 1.0);
            let yc = wave_buf[x];
            let below = ((fy - (yc - 1.5)) / 2.2).clamp(0.0, 1.0);
            let crest = (1.0 - ((fy - yc).abs() / 2.2)).clamp(0.0, 1.0);

            let bg_r = dst[di] as f32;
            let bg_g = dst[di + 1] as f32;
            let bg_b = dst[di + 2] as f32;
            let glass_r = base[0] as f32 * 0.42 + 245.0 * 0.58;
            let glass_g = base[1] as f32 * 0.42 + 245.0 * 0.58;
            let glass_b = base[2] as f32 * 0.42 + 245.0 * 0.58;
            let empty_r = (bg_r * 0.24 + glass_r * 0.76) * (0.48 + 0.52 * l);
            let empty_g = (bg_g * 0.24 + glass_g * 0.76) * (0.48 + 0.52 * l);
            let empty_b = (bg_b * 0.24 + glass_b * 0.76) * (0.48 + 0.52 * l);

            let fill_shade = 0.36 + 0.64 * l;
            let mut fr =
                (base[0] as f32 * fill_shade + shade[0] as f32 * (1.0 - l) * 0.35).min(255.0);
            let mut fg =
                (base[1] as f32 * fill_shade + shade[1] as f32 * (1.0 - l) * 0.35).min(255.0);
            let mut fb =
                (base[2] as f32 * fill_shade + shade[2] as f32 * (1.0 - l) * 0.35).min(255.0);
            if l > 0.80 {
                let spec = ((l - 0.80) / 0.20) * 0.65;
                fr = fr * (1.0 - spec) + hi[0] as f32 * spec;
                fg = fg * (1.0 - spec) + hi[1] as f32 * spec;
                fb = fb * (1.0 - spec) + hi[2] as f32 * spec;
            }
            if crest > 0.05 {
                fr = fr * (1.0 - crest * 0.65) + hi[0] as f32 * (crest * 0.65);
                fg = fg * (1.0 - crest * 0.65) + hi[1] as f32 * (crest * 0.65);
                fb = fb * (1.0 - crest * 0.65) + hi[2] as f32 * (crest * 0.65);
            }
            if infected {
                fg = (fg + 42.0).min(255.0);
            }

            let m_frac = ma as f32 / 255.0;
            let tr = empty_r * (1.0 - below) + fr * below;
            let tg = empty_g * (1.0 - below) + fg * below;
            let tb = empty_b * (1.0 - below) + fb * below;

            let fin_r = sr * 255.0 * (1.0 - m_frac) + tr * m_frac;
            let fin_g = sg * 255.0 * (1.0 - m_frac) + tg * m_frac;
            let fin_b = sb * 255.0 * (1.0 - m_frac) + tb * m_frac;

            let a_f = (sa as f32 / 255.0) * (0.90 + 0.10 * below);
            let ia_f = 1.0 - a_f;
            dst[di] = (fin_r * a_f + bg_r * ia_f).clamp(0.0, 255.0) as u8;
            dst[di + 1] = (fin_g * a_f + bg_g * ia_f).clamp(0.0, 255.0) as u8;
            dst[di + 2] = (fin_b * a_f + bg_b * ia_f).clamp(0.0, 255.0) as u8;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn composite_jelly_creature_scaled(
    dst: &mut [u8],
    shell: &SpriteRgba,
    mask: &ChamberMask,
    ox: i32,
    oy: i32,
    sw: i32,
    sh: i32,
    fill_pct: f32,
    phase: f32,
    base: [u8; 3],
    hi: [u8; 3],
    shade: [u8; 3],
    infected: bool,
) {
    if sw <= 0 || sh <= 0 {
        return;
    }
    let span_h = (mask.y_max - mask.y_min).max(1) as f32;
    let y_cut_base = mask.y_max as f32 - span_h * fill_pct.clamp(0.08, 1.02);
    let sx_r = (shell.w as f32 - 1.0) / (sw.max(1) as f32);
    let sy_r = (shell.h as f32 - 1.0) / (sh.max(1) as f32);

    for ty in 0..sh {
        let dy = oy + ty;
        if dy < 0 || dy >= H_USIZE as i32 {
            continue;
        }
        let v = ty as f32 * sy_r;
        let dy_u = dy as usize;
        for tx in 0..sw {
            let dx = ox + tx;
            if dx < 0 || dx >= W_USIZE as i32 {
                continue;
            }
            let u = tx as f32 * sx_r;
            let p = sample_bilinear_pm(shell, u, v);
            let sa = p[3];
            if sa == 0 {
                continue;
            }
            let mx = (u.round() as isize).clamp(0, mask.w as isize - 1) as usize;
            let my = (v.round() as isize).clamp(0, mask.h as isize - 1) as usize;
            let ma = mask.alpha[my * mask.w + mx] as u32;

            let di = (dy_u * W_USIZE + dx as usize) * 4;
            if ma == 0 {
                let ia = 255 - sa;
                dst[di] = (p[0] + ((dst[di] as u32 * ia + 255) >> 8)).min(255) as u8;
                dst[di + 1] = (p[1] + ((dst[di + 1] as u32 * ia + 255) >> 8)).min(255) as u8;
                dst[di + 2] = (p[2] + ((dst[di + 2] as u32 * ia + 255) >> 8)).min(255) as u8;
                continue;
            }

            let sr = p[0] as f32 / sa.max(1) as f32;
            let sg = p[1] as f32 / sa.max(1) as f32;
            let sb = p[2] as f32 / sa.max(1) as f32;
            let l = (0.299 * sr + 0.587 * sg + 0.114 * sb).clamp(0.0, 1.0);
            let yc = y_cut_base
                + (u * 0.17 + phase).sin() * 1.6
                + (u * 0.09 - phase * 1.2).cos() * 0.7;
            let below = ((v - (yc - 1.5)) / 2.2).clamp(0.0, 1.0);
            let crest = (1.0 - ((v - yc).abs() / 2.2)).clamp(0.0, 1.0);

            let bg_r = dst[di] as f32;
            let bg_g = dst[di + 1] as f32;
            let bg_b = dst[di + 2] as f32;
            let glass_r = base[0] as f32 * 0.42 + 245.0 * 0.58;
            let glass_g = base[1] as f32 * 0.42 + 245.0 * 0.58;
            let glass_b = base[2] as f32 * 0.42 + 245.0 * 0.58;
            let empty_r = (bg_r * 0.24 + glass_r * 0.76) * (0.48 + 0.52 * l);
            let empty_g = (bg_g * 0.24 + glass_g * 0.76) * (0.48 + 0.52 * l);
            let empty_b = (bg_b * 0.24 + glass_b * 0.76) * (0.48 + 0.52 * l);

            let fill_shade = 0.36 + 0.64 * l;
            let mut fr =
                (base[0] as f32 * fill_shade + shade[0] as f32 * (1.0 - l) * 0.35).min(255.0);
            let mut fg =
                (base[1] as f32 * fill_shade + shade[1] as f32 * (1.0 - l) * 0.35).min(255.0);
            let mut fb =
                (base[2] as f32 * fill_shade + shade[2] as f32 * (1.0 - l) * 0.35).min(255.0);
            if l > 0.80 {
                let spec = ((l - 0.80) / 0.20) * 0.65;
                fr = fr * (1.0 - spec) + hi[0] as f32 * spec;
                fg = fg * (1.0 - spec) + hi[1] as f32 * spec;
                fb = fb * (1.0 - spec) + hi[2] as f32 * spec;
            }
            if crest > 0.05 {
                fr = fr * (1.0 - crest * 0.65) + hi[0] as f32 * (crest * 0.65);
                fg = fg * (1.0 - crest * 0.65) + hi[1] as f32 * (crest * 0.65);
                fb = fb * (1.0 - crest * 0.65) + hi[2] as f32 * (crest * 0.65);
            }
            if infected {
                fg = (fg + 42.0).min(255.0);
            }

            let m_frac = ma as f32 / 255.0;
            let tr = empty_r * (1.0 - below) + fr * below;
            let tg = empty_g * (1.0 - below) + fg * below;
            let tb = empty_b * (1.0 - below) + fb * below;

            let fin_r = sr * 255.0 * (1.0 - m_frac) + tr * m_frac;
            let fin_g = sg * 255.0 * (1.0 - m_frac) + tg * m_frac;
            let fin_b = sb * 255.0 * (1.0 - m_frac) + tb * m_frac;

            let a_f = (sa as f32 / 255.0) * (0.90 + 0.10 * below);
            let ia_f = 1.0 - a_f;
            dst[di] = (fin_r * a_f + bg_r * ia_f).clamp(0.0, 255.0) as u8;
            dst[di + 1] = (fin_g * a_f + bg_g * ia_f).clamp(0.0, 255.0) as u8;
            dst[di + 2] = (fin_b * a_f + bg_b * ia_f).clamp(0.0, 255.0) as u8;
        }
    }
}
