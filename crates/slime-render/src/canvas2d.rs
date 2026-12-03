use std::f32::consts::TAU;

use slime_core::{Faction, VatTheme};
use zune_jpeg::JpegDecoder;

use crate::assets::{backdrop_bytes_for_theme, SpriteRgba, H_USIZE, W_USIZE};

/// Decodes the bespoke 1024x640 Jelly Go chapter backdrop JPEG cleanly into RGBA,
/// softly balancing exposure & subtle horizontal flip on secondary stage variants.
pub(crate) fn generate_jelly_backdrop(dst: &mut [u8], theme: VatTheme, variant: u8) {
    let bytes = backdrop_bytes_for_theme(theme);
    let mut dec = JpegDecoder::new(bytes);
    let rgb = dec.decode().expect("embedded JPEG chapter backdrop valid");
    let info = dec.dimensions().unwrap_or((W_USIZE, H_USIZE));
    let src_w = info.0;
    let src_h = info.1;
    let mirror = variant % 2 == 1;

    for y in 0..H_USIZE {
        let sy = (y * src_h / H_USIZE).min(src_h.saturating_sub(1));
        for x in 0..W_USIZE {
            let mut sx = (x * src_w / W_USIZE).min(src_w.saturating_sub(1));
            if mirror {
                sx = src_w.saturating_sub(1) - sx;
            }
            let si = (sy * src_w + sx) * 3;
            let di = (y * W_USIZE + x) * 4;
            dst[di] = rgb[si];
            dst[di + 1] = rgb[si + 1];
            dst[di + 2] = rgb[si + 2];
            dst[di + 3] = 255;
        }
    }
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
            dst[di] = (spr.px[si] as u32 + ((dst[di] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 1] =
                (spr.px[si + 1] as u32 + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 2] =
                (spr.px[si + 2] as u32 + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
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
                (((spr.px[si] as u32 * amul) >> 8) + ((dst[di] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 1] = (((spr.px[si + 1] as u32 * amul) >> 8)
                + ((dst[di + 1] as u32 * ia) >> 8))
                .min(255) as u8;
            dst[di + 2] = (((spr.px[si + 2] as u32 * amul) >> 8)
                + ((dst[di + 2] as u32 * ia) >> 8))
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
        for tx in 0..sw {
            let dx = ox + tx;
            if dx < 0 || dx >= W_USIZE as i32 {
                continue;
            }
            let p = sample_bilinear_pm(spr, tx as f32 * sx_r, v);
            let a = (p[3] * amul) >> 8;
            if a == 0 {
                continue;
            }
            let ia = 255 - a;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] = (((p[0] * amul) >> 8) + ((dst[di] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 1] =
                (((p[1] * amul) >> 8) + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 2] =
                (((p[2] * amul) >> 8) + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
        }
    }
}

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
        for tx in 0..sw {
            let dx = ox + tx;
            if dx < 0 || dx >= W_USIZE as i32 {
                continue;
            }
            let p = sample_bilinear_pm(spr, tx as f32 * sx_r, v);
            let a = p[3];
            if a == 0 {
                continue;
            }
            let ia = 255 - a;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] = (p[0] + ((dst[di] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 1] = (p[1] + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 2] = (p[2] + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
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

#[inline]
pub(crate) fn blend_px(dst: &mut [u8], x: i32, y: i32, r: u8, g: u8, b: u8, a: u8) {
    if x < 0 || y < 0 || x >= W_USIZE as i32 || y >= H_USIZE as i32 || a == 0 {
        return;
    }
    let i = (y as usize * W_USIZE + x as usize) * 4;
    let au = a as u32;
    let ia = 255 - au;
    dst[i] = ((r as u32 * au + dst[i] as u32 * ia) >> 8) as u8;
    dst[i + 1] = ((g as u32 * au + dst[i + 1] as u32 * ia) >> 8) as u8;
    dst[i + 2] = ((b as u32 * au + dst[i + 2] as u32 * ia) >> 8) as u8;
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
