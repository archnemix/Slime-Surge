use std::sync::OnceLock;

use fontdue::Metrics;
use slime_core::{Generator, GeneratorKind, VatTheme, CANVAS_H, CANVAS_W};
use tiny_skia::Pixmap;
use zune_jpeg::JpegDecoder;

pub(crate) const W_USIZE: usize = CANVAS_W as usize;
pub(crate) const H_USIZE: usize = CANVAS_H as usize;

pub(crate) const THUMB_CACHE_W: usize = 240;
pub(crate) const THUMB_CACHE_H: usize = 150;

/// Subsetted DejaVu Sans Bold.
///
/// The full font was 708,920 B and 41% of the entire wasm binary -- the single
/// largest asset in the project, for 99 glyphs we actually draw. It is subset to
/// printable ASCII + Latin-1 + punctuation + arrows/shapes/stars/ticks, which is
/// 508 of 6196 glyphs and **52,876 B (-92.5%)**.
///
/// Regenerate with `bash tools/subset_font.sh` if UI text ever needs a new
/// character range. `font_glyph_coverage` in the tests below fails the build if a
/// prewarmed glyph is missing, so a bad subset cannot ship as tofu.
pub(crate) static FONT_TTF: &[u8] = include_bytes!("../../../assets/fonts/DejaVuSans-Bold.ttf");

pub(crate) static BG_CH1_EMERALD: &[u8] =
    include_bytes!("../../../assets/backgrounds/bg_ch3_sanctum.jpg");
pub(crate) static BG_CH2_LAGOON: &[u8] =
    include_bytes!("../../../assets/backgrounds/bg_ch2_lagoon.jpg");
pub(crate) static BG_CH3_PLUM: &[u8] =
    include_bytes!("../../../assets/backgrounds/bg_ch1_reef.jpg");
pub(crate) static BG_CH4_AMBER: &[u8] =
    include_bytes!("../../../assets/backgrounds/bg_ch4_cavern.jpg");
pub(crate) static BG_CH5_FORTRESS: &[u8] =
    include_bytes!("../../../assets/backgrounds/bg_ch5_fortress.jpg");

pub(crate) static SPR_PEDESTAL: &[u8] = include_bytes!("../../../assets/sprites/pedestal.png");
pub(crate) static SPR_POD_SHELL: &[u8] = include_bytes!("../../../assets/sprites/pod_shell.png");
pub(crate) static SPR_POD_MASK: &[u8] = include_bytes!("../../../assets/sprites/pod_mask.png");

pub(crate) static SPR_SPAWNER_SHELLS: [&[u8]; 5] = [
    include_bytes!("../../../assets/sprites/spawner_0_shell.png"),
    include_bytes!("../../../assets/sprites/spawner_1_shell.png"),
    include_bytes!("../../../assets/sprites/spawner_2_shell.png"),
    include_bytes!("../../../assets/sprites/spawner_3_shell.png"),
    include_bytes!("../../../assets/sprites/spawner_4_shell.png"),
];
pub(crate) static SPR_SPAWNER_MASKS: [&[u8]; 5] = [
    include_bytes!("../../../assets/sprites/spawner_0_mask.png"),
    include_bytes!("../../../assets/sprites/spawner_1_mask.png"),
    include_bytes!("../../../assets/sprites/spawner_2_mask.png"),
    include_bytes!("../../../assets/sprites/spawner_3_mask.png"),
    include_bytes!("../../../assets/sprites/spawner_4_mask.png"),
];

pub(crate) static SPR_FORT_SHELLS: [&[u8]; 5] = [
    include_bytes!("../../../assets/sprites/fort_0_shell.png"),
    include_bytes!("../../../assets/sprites/fort_1_shell.png"),
    include_bytes!("../../../assets/sprites/fort_2_shell.png"),
    include_bytes!("../../../assets/sprites/fort_3_shell.png"),
    include_bytes!("../../../assets/sprites/fort_4_shell.png"),
];
pub(crate) static SPR_FORT_MASKS: [&[u8]; 5] = [
    include_bytes!("../../../assets/sprites/fort_0_mask.png"),
    include_bytes!("../../../assets/sprites/fort_1_mask.png"),
    include_bytes!("../../../assets/sprites/fort_2_mask.png"),
    include_bytes!("../../../assets/sprites/fort_3_mask.png"),
    include_bytes!("../../../assets/sprites/fort_4_mask.png"),
];

pub(crate) static SPR_LAB_SHELLS: [&[u8]; 3] = [
    include_bytes!("../../../assets/sprites/lab_0_shell.png"),
    include_bytes!("../../../assets/sprites/lab_1_shell.png"),
    include_bytes!("../../../assets/sprites/lab_2_shell.png"),
];
pub(crate) static SPR_LAB_MASKS: [&[u8]; 3] = [
    include_bytes!("../../../assets/sprites/lab_0_mask.png"),
    include_bytes!("../../../assets/sprites/lab_1_mask.png"),
    include_bytes!("../../../assets/sprites/lab_2_mask.png"),
];

pub(crate) static SPR_BOSS_SHELL: &[u8] = include_bytes!("../../../assets/sprites/boss_shell.png");
pub(crate) static SPR_BOSS_MASK: &[u8] = include_bytes!("../../../assets/sprites/boss_mask.png");

static THUMB_CACHE: [OnceLock<Vec<u8>>; 5] = [const { OnceLock::new() }; 5];
static FULL_BG_CACHE: [OnceLock<Vec<u8>>; 5] = [const { OnceLock::new() }; 5];

pub(crate) fn backdrop_bytes_for_theme(theme: VatTheme) -> &'static [u8] {
    match theme {
        VatTheme::EasyEmerald => BG_CH1_EMERALD,
        VatTheme::EasyAqua => BG_CH2_LAGOON,
        VatTheme::MidDeepSea => BG_CH3_PLUM,
        VatTheme::HardViolet => BG_CH4_AMBER,
        VatTheme::HardCrimson => BG_CH5_FORTRESS,
    }
}

/// Decodes each chapter's 1024x640 JPEG backdrop once into RGB (3 bytes/px) for instant re-tinting per stage.
pub(crate) fn cached_full_backdrop(theme: VatTheme) -> &'static [u8] {
    let idx = (theme as usize).min(4);
    FULL_BG_CACHE[idx].get_or_init(|| {
        let mut dec = JpegDecoder::new(backdrop_bytes_for_theme(theme));
        let rgb = dec.decode().expect("embedded JPEG chapter backdrop valid");
        let (src_w, src_h) = dec.dimensions().unwrap_or((W_USIZE, H_USIZE));
        if src_w == W_USIZE && src_h == H_USIZE && rgb.len() == W_USIZE * H_USIZE * 3 {
            return rgb;
        }
        let mut out = vec![0u8; W_USIZE * H_USIZE * 3];
        for y in 0..H_USIZE {
            let sy = (y * src_h / H_USIZE).min(src_h.saturating_sub(1));
            for x in 0..W_USIZE {
                let sx = (x * src_w / W_USIZE).min(src_w.saturating_sub(1));
                let si = (sy * src_w + sx) * 3;
                let di = (y * W_USIZE + x) * 3;
                out[di..di + 3].copy_from_slice(&rgb[si..si + 3]);
            }
        }
        out
    })
}

/// Decodes each chapter's 1024x640 JPEG backdrop once and caches a crisp 240x150 RGBA tile
/// so all 75 Level Select cards paint real chapter coral-reef art instantaneously.
pub(crate) fn cached_thumb_backdrop(theme: VatTheme) -> &'static [u8] {
    let idx = (theme as usize).min(4);
    THUMB_CACHE[idx].get_or_init(|| {
        let mut dec = JpegDecoder::new(backdrop_bytes_for_theme(theme));
        let rgb = dec.decode().expect("embedded JPEG chapter backdrop valid");
        let (src_w, src_h) = dec.dimensions().unwrap_or((W_USIZE, H_USIZE));
        let mut out = vec![255u8; THUMB_CACHE_W * THUMB_CACHE_H * 4];
        for y in 0..THUMB_CACHE_H {
            let sy = (y * src_h / THUMB_CACHE_H).min(src_h.saturating_sub(1));
            for x in 0..THUMB_CACHE_W {
                let sx = (x * src_w / THUMB_CACHE_W).min(src_w.saturating_sub(1));
                let si = (sy * src_w + sx) * 3;
                let di = (y * THUMB_CACHE_W + x) * 4;
                out[di] = rgb[si];
                out[di + 1] = rgb[si + 1];
                out[di + 2] = rgb[si + 2];
                out[di + 3] = 255;
            }
        }
        out
    })
}

#[derive(Clone)]
pub(crate) struct CachedGlyph {
    pub metrics: Metrics,
    pub bitmap: Vec<u8>,
}

pub(crate) struct SpriteRgba {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
    pub spans: Vec<(u16, u16)>,
}

impl SpriteRgba {
    pub(crate) fn from_png(bytes: &[u8]) -> Self {
        let pm = Pixmap::decode_png(bytes).expect("valid embedded PNG sprite");
        let w = pm.width() as usize;
        let h = pm.height() as usize;
        let mut px = pm.take();
        let mut spans = Vec::with_capacity(h);
        for y in 0..h {
            let mut x0 = w as u16;
            let mut x1 = 0u16;
            for x in 0..w {
                let idx = (y * w + x) * 4;
                let a = px[idx + 3];
                if a < 14 {
                    px[idx] = 0;
                    px[idx + 1] = 0;
                    px[idx + 2] = 0;
                    px[idx + 3] = 0;
                } else {
                    if (x as u16) < x0 {
                        x0 = x as u16;
                    }
                    x1 = (x + 1) as u16;
                }
            }
            spans.push(if x0 >= x1 { (0, 0) } else { (x0, x1) });
        }
        Self { w, h, px, spans }
    }
}

pub(crate) struct ChamberMask {
    pub w: usize,
    pub h: usize,
    pub alpha: Vec<u8>,
    pub y_min: usize,
    pub y_max: usize,
}

impl ChamberMask {
    pub(crate) fn from_png(bytes: &[u8]) -> Self {
        let pm = Pixmap::decode_png(bytes).expect("valid embedded PNG mask");
        let w = pm.width() as usize;
        let h = pm.height() as usize;
        let raw = pm.data();
        let mut alpha = vec![0u8; w * h];
        let mut y_min = h;
        let mut y_max = 0usize;

        for y in 0..h {
            for x in 0..w {
                let v = raw[(y * w + x) * 4];
                alpha[y * w + x] = v;
                if v > 4 {
                    if y < y_min {
                        y_min = y;
                    }
                    if y > y_max {
                        y_max = y;
                    }
                }
            }
        }
        if y_min > y_max {
            y_min = 0;
            y_max = h.saturating_sub(1);
        }
        Self {
            w,
            h,
            alpha,
            y_min,
            y_max,
        }
    }
}

pub(crate) struct UnitSprites {
    pub shell: SpriteRgba,
    pub mask: ChamberMask,
    pub anchor_x: i32,
    pub anchor_y: i32,
    pub ped_dy: i32,
    pub hat_dy: f32,
    pub belly_dy: f32,
    pub ped_scale: f32,
}

impl UnitSprites {
    pub(crate) fn from_pair(
        shell_bytes: &[u8],
        mask_bytes: &[u8],
        anchor_frac_y: f32,
        ped_dy: i32,
        hat_dy_frac: f32,
        belly_dy: f32,
        ped_scale: f32,
    ) -> Self {
        let shell = SpriteRgba::from_png(shell_bytes);
        let mask = ChamberMask::from_png(mask_bytes);
        let anchor_x = (shell.w as i32) / 2;
        let anchor_y = ((shell.h as f32) * anchor_frac_y).round() as i32;
        let hat_dy = -((shell.h as f32) * hat_dy_frac);
        Self {
            shell,
            mask,
            anchor_x,
            anchor_y,
            ped_dy,
            hat_dy,
            belly_dy,
            ped_scale,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct BakeKey {
    pub mode: u8,
    pub theme: u8,
    pub backdrop: u8,
    pub level_num: u8,
    pub focus: u8,
    pub gen_hash: u64,
    pub wall_hash: u64,
}

pub(crate) fn pick_unit_spec<'a>(
    pod: &'a UnitSprites,
    spawners: &'a [UnitSprites; 5],
    forts: &'a [UnitSprites; 5],
    labs: &'a [UnitSprites; 3],
    boss: &'a UnitSprites,
    g: &Generator,
) -> &'a UnitSprites {
    match g.kind {
        GeneratorKind::House => pod,
        GeneratorKind::Barracks => &spawners[(g.level as usize).min(4)],
        GeneratorKind::Fort => &forts[(g.level as usize).min(4)],
        GeneratorKind::Lab => &labs[(g.level as usize).min(2)],
        GeneratorKind::Boss => boss,
    }
}
