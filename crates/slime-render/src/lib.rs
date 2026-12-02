use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use fontdue::{Font, FontSettings, Metrics};
use slime_core::{
    BackdropKind, Faction, Generator, GeneratorKind, LabWeapon, RadialAction, SimState,
    SlimeWall, StageMode, VatTheme, CANVAS_H, CANVAS_W, FORT_RANGE, STAGE_OFFSET_X,
    STAGE_OFFSET_Y,
};
use tiny_skia::Pixmap;
use zune_jpeg::JpegDecoder;

static BG_PRIMARY_JPG: &[u8] = include_bytes!("../../../assets/bg/bg_primary.jpg");
static BG_SECONDARY_JPG: &[u8] = include_bytes!("../../../assets/bg/bg_secondary.jpg");
static FONT_TTF: &[u8] = include_bytes!("../../../assets/fonts/DejaVuSans-Bold.ttf");

static SPR_PEDESTAL: &[u8] = include_bytes!("../../../assets/sprites/pedestal.png");
static SPR_ANCHOR: &[u8] = include_bytes!("../../../assets/sprites/anchor.png");

static SPR_POD_SHELL: &[u8] = include_bytes!("../../../assets/sprites/pod_shell.png");
static SPR_POD_MASK: &[u8] = include_bytes!("../../../assets/sprites/pod_mask.png");
static SPR_SPAWNER_SHELL: &[u8] = include_bytes!("../../../assets/sprites/spawner_shell.png");
static SPR_SPAWNER_MASK: &[u8] = include_bytes!("../../../assets/sprites/spawner_mask.png");
static SPR_FORT_SHELL: &[u8] = include_bytes!("../../../assets/sprites/fort_shell.png");
static SPR_FORT_MASK: &[u8] = include_bytes!("../../../assets/sprites/fort_mask.png");
static SPR_LAB_SHELL: &[u8] = include_bytes!("../../../assets/sprites/lab_shell.png");
static SPR_LAB_MASK: &[u8] = include_bytes!("../../../assets/sprites/lab_mask.png");
static SPR_BOSS_SHELL: &[u8] = include_bytes!("../../../assets/sprites/boss_shell.png");
static SPR_BOSS_MASK: &[u8] = include_bytes!("../../../assets/sprites/boss_mask.png");

const W_USIZE: usize = CANVAS_W as usize;
const H_USIZE: usize = CANVAS_H as usize;

#[derive(Clone)]
struct CachedGlyph {
    metrics: Metrics,
    bitmap: Vec<u8>,
}

/// Premultiplied RGBA sprite with tight per-row non-zero alpha spans.
struct SpriteRgba {
    w: usize,
    h: usize,
    px: Vec<u8>,
    spans: Vec<(u16, u16)>,
}

impl SpriteRgba {
    fn from_png(bytes: &[u8]) -> Self {
        let pm = Pixmap::decode_png(bytes).expect("valid embedded PNG sprite");
        let w = pm.width() as usize;
        let h = pm.height() as usize;
        let px = pm.take();
        let mut spans = Vec::with_capacity(h);
        for y in 0..h {
            let mut x0 = w as u16;
            let mut x1 = 0u16;
            for x in 0..w {
                let a = px[(y * w + x) * 4 + 3];
                if a > 2 {
                    if (x as u16) < x0 {
                        x0 = x as u16;
                    }
                    x1 = (x + 1) as u16;
                }
            }
            if x0 >= x1 {
                spans.push((0, 0));
            } else {
                spans.push((x0, x1));
            }
        }
        Self { w, h, px, spans }
    }
}

/// Interior liquid chamber mask with tight row spans and vertical bounds.
struct ChamberMask {
    w: usize,
    h: usize,
    alpha: Vec<u8>,
    spans: Vec<(u16, u16)>,
    y_min: usize,
    y_max: usize,
}

impl ChamberMask {
    fn from_png(bytes: &[u8]) -> Self {
        let pm = Pixmap::decode_png(bytes).expect("valid embedded PNG mask");
        let w = pm.width() as usize;
        let h = pm.height() as usize;
        let raw = pm.data();
        let mut alpha = vec![0u8; w * h];
        let mut spans = Vec::with_capacity(h);
        let mut y_min = h;
        let mut y_max = 0usize;

        for y in 0..h {
            let mut x0 = w as u16;
            let mut x1 = 0u16;
            for x in 0..w {
                let v = raw[(y * w + x) * 4];
                alpha[y * w + x] = v;
                if v > 4 {
                    if (x as u16) < x0 {
                        x0 = x as u16;
                    }
                    x1 = (x + 1) as u16;
                }
            }
            if x0 >= x1 {
                spans.push((0, 0));
            } else {
                spans.push((x0, x1));
                if y < y_min {
                    y_min = y;
                }
                if y > y_max {
                    y_max = y;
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
            spans,
            y_min,
            y_max,
        }
    }
}

struct UnitSprites {
    shell: SpriteRgba,
    mask: ChamberMask,
    anchor_x: i32,
    anchor_y: i32,
    ped_dy: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct BakeKey {
    mode: u8,
    theme: u8,
    backdrop: u8,
    focus: u8,
    gen_hash: u64,
    wall_hash: u64,
}

pub struct Renderer {
    bg_primary: Vec<u8>,
    bg_secondary: Vec<u8>,
    bg_baked: Vec<u8>,
    bake_key: Option<BakeKey>,

    pedestal: SpriteRgba,
    anchor: SpriteRgba,
    units: [UnitSprites; 5],
    boss_shell_themed: SpriteRgba,

    // Pre-baked radial stamps (premultiplied RGBA)
    packet_stamps: [[SpriteRgba; 4]; 6],
    bolt_stamps: [SpriteRgba; 6],
    bubble_stamps: [SpriteRgba; 3], // Freeze, Infect, Capture
    ambient_bubble: SpriteRgba,

    font: Font,
    glyphs: HashMap<(char, u16), CachedGlyph>,
    wave_scratch: Vec<f32>,
}

impl Renderer {
    pub fn new() -> Self {
        let bg_primary = decode_jpeg_rgba(BG_PRIMARY_JPG);
        let bg_secondary = decode_jpeg_rgba(BG_SECONDARY_JPG);

        let pedestal = SpriteRgba::from_png(SPR_PEDESTAL);
        let anchor = SpriteRgba::from_png(SPR_ANCHOR);

        let units = [
            // House (Pod)
            UnitSprites {
                shell: SpriteRgba::from_png(SPR_POD_SHELL),
                mask: ChamberMask::from_png(SPR_POD_MASK),
                anchor_x: 46,
                anchor_y: 39,
                ped_dy: 10,
            },
            // Barracks (Spawner)
            UnitSprites {
                shell: SpriteRgba::from_png(SPR_SPAWNER_SHELL),
                mask: ChamberMask::from_png(SPR_SPAWNER_MASK),
                anchor_x: 51,
                anchor_y: 78,
                ped_dy: 7,
            },
            // Fort
            UnitSprites {
                shell: SpriteRgba::from_png(SPR_FORT_SHELL),
                mask: ChamberMask::from_png(SPR_FORT_MASK),
                anchor_x: 59,
                anchor_y: 64,
                ped_dy: 12,
            },
            // Lab
            UnitSprites {
                shell: SpriteRgba::from_png(SPR_LAB_SHELL),
                mask: ChamberMask::from_png(SPR_LAB_MASK),
                anchor_x: 42,
                anchor_y: 52,
                ped_dy: 11,
            },
            // Boss
            UnitSprites {
                shell: SpriteRgba::from_png(SPR_BOSS_SHELL),
                mask: ChamberMask::from_png(SPR_BOSS_MASK),
                anchor_x: 110,
                anchor_y: 68,
                ped_dy: 0,
            },
        ];

        let packet_stamps = [0, 1, 2, 3, 4, 5].map(|fi| {
            let fac = Faction::from_u32(fi);
            [
                make_slime_stamp(20, fac),
                make_slime_stamp(26, fac),
                make_slime_stamp(32, fac),
                make_slime_stamp(40, fac),
            ]
        });
        let bolt_stamps = [0, 1, 2, 3, 4, 5].map(|fi| make_bolt_stamp(24, Faction::from_u32(fi)));
        let bubble_stamps = [
            make_bubble_stamp(15, LabWeapon::Freeze.fume_rgb()),
            make_bubble_stamp(15, LabWeapon::Infect.fume_rgb()),
            make_bubble_stamp(15, LabWeapon::Capture.fume_rgb()),
        ];
        let ambient_bubble = make_bubble_stamp(10, [155, 244, 255]);

        let font = Font::from_bytes(FONT_TTF, FontSettings::default())
            .expect("embedded font failed to parse");

        let boss_shell_themed = SpriteRgba {
            w: units[4].shell.w,
            h: units[4].shell.h,
            px: units[4].shell.px.clone(),
            spans: units[4].shell.spans.clone(),
        };

        let mut r = Self {
            bg_baked: bg_primary.clone(),
            bg_primary,
            bg_secondary,
            bake_key: None,
            pedestal,
            anchor,
            units,
            boss_shell_themed,
            packet_stamps,
            bolt_stamps,
            bubble_stamps,
            ambient_bubble,
            font,
            glyphs: HashMap::new(),
            wave_scratch: vec![0.0; 512],
        };
        r.prewarm_glyphs();
        r
    }

    fn prewarm_glyphs(&mut self) {
        let sizes = [11u16, 13, 15, 18, 22, 30];
        for sz in sizes {
            for b in 32u8..=126 {
                let ch = b as char;
                let (metrics, bitmap) = self.font.rasterize(ch, sz as f32);
                self.glyphs.insert((ch, sz), CachedGlyph { metrics, bitmap });
            }
            let (metrics, bitmap) = self.font.rasterize('\u{00B7}', sz as f32);
            self.glyphs.insert(('\u{00B7}', sz), CachedGlyph { metrics, bitmap });
        }
    }

    fn current_bake_key(&self, sim: &SimState) -> BakeKey {
        let mut gen_hash = 0xcbf29ce484222325u64;
        for g in &sim.generators {
            let v = ((g.x as i32) as u64)
                ^ (((g.y as i32) as u64) << 16)
                ^ ((g.kind as u64) << 32);
            gen_hash = (gen_hash ^ v).wrapping_mul(0x100000001b3);
        }
        let mut wall_hash = 0xcbf29ce484222325u64;
        for w in &sim.walls {
            let v = ((w.x1 as i32) as u64) ^ (((w.y2 as i32) as u64) << 20);
            wall_hash = (wall_hash ^ v).wrapping_mul(0x100000001b3);
        }
        BakeKey {
            mode: sim.mode as u8,
            theme: sim.theme as u8,
            backdrop: sim.backdrop as u8,
            focus: sim.unit_focus.map(|k| k as u8 + 1).unwrap_or(0),
            gen_hash,
            wall_hash,
        }
    }

    fn ensure_baked_bg(&mut self, sim: &SimState) {
        let key = self.current_bake_key(sim);
        if self.bake_key == Some(key) {
            return;
        }
        self.bake_key = Some(key);

        let src_bg = match sim.backdrop {
            BackdropKind::Primary => &self.bg_primary,
            BackdropKind::Secondary => &self.bg_secondary,
        };
        shade_background(src_bg, &mut self.bg_baked, sim.theme);

        // Darken background slightly on Menu/Victory for high-contrast UI cards
        if matches!(sim.mode, StageMode::MenuPreview | StageMode::VictoryPreview) {
            for px in self.bg_baked.chunks_exact_mut(4) {
                px[0] = ((px[0] as u16 * 155) >> 8) as u8;
                px[1] = ((px[1] as u16 * 165) >> 8) as u8;
                px[2] = ((px[2] as u16 * 175) >> 8) as u8;
            }
            return;
        }

        // Harmonize Boss's lower slime throne (y >= 98, feathered across 98..108) with local backdrop!
        let boss_base = &self.units[4].shell;
        let boss_tint = sample_local_tint(&self.bg_baked, 760, 470);
        self.boss_shell_themed.px.copy_from_slice(&boss_base.px);
        if sim.theme != VatTheme::EasyEmerald {
            for y in 98..boss_base.h {
                let mix = if y < 108 { (y - 98) * 18 } else { 180 };
                for x in 0..boss_base.w {
                    let i = (y * boss_base.w + x) * 4;
                    let a = boss_base.px[i + 3] as u32;
                    if a == 0 {
                        continue;
                    }
                    let r0 = boss_base.px[i] as u32;
                    let g0 = boss_base.px[i + 1] as u32;
                    let b0 = boss_base.px[i + 2] as u32;
                    let (tr, tg, tb) = tint_pedestal_px(r0, g0, b0, a, boss_tint);
                    let keep = 256 - mix as u32;
                    let m = mix as u32;
                    self.boss_shell_themed.px[i] = ((r0 * keep + tr * m) >> 8).min(a) as u8;
                    self.boss_shell_themed.px[i + 1] = ((g0 * keep + tg * m) >> 8).min(a) as u8;
                    self.boss_shell_themed.px[i + 2] = ((b0 * keep + tb * m) >> 8).min(a) as u8;
                }
            }
        }

        // Bake slim 0.80x corner-eyed slime anchors onto InteractiveArena & FactionsShowcase!
        if matches!(
            sim.mode,
            StageMode::InteractiveArena | StageMode::FactionsShowcase
        ) {
            let aw = (self.anchor.w as f32 * 0.80).round() as i32;
            let ah = (self.anchor.h as f32 * 0.80).round() as i32;
            let local_bl = sample_local_tint(&self.bg_baked, 90, 565);
            blit_anchor_preserve_eyes(
                &mut self.bg_baked,
                &self.anchor,
                0,
                H_USIZE as i32 - ah,
                aw,
                ah,
                local_bl,
                false,
            );
            let local_tr = sample_local_tint(&self.bg_baked, 930, 75);
            blit_anchor_preserve_eyes(
                &mut self.bg_baked,
                &self.anchor,
                W_USIZE as i32 - aw,
                0,
                aw,
                ah,
                local_tr,
                true,
            );
        }

        // Bake static interior dark-eyed viscous slime barrier tendrils
        for w in &sim.walls {
            bake_slime_barrier(&mut self.bg_baked, w);
        }

        // Bake background-matched dripping slime pedestals under every non-Boss unit!
        let is_single_zoom =
            sim.mode == StageMode::GeneratorFillLab && sim.unit_focus.is_some();
        let unit_scale: f32 = if is_single_zoom { 1.85 } else { 1.0 };

        for g in &sim.generators {
            if g.kind == GeneratorKind::Boss {
                continue;
            }
            let cx = (STAGE_OFFSET_X + g.x).round() as i32;
            let cy = (STAGE_OFFSET_Y + g.y).round() as i32;
            let spec = &self.units[g.kind as usize];
            let local_tint = sample_local_tint(&self.bg_baked, cx, cy + 20);
            if (unit_scale - 1.0).abs() < 0.01 {
                let ped_x = cx - (self.pedestal.w as i32) / 2;
                let ped_y = cy + spec.ped_dy;
                blit_sprite_tinted(&mut self.bg_baked, &self.pedestal, ped_x, ped_y, local_tint, 1.0);
            } else {
                let pw = (self.pedestal.w as f32 * unit_scale).round() as i32;
                let ph = (self.pedestal.h as f32 * unit_scale).round() as i32;
                let ped_x = cx - pw / 2;
                let ped_y = cy + ((spec.ped_dy as f32) * unit_scale).round() as i32;
                blit_sprite_scaled_tinted(
                    &mut self.bg_baked,
                    &self.pedestal,
                    ped_x,
                    ped_y,
                    pw,
                    ph,
                    local_tint,
                );
            }
        }
    }

    pub fn render_into(&mut self, sim: &SimState, out_rgba: &mut [u8]) {
        let expected = W_USIZE * H_USIZE * 4;
        assert!(out_rgba.len() >= expected);
        let dst = &mut out_rgba[..expected];

        self.ensure_baked_bg(sim);
        dst.copy_from_slice(&self.bg_baked);

        // Ambient micro-bubbles drifting in the vat
        for idx in 0..8 {
            let (bx, by, _) = sim.ambient_bubble_pos(idx);
            blit_sprite_raw(
                dst,
                &self.ambient_bubble,
                bx as i32 - 5,
                by as i32 - 5,
            );
        }

        if sim.mode == StageMode::MenuPreview {
            self.draw_menu_overlay(dst, sim);
            return;
        }
        if sim.mode == StageMode::VictoryPreview {
            self.draw_victory_overlay(dst, sim);
            return;
        }

        // Animated eye blinks on bottom-left & top-right corner slime anchors
        if matches!(
            sim.mode,
            StageMode::InteractiveArena | StageMode::FactionsShowcase
        ) {
            let blink = (sim.time * 0.9).sin();
            if blink > 0.94 {
                // Soft dark blink eyelid dot over main anchor eyes
                fill_circle_aa(dst, 108.0, 588.0, 3.5, [12, 22, 20, 220]);
                fill_circle_aa(dst, 120.0, 589.0, 3.0, [12, 22, 20, 220]);
            }
        }

        let is_single_zoom =
            sim.mode == StageMode::GeneratorFillLab && sim.unit_focus.is_some();
        let base_scale = if is_single_zoom { 1.85 } else { 1.0 };

        // Fort targeting range ring (on hover / selection / unit tester)
        for g in &sim.generators {
            if g.kind == GeneratorKind::Fort
                && (sim.selected_ids.contains(&g.id)
                    || sim.hovered_id == Some(g.id)
                    || (sim.mode == StageMode::GeneratorFillLab && !is_single_zoom))
            {
                let cx = STAGE_OFFSET_X + g.x;
                let cy = STAGE_OFFSET_Y + g.y;
                let rng = if sim.mode == StageMode::GeneratorFillLab {
                    54.0
                } else {
                    FORT_RANGE
                };
                let rgb = g.faction.palette().1;
                stroke_circle_dashed_aa(
                    dst,
                    cx,
                    cy,
                    rng,
                    1.6,
                    [rgb[0], rgb[1], rgb[2], 125],
                    14,
                    sim.time * 1.4,
                );
            }
        }

        // Selection rings + aiming lines
        for &sel in &sim.selected_ids {
            if let Some(g) = sim.generators.get(sel) {
                let cx = STAGE_OFFSET_X + g.x;
                let cy = STAGE_OFFSET_Y + g.y;
                let r = (g.hit_radius() + 6.0) + (sim.time * 4.5).sin() * 2.2;
                stroke_circle_aa(dst, cx, cy, r, 2.4, [120, 240, 255, 225]);
                stroke_circle_aa(dst, cx, cy, r + 3.5, 1.2, [120, 240, 255, 95]);

                if sim.mode == StageMode::InteractiveArena && sim.pending_weapon.is_none() {
                    let px = STAGE_OFFSET_X + sim.pointer_x;
                    let py = STAGE_OFFSET_Y + sim.pointer_y;
                    let (col, lw) = if let Some(hid) = sim.hovered_id {
                        if hid != sel {
                            ([130, 245, 255, 210], 2.5)
                        } else {
                            ([110, 220, 255, 120], 1.6)
                        }
                    } else {
                        ([110, 220, 255, 105], 1.6)
                    };
                    draw_dashed_line_aa(dst, cx, cy, px, py, lw, col, 12.0, sim.time * 24.0);
                }
            }
        }
        if let Some((lab_id, weapon)) = sim.pending_weapon {
            if let Some(g) = sim.generators.get(lab_id) {
                let cx = STAGE_OFFSET_X + g.x;
                let cy = STAGE_OFFSET_Y + g.y;
                let px = STAGE_OFFSET_X + sim.pointer_x;
                let py = STAGE_OFFSET_Y + sim.pointer_y;
                let c = weapon.fume_rgb();
                draw_dashed_line_aa(dst, cx, cy, px, py, 2.6, [c[0], c[1], c[2], 230], 10.0, sim.time * 36.0);
                stroke_circle_aa(dst, px, py, 16.0 + (sim.time * 6.0).sin() * 2.5, 2.2, [c[0], c[1], c[2], 235]);
            }
        }

        // Render all dynamic units (Liquid fill + Shell + Crystal/Status FX + Level pips + Number pill)
        for g in &sim.generators {
            self.draw_generator(dst, g, base_scale, is_single_zoom);
        }

        // Rising Lab weapon-colored bubbles/fumes!
        for b in &sim.weapon_bubbles {
            let p = (b.t / b.duration).clamp(0.0, 1.0);
            let alpha = ((1.0 - p) * 235.0) as u8;
            let (bx, by) = if is_single_zoom && !sim.generators.is_empty() {
                let g0 = &sim.generators[0];
                (g0.x + (b.x - g0.x) * base_scale, g0.y + (b.y - g0.y) * base_scale)
            } else {
                (b.x, b.y)
            };
            let cx = STAGE_OFFSET_X + bx;
            let cy = STAGE_OFFSET_Y + by;
            let stamp = &self.bubble_stamps[b.weapon as usize];
            if is_single_zoom {
                let sw = (stamp.w as f32 * 1.55).round() as i32;
                let sh = (stamp.h as f32 * 1.55).round() as i32;
                blit_sprite_scaled_alpha(dst, stamp, cx as i32 - sw / 2, cy as i32 - sh / 2, sw, sh, alpha);
            } else {
                blit_sprite_alpha(dst, stamp, cx as i32 - 7, cy as i32 - 7, alpha);
            }
        }

        // Flying packets with 39-frame squash-stretch & directional trail!
        for p in &sim.packets {
            let cx = STAGE_OFFSET_X + p.x;
            let cy = STAGE_OFFSET_Y + p.y;
            let sq = p.squash_factor();
            let rad = p.radius() * (if is_single_zoom { 1.35 } else { 1.0 });
            let size_idx = if rad < 11.0 {
                0
            } else if rad < 14.0 {
                1
            } else if rad < 17.5 {
                2
            } else {
                3
            };
            let stamp = &self.packet_stamps[p.faction as usize][size_idx];

            // Subtle velocity trail droplet behind packet
            let spd = (p.vx * p.vx + p.vy * p.vy).sqrt().max(1.0);
            let ux = p.vx / spd;
            let uy = p.vy / spd;
            let small_stamp = &self.packet_stamps[p.faction as usize][0];
            blit_sprite_alpha(
                dst,
                small_stamp,
                (cx - ux * rad * 0.9) as i32 - (small_stamp.w as i32) / 2,
                (cy - uy * rad * 0.9) as i32 - (small_stamp.h as i32) / 2,
                140,
            );

            // Squash-stretched main droplet
            let sw = (stamp.w as f32 * sq).round() as i32;
            let sh = (stamp.h as f32 / sq).round() as i32;
            blit_sprite_scaled_raw(dst, stamp, cx as i32 - sw / 2, cy as i32 - sh / 2, sw, sh);

            if p.units >= 4 {
                let txt = p.units.to_string();
                self.draw_text_centered(dst, &txt, cx, cy + 4.0, 11, [255, 255, 255, 255], true);
            }
        }

        // Fort crystal bolts + splash burst ripples
        for bolt in &sim.bolts {
            let cx = STAGE_OFFSET_X + bolt.x;
            let cy = STAGE_OFFSET_Y + bolt.y;
            let stamp = &self.bolt_stamps[bolt.faction as usize];
            if is_single_zoom {
                let sw = (stamp.w as f32 * 1.45).round() as i32;
                let sh = (stamp.h as f32 * 1.45).round() as i32;
                blit_sprite_scaled_raw(dst, stamp, cx as i32 - sw / 2, cy as i32 - sh / 2, sw, sh);
            } else {
                blit_sprite_raw(
                    dst,
                    stamp,
                    cx as i32 - (stamp.w as i32) / 2,
                    cy as i32 - (stamp.h as i32) / 2,
                );
            }
        }

        for sp in &sim.splashes {
            let p = (sp.t / sp.duration).clamp(0.0, 1.0);
            let r = 10.0 + sp.max_radius * p;
            let a = ((1.0 - p) * 210.0) as u8;
            let c = sp.faction.palette().1;
            stroke_circle_aa(
                dst,
                STAGE_OFFSET_X + sp.x,
                STAGE_OFFSET_Y + sp.y,
                r,
                3.2 * (1.0 - p * 0.5),
                [c[0], c[1], c[2], a],
            );
        }

        // Radial menu on single selected unit
        if sim.mode == StageMode::InteractiveArena && sim.selected_ids.len() == 1 {
            if let Some(sel) = sim.selected_id {
                self.draw_radial_menu(dst, sim, sel);
            }
        }

        // Marquee drag-select box
        if let Some((x0, y0, x1, y1)) = sim.marquee_rect() {
            let rx0 = STAGE_OFFSET_X + x0;
            let ry0 = STAGE_OFFSET_Y + y0;
            let rw = x1 - x0;
            let rh = y1 - y0;
            fill_rect_blend(dst, rx0 as i32, ry0 as i32, rw as i32, rh as i32, [60, 210, 255, 42]);
            stroke_rect_aa(dst, rx0 as i32, ry0 as i32, rw as i32, rh as i32, [120, 240, 255, 220]);
        }

        // Floating tags
        for tg in &sim.tags {
            let p = (tg.t / tg.duration).clamp(0.0, 1.0);
            let a = ((1.0 - p) * 255.0) as u8;
            self.draw_text_centered(
                dst,
                &tg.text,
                STAGE_OFFSET_X + tg.x,
                STAGE_OFFSET_Y + tg.y,
                15,
                [tg.color[0], tg.color[1], tg.color[2], a],
                true,
            );
        }

        // Minimal clean 2013-era HUD
        self.draw_hud(dst, sim, is_single_zoom);
    }

    fn draw_generator(
        &mut self,
        dst: &mut [u8],
        g: &Generator,
        base_scale: f32,
        is_single_zoom: bool,
    ) {
        let cx = STAGE_OFFSET_X + g.x;
        let cy = STAGE_OFFSET_Y + g.y;
        let (sq_x, sq_y) = g.squash_xy();
        let swell = g.swell_scale();
        let scale_x = base_scale * sq_x * if g.kind == GeneratorKind::Boss { 1.0 } else { (swell - 1.0) * 0.5 + 1.0 };
        let scale_y = base_scale * sq_y * if g.kind == GeneratorKind::Boss { 1.0 } else { (swell - 1.0) * 0.5 + 1.0 };

        let spec = &self.units[g.kind as usize];
        let shell_spr = if g.kind == GeneratorKind::Boss {
            &self.boss_shell_themed
        } else {
            &spec.shell
        };
        let ox = (cx - (spec.anchor_x as f32) * scale_x).round() as i32;
        let oy = (cy - (spec.anchor_y as f32) * scale_y).round() as i32;

        // 1. Dynamic Wavy Liquid Fill strictly in `g.faction.palette()`!
        let (base_rgb, hi_rgb, shade_rgb) = if g.frozen {
            ([145, 226, 255], [225, 252, 255], [72, 165, 210])
        } else {
            g.faction.palette()
        };
        let fill_pct = g.fill_ratio();

        if (scale_x - 1.0).abs() < 0.015 && (scale_y - 1.0).abs() < 0.015 {
            draw_chamber_liquid_fast(
                dst,
                &spec.mask,
                ox,
                oy,
                fill_pct,
                g.phase,
                base_rgb,
                hi_rgb,
                shade_rgb,
                g.infected,
                &mut self.wave_scratch,
            );
            blit_sprite_raw(dst, shell_spr, ox, oy);
        } else {
            let sw = (shell_spr.w as f32 * scale_x).round() as i32;
            let sh = (shell_spr.h as f32 * scale_y).round() as i32;
            draw_chamber_liquid_scaled(
                dst,
                &spec.mask,
                ox,
                oy,
                sw,
                sh,
                fill_pct,
                g.phase,
                base_rgb,
                hi_rgb,
                shade_rgb,
                g.infected,
            );
            blit_sprite_scaled_raw(dst, shell_spr, ox, oy, sw, sh);
        }

        // 2. Fort Crystal Crest Glow Flare when firing (NO gun barrels!)
        if g.kind == GeneratorKind::Fort && g.crystal_glow > 0.01 {
            let crest_y = cy - 36.0 * scale_y;
            let a = (g.crystal_glow * 220.0) as u8;
            let c = g.faction.palette().1;
            fill_circle_aa(dst, cx, crest_y, 16.0 * g.crystal_glow * scale_x, [c[0], c[1], c[2], a / 2]);
            fill_circle_aa(dst, cx, crest_y, 7.0 * g.crystal_glow * scale_x, [235, 252, 255, a]);
        }

        // 3. Morph / Upgrade Ring Pop Tween
        if g.morph_timer > 0.0 && g.morph_total > 0.0 {
            let p = 1.0 - (g.morph_timer / g.morph_total);
            let r = (18.0 + 36.0 * p) * scale_x;
            let a = ((1.0 - p) * 230.0) as u8;
            stroke_circle_aa(dst, cx, cy, r, 3.0, [255, 236, 128, a]);
        }

        // 4. Lab Weapon Indicator Badge & Charge Arc (while tank fill stays strictly owning faction color!)
        if let Some(w) = g.active_lab_weapon() {
            let wc = w.fume_rgb();
            let bx = cx + 26.0 * scale_x;
            let by = cy - 18.0 * scale_y;
            fill_circle_aa(dst, bx, by, 7.2, [10, 22, 30, 220]);
            fill_circle_aa(dst, bx, by, 5.0, [wc[0], wc[1], wc[2], 245]);
            if let Some((_, el, tot)) = g.lab_charge {
                let frac = (el / tot).clamp(0.0, 1.0);
                stroke_arc_aa(dst, bx, by, 9.5, frac, [wc[0], wc[1], wc[2], 235]);
            }
        }

        // 5. Frozen Ice Glaze / Infected Toxic Tag
        if g.frozen {
            stroke_circle_aa(dst, cx, cy, 30.0 * scale_x, 2.2, [175, 245, 255, 210]);
        } else if g.infected {
            stroke_circle_aa(dst, cx, cy, 30.0 * scale_x, 2.0, [145, 255, 52, 200]);
        }

        // 6. Crisp Tier Stars / Pips (L0..L4) + Compact Power Counter Pill
        let count_y = if g.kind == GeneratorKind::Boss {
            cy + 46.0 * scale_y
        } else {
            cy + 31.0 * scale_y
        };
        if g.kind.max_level() > 0 {
            let pip_y = count_y - 14.0;
            let n_pips = g.level as usize + 1;
            let spacing = 7.5;
            let start_x = cx - ((n_pips as f32 - 1.0) * spacing) * 0.5;
            for k in 0..n_pips {
                let px = start_x + (k as f32) * spacing;
                fill_circle_aa(dst, px, pip_y, 2.6, [255, 232, 118, 245]);
                fill_circle_aa(dst, px, pip_y, 1.2, [255, 255, 240, 255]);
            }
        }

        let pill_w = if g.units >= 100 { 42 } else { 34 };
        let pill_h = 17;
        let px0 = (cx as i32) - pill_w / 2;
        let py0 = (count_y as i32) - pill_h / 2;
        fill_rounded_rect_aa(dst, px0, py0, pill_w, pill_h, 6, [8, 18, 26, 215]);
        let fc = g.faction.palette().1;
        stroke_rounded_rect_aa(dst, px0, py0, pill_w, pill_h, 6, [fc[0], fc[1], fc[2], 195]);
        let num_txt = g.units.to_string();
        self.draw_text_centered(
            dst,
            &num_txt,
            cx,
            count_y + 4.5,
            13,
            [255, 255, 255, 255],
            false,
        );

        // Optional crisp label in Showcase / Tester mode
        if let Some(lbl) = g.label {
            let lbl_y = if is_single_zoom {
                cy + 110.0
            } else {
                count_y + 21.0
            };
            self.draw_text_centered(
                dst,
                lbl,
                cx,
                lbl_y,
                if is_single_zoom { 15 } else { 11 },
                [215, 246, 255, 235],
                true,
            );
        }
    }

    fn draw_radial_menu(&self, dst: &mut [u8], sim: &SimState, sel_id: usize) {
        let Some(g) = sim.generators.get(sel_id) else {
            return;
        };
        let btns = sim.radial_buttons_for(sel_id);
        if btns.is_empty() {
            return;
        }
        let scale = sim.radial_anim.clamp(0.05, 1.0);
        let gx = STAGE_OFFSET_X + g.x;
        let gy = STAGE_OFFSET_Y + g.y;
        stroke_circle_aa(dst, gx, gy, 58.0 * scale, 1.5, [130, 235, 255, 90]);

        for btn in btns {
            let bx = gx + (STAGE_OFFSET_X + btn.x - gx) * scale;
            let by = gy + (STAGE_OFFSET_Y + btn.y - gy) * scale;
            let r = btn.radius * scale;
            let bg = if btn.enabled {
                [16, 48, 68, 232]
            } else {
                [24, 30, 38, 185]
            };
            let rim = match btn.action {
                RadialAction::ChargeWeapon(w) => {
                    let c = w.fume_rgb();
                    [c[0], c[1], c[2], if btn.enabled { 245 } else { 110 }]
                }
                _ => {
                    if btn.enabled {
                        [110, 240, 255, 240]
                    } else {
                        [90, 110, 125, 130]
                    }
                }
            };
            fill_circle_aa(dst, bx, by, r, bg);
            stroke_circle_aa(dst, bx, by, r, 2.0, rim);

            let fg = if btn.enabled {
                [245, 252, 255, 255]
            } else {
                [145, 165, 178, 210]
            };
            self.draw_text_centered(dst, btn.title, bx, by - 1.0, 11, fg, false);
            let cost_s = format!("-{}", btn.cost);
            self.draw_text_centered(dst, &cost_s, bx, by + 11.0, 11, [255, 224, 120, fg[3]], false);
        }
    }

    fn draw_hud(&self, dst: &mut [u8], sim: &SimState, is_single_zoom: bool) {
        // Top-left compact badge
        let badge = match sim.mode {
            StageMode::InteractiveArena => format!("EXAMPLE LEVEL · {}", sim.theme.name()),
            StageMode::GeneratorFillLab if is_single_zoom => format!(
                "UNIT LAB · {} {} L{}",
                sim.tester_faction.name(),
                sim.unit_focus.unwrap().label(),
                sim.tester_level
            ),
            StageMode::GeneratorFillLab => format!("ALL UNITS & TIERS · {}", sim.theme.name()),
            StageMode::FactionsShowcase => format!("FACTIONS & BOSS · {}", sim.theme.name()),
            _ => "SLIME-SURGE".to_string(),
        };
        fill_rounded_rect_aa(dst, 14, 12, 275, 26, 8, [8, 20, 30, 195]);
        stroke_rounded_rect_aa(dst, 14, 12, 275, 26, 8, [96, 212, 238, 145]);
        self.draw_text_left(dst, &badge, 24.0, 29.0, 11, [220, 248, 255, 245]);

        // Top-center Jelly Go Smooth Faction Dominance Bar!
        if sim.mode == StageMode::InteractiveArena || sim.mode == StageMode::FactionsShowcase {
            let bx = 372i32;
            let by = 14i32;
            let bw = 280i32;
            let bh = 16i32;
            fill_rounded_rect_aa(dst, bx - 2, by - 2, bw + 4, bh + 4, 8, [6, 16, 24, 210]);
            let order = [
                Faction::Blue,
                Faction::Green,
                Faction::Orange,
                Faction::Red,
                Faction::Black,
            ];
            let mut cur_x = bx;
            let total_sum: f32 = order
                .iter()
                .map(|&f| sim.hud_shares[f as usize])
                .sum::<f32>()
                .max(0.001);
            for (idx, fac) in order.into_iter().enumerate() {
                let frac = sim.hud_shares[fac as usize] / total_sum;
                let seg_w = if idx == 4 {
                    (bx + bw) - cur_x
                } else {
                    (bw as f32 * frac).round() as i32
                };
                if seg_w > 0 {
                    let c = fac.palette().0;
                    fill_rect_blend(dst, cur_x, by, seg_w, bh, [c[0], c[1], c[2], 240]);
                    // Top glossy sheen along bar
                    let hi = fac.palette().1;
                    fill_rect_blend(dst, cur_x, by + 1, seg_w, 4, [hi[0], hi[1], hi[2], 140]);
                    cur_x += seg_w;
                }
            }
            stroke_rounded_rect_aa(dst, bx - 2, by - 2, bw + 4, bh + 4, 8, [135, 232, 255, 175]);
        }

        // Bottom hint strip in Example Level
        if sim.mode == StageMode::InteractiveArena {
            let hint = if sim.pending_weapon.is_some() {
                "Click ANY generator to unleash Lab Weapon!"
            } else if sim.selected_ids.len() > 1 {
                "Multi-Selected: click target (50%) or double-click <0.5s (100%)"
            } else {
                "Click/Drag: 50% | Dbl-Click: 100% | Box-Drag: Marquee | Space: Spawners"
            };
            fill_rounded_rect_aa(dst, 242, 608, 540, 22, 7, [6, 16, 24, 175]);
            self.draw_text_centered(dst, hint, 512.0, 623.0, 11, [175, 232, 246, 230], false);
        }
    }

    fn draw_menu_overlay(&self, dst: &mut [u8], _sim: &SimState) {
        fill_rounded_rect_aa(dst, 262, 130, 500, 360, 20, [8, 22, 34, 210]);
        stroke_rounded_rect_aa(dst, 262, 130, 500, 360, 20, [110, 232, 255, 205]);
        self.draw_text_centered(dst, "SLIME-SURGE", 512.0, 212.0, 30, [130, 245, 255, 255], true);
        self.draw_text_centered(
            dst,
            "TACTICAL BIO-VAT CONQUEST",
            512.0,
            246.0,
            13,
            [180, 232, 244, 230],
            false,
        );
        fill_rounded_rect_aa(dst, 392, 290, 240, 48, 12, [20, 136, 220, 245]);
        stroke_rounded_rect_aa(dst, 392, 290, 240, 48, 12, [155, 244, 255, 255]);
        self.draw_text_centered(dst, "PLAY EXAMPLE LEVEL", 512.0, 320.0, 15, [255, 255, 255, 255], true);

        fill_rounded_rect_aa(dst, 392, 356, 240, 44, 12, [18, 72, 92, 230]);
        stroke_rounded_rect_aa(dst, 392, 356, 240, 44, 12, [105, 215, 235, 200]);
        self.draw_text_centered(dst, "UNIT & ANIM TESTER", 512.0, 383.0, 13, [215, 246, 255, 255], false);
    }

    fn draw_victory_overlay(&self, dst: &mut [u8], _sim: &SimState) {
        fill_rounded_rect_aa(dst, 282, 155, 460, 310, 20, [8, 22, 34, 218]);
        stroke_rounded_rect_aa(dst, 282, 155, 460, 310, 20, [115, 248, 192, 220]);
        self.draw_text_centered(dst, "VAT CONQUERED!", 512.0, 236.0, 30, [130, 255, 195, 255], true);
        self.draw_text_centered(dst, "All hostile slime colonies neutralized.", 512.0, 276.0, 13, [215, 244, 255, 235], false);
        for star in 0..3 {
            let sx = 442.0 + (star as f32) * 70.0;
            fill_circle_aa(dst, sx, 336.0, 18.0, [255, 220, 68, 245]);
            fill_circle_aa(dst, sx, 336.0, 9.0, [255, 250, 200, 255]);
        }
    }

    fn measure_text(&self, text: &str, size: u16) -> f32 {
        let mut w = 0.0f32;
        for ch in text.chars() {
            if let Some(g) = self.glyphs.get(&(ch, size)) {
                w += g.metrics.advance_width;
            }
        }
        w
    }

    fn draw_text_centered(
        &self,
        dst: &mut [u8],
        text: &str,
        cx: f32,
        baseline_y: f32,
        size: u16,
        rgba: [u8; 4],
        shadow: bool,
    ) {
        let w = self.measure_text(text, size);
        let x0 = cx - w * 0.5;
        if shadow {
            self.draw_text_left(
                dst,
                text,
                x0 + 1.0,
                baseline_y + 1.5,
                size,
                [0, 8, 14, rgba[3]],
            );
        }
        self.draw_text_left(dst, text, x0, baseline_y, size, rgba);
    }

    fn draw_text_left(&self, dst: &mut [u8], text: &str, start_x: f32, baseline_y: f32, size: u16, rgba: [u8; 4]) {
        let mut cursor_x = start_x;
        let alpha_mul = rgba[3] as u32;
        for ch in text.chars() {
            let Some(g) = self.glyphs.get(&(ch, size)) else {
                continue;
            };
            let gx0 = (cursor_x + g.metrics.xmin as f32).round() as i32;
            let gy0 = (baseline_y - g.metrics.height as f32 - g.metrics.ymin as f32).round() as i32;
            for row in 0..g.metrics.height {
                let dy = gy0 + row as i32;
                if dy < 0 || dy >= H_USIZE as i32 {
                    continue;
                }
                let dy_u = dy as usize;
                for col in 0..g.metrics.width {
                    let dx = gx0 + col as i32;
                    if dx < 0 || dx >= W_USIZE as i32 {
                        continue;
                    }
                    let cov = g.bitmap[row * g.metrics.width + col] as u32;
                    if cov == 0 {
                        continue;
                    }
                    let a = (cov * alpha_mul) / 255;
                    let ia = 255 - a;
                    let di = (dy_u * W_USIZE + dx as usize) * 4;
                    dst[di] = ((rgba[0] as u32 * a + dst[di] as u32 * ia) >> 8) as u8;
                    dst[di + 1] = ((rgba[1] as u32 * a + dst[di + 1] as u32 * ia) >> 8) as u8;
                    dst[di + 2] = ((rgba[2] as u32 * a + dst[di + 2] as u32 * ia) >> 8) as u8;
                }
            }
            cursor_x += g.metrics.advance_width;
        }
    }
}

fn decode_jpeg_rgba(bytes: &[u8]) -> Vec<u8> {
    let mut dec = JpegDecoder::new(bytes);
    let rgb = dec.decode().expect("embedded JPEG failed to decode");
    let info = dec.info().expect("JPEG info missing");
    assert_eq!(info.width as usize, W_USIZE);
    assert_eq!(info.height as usize, H_USIZE);
    let mut rgba = Vec::with_capacity(W_USIZE * H_USIZE * 4);
    for px in rgb.chunks_exact(3) {
        rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
    }
    rgba
}

fn shade_background(src: &[u8], dst: &mut [u8], theme: VatTheme) {
    for (d, s) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
        let r = s[0] as f32;
        let g = s[1] as f32;
        let b = s[2] as f32;
        let (nr, ng, nb) = match theme {
            VatTheme::EasyEmerald => (r * 0.96, g * 1.03, b * 0.96),
            VatTheme::EasyAqua => (r * 0.80, g * 1.02, b * 1.15),
            VatTheme::MidDeepSea => (r * 0.50, g * 0.72, b * 1.18 + g * 0.08),
            VatTheme::HardViolet => (r * 0.72 + g * 0.45, g * 0.36 + b * 0.08, b * 0.92 + g * 0.30),
            VatTheme::HardCrimson => (r * 1.10 + g * 0.65, g * 0.25 + r * 0.12, b * 0.56 + g * 0.12),
        };
        d[0] = nr.clamp(0.0, 255.0) as u8;
        d[1] = ng.clamp(0.0, 255.0) as u8;
        d[2] = nb.clamp(0.0, 255.0) as u8;
        d[3] = 255;
    }
}

fn sample_local_tint(bg: &[u8], cx: i32, cy: i32) -> [u8; 3] {
    let mut sr = 0u32;
    let mut sg = 0u32;
    let mut sb = 0u32;
    let mut cnt = 0u32;
    for dy in (-12..=12).step_by(6) {
        for dx in (-12..=12).step_by(6) {
            let x = (cx + dx).clamp(0, W_USIZE as i32 - 1) as usize;
            let y = (cy + dy).clamp(0, H_USIZE as i32 - 1) as usize;
            let i = (y * W_USIZE + x) * 4;
            sr += bg[i] as u32;
            sg += bg[i + 1] as u32;
            sb += bg[i + 2] as u32;
            cnt += 1;
        }
    }
    let r = (sr / cnt) as f32;
    let g = (sg / cnt) as f32;
    let b = (sb / cnt) as f32;
    // Softly lift local backdrop hue so pedestals look silky, never neon-clipped!
    let lum = (0.299 * r + 0.587 * g + 0.114 * b).max(40.0);
    let boost = (132.0 / lum).clamp(1.05, 1.50);
    [
        (r * boost + 10.0).clamp(32.0, 245.0) as u8,
        (g * boost + 12.0).clamp(32.0, 245.0) as u8,
        (b * boost + 14.0).clamp(36.0, 245.0) as u8,
    ]
}

fn bake_slime_barrier(dst: &mut [u8], w: &SlimeWall) {
    let dx = w.x2 - w.x1;
    let dy = w.y2 - w.y1;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let pad = (w.thickness + 14.0) as i32;
    let min_x = (w.x1.min(w.x2) as i32 - pad + STAGE_OFFSET_X as i32).max(0);
    let max_x = (w.x1.max(w.x2) as i32 + pad + STAGE_OFFSET_X as i32).min(W_USIZE as i32 - 1);
    let min_y = (w.y1.min(w.y2) as i32 - pad + STAGE_OFFSET_Y as i32).max(0);
    let max_y = (w.y1.max(w.y2) as i32 + pad + STAGE_OFFSET_Y as i32).min(H_USIZE as i32 - 1);

    let ax = STAGE_OFFSET_X + w.x1;
    let ay = STAGE_OFFSET_Y + w.y1;
    let bx = STAGE_OFFSET_X + w.x2;
    let by = STAGE_OFFSET_Y + w.y2;

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let fx = px as f32;
            let fy = py as f32;
            let t = (((fx - ax) * dx + (fy - ay) * dy) / (len * len)).clamp(0.0, 1.0);
            let cx = ax + dx * t;
            let cy = ay + dy * t;
            // Viscous organic hourglass shape: bulbous anchors at t=0,1 and sleek pinched waist at t=0.5!
            let pinch = 1.0 - 0.36 * (t * PI).sin() + 0.16 * (t * TAU * 2.0).cos();
            let rad = w.thickness * pinch;
            let dist = ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy)).sqrt();
            if dist > rad + 1.5 {
                continue;
            }
            let edge_a = ((rad + 1.2 - dist) / 1.8).clamp(0.0, 1.0);
            let u = dist / rad.max(1.0);
            let hl = ((fx - cx) * -0.55 + (fy - cy) * -0.65) / rad.max(1.0);
            let (r, g, b) = if u > 0.84 {
                // Dark glossy obsidian border
                (8.0, 22.0, 22.0)
            } else if hl > 0.36 && u < 0.72 {
                // Glossy inner specular teal sheen
                (68.0, 148.0, 138.0)
            } else {
                // Deep obsidian-teal bio-slime body
                let v = 1.0 - u * 0.55;
                (14.0 + 22.0 * v, 44.0 + 48.0 * v, 42.0 + 44.0 * v)
            };
            let di = (py as usize * W_USIZE + px as usize) * 4;
            let ia = 1.0 - edge_a;
            dst[di] = (r * edge_a + dst[di] as f32 * ia) as u8;
            dst[di + 1] = (g * edge_a + dst[di + 1] as f32 * ia) as u8;
            dst[di + 2] = (b * edge_a + dst[di + 2] as f32 * ia) as u8;
        }
    }

    // Small amber corner-anchor eyes nestled in top & bottom slime bulbs!
    for &(ex, ey, er) in &[
        (ax - 3.5, ay - 2.0, 3.2),
        (ax + 4.0, ay + 1.0, 2.5),
        (bx - 3.0, by - 1.5, 2.8),
        (bx + 3.8, by + 2.0, 3.3),
    ] {
        fill_circle_aa(dst, ex, ey, er + 1.2, [6, 14, 14, 240]);
        fill_circle_aa(dst, ex, ey, er, [255, 208, 52, 250]);
        fill_circle_aa(dst, ex + 0.5, ey + 0.3, er * 0.42, [10, 14, 14, 255]);
        fill_circle_aa(dst, ex - 0.7, ey - 0.7, 0.9, [255, 252, 230, 240]);
    }
}

fn draw_chamber_liquid_fast(
    dst: &mut [u8],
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
    let clamped_fill = fill_pct.clamp(0.08, 1.05);
    let y_cut_base = mask.y_max as f32 - span_h * clamped_fill;
    let overcharge = (fill_pct - 1.0).max(0.0);

    for x in 0..mask.w.min(wave_buf.len()) {
        let fx = x as f32;
        wave_buf[x] = y_cut_base
            + (fx * 0.17 + phase).sin() * 1.8
            + (fx * 0.09 - phase * 1.3).cos() * 0.8;
    }

    let y_start = (y_cut_base.floor() as isize - 4).max(mask.y_min as isize) as usize;
    let inv_depth = 1.0 / (mask.y_max as f32 - y_cut_base).max(6.0);

    for y in y_start..=mask.y_max {
        let dy = oy + y as i32;
        if dy < 0 || dy >= H_USIZE as i32 {
            continue;
        }
        let (x0, x1) = mask.spans[y];
        if x0 >= x1 {
            continue;
        }
        let dy_u = dy as usize;
        let fy = y as f32;
        let row_off = y * mask.w;

        for x in (x0 as usize)..(x1 as usize) {
            let dx = ox + x as i32;
            if dx < 0 || dx >= W_USIZE as i32 {
                continue;
            }
            let ma = mask.alpha[row_off + x] as u32;
            if ma <= 4 {
                continue;
            }
            let yc = wave_buf[x];
            if fy < yc - 1.5 {
                continue;
            }
            let edge = ((fy - (yc - 1.5)) * 115.0).clamp(0.0, 255.0) as u32;
            let sa = (ma * edge * 238) >> 16; // ~93% max fill opacity for crisp depth
            if sa == 0 {
                continue;
            }
            let (r, g, b) = if (fy - yc).abs() < 2.2 {
                (hi[0] as u32, hi[1] as u32, hi[2] as u32)
            } else {
                let v = ((fy - yc) * inv_depth).clamp(0.0, 1.0);
                let top_mix = ((1.0 - v) * 255.0) as u32;
                let bot_mix = (v * 255.0) as u32;
                let mut rr = (hi[0] as u32 * (top_mix >> 1) + base[0] as u32 * 180 + shade[0] as u32 * (bot_mix >> 1)) >> 8;
                let mut gg = (hi[1] as u32 * (top_mix >> 1) + base[1] as u32 * 180 + shade[1] as u32 * (bot_mix >> 1)) >> 8;
                let mut bb = (hi[2] as u32 * (top_mix >> 1) + base[2] as u32 * 180 + shade[2] as u32 * (bot_mix >> 1)) >> 8;
                if overcharge > 0.01 {
                    let boost = (overcharge * 75.0) as u32;
                    rr = (rr + boost).min(255);
                    gg = (gg + boost).min(255);
                    bb = (bb + boost).min(255);
                }
                if infected {
                    gg = (gg + 55).min(255);
                }
                (rr.min(255), gg.min(255), bb.min(255))
            };
            let ia = 255 - sa;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] = ((r * sa + dst[di] as u32 * ia) >> 8) as u8;
            dst[di + 1] = ((g * sa + dst[di + 1] as u32 * ia) >> 8) as u8;
            dst[di + 2] = ((b * sa + dst[di + 2] as u32 * ia) >> 8) as u8;
        }
    }
}

fn draw_chamber_liquid_scaled(
    dst: &mut [u8],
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
    let y_cut_base = mask.y_max as f32 - span_h * fill_pct.clamp(0.08, 1.05);
    let inv_depth = 1.0 / (mask.y_max as f32 - y_cut_base).max(6.0);
    let sx_ratio = mask.w as f32 / sw as f32;
    let sy_ratio = mask.h as f32 / sh as f32;

    for ty in 0..sh {
        let dy = oy + ty;
        if dy < 0 || dy >= H_USIZE as i32 {
            continue;
        }
        let fy = (ty as f32 + 0.5) * sy_ratio;
        let my = (fy as usize).min(mask.h - 1);
        if my < mask.y_min || my > mask.y_max || fy < y_cut_base - 4.0 {
            continue;
        }
        let row_off = my * mask.w;
        for tx in 0..sw {
            let dx = ox + tx;
            if dx < 0 || dx >= W_USIZE as i32 {
                continue;
            }
            let fx = (tx as f32 + 0.5) * sx_ratio;
            let mx = (fx as usize).min(mask.w - 1);
            let ma = mask.alpha[row_off + mx] as u32;
            if ma <= 4 {
                continue;
            }
            let yc = y_cut_base + (fx * 0.17 + phase).sin() * 1.8 + (fx * 0.09 - phase * 1.3).cos() * 0.8;
            if fy < yc - 1.5 {
                continue;
            }
            let edge = ((fy - (yc - 1.5)) * 115.0).clamp(0.0, 255.0) as u32;
            let sa = (ma * edge * 238) >> 16;
            if sa == 0 {
                continue;
            }
            let (r, g, b) = if (fy - yc).abs() < 2.2 {
                (hi[0] as u32, hi[1] as u32, hi[2] as u32)
            } else {
                let v = ((fy - yc) * inv_depth).clamp(0.0, 1.0);
                let top_mix = ((1.0 - v) * 255.0) as u32;
                let bot_mix = (v * 255.0) as u32;
                let rr = (hi[0] as u32 * (top_mix >> 1) + base[0] as u32 * 180 + shade[0] as u32 * (bot_mix >> 1)) >> 8;
                let mut gg = (hi[1] as u32 * (top_mix >> 1) + base[1] as u32 * 180 + shade[1] as u32 * (bot_mix >> 1)) >> 8;
                let bb = (hi[2] as u32 * (top_mix >> 1) + base[2] as u32 * 180 + shade[2] as u32 * (bot_mix >> 1)) >> 8;
                if infected {
                    gg = (gg + 55).min(255);
                }
                (rr.min(255), gg.min(255), bb.min(255))
            };
            let ia = 255 - sa;
            let di = (dy as usize * W_USIZE + dx as usize) * 4;
            dst[di] = ((r * sa + dst[di] as u32 * ia) >> 8) as u8;
            dst[di + 1] = ((g * sa + dst[di + 1] as u32 * ia) >> 8) as u8;
            dst[di + 2] = ((b * sa + dst[di + 2] as u32 * ia) >> 8) as u8;
        }
    }
}

/// Premultiplied RGBA sprite blit skipping empty borders via precomputed row spans.
fn blit_sprite_raw(dst: &mut [u8], spr: &SpriteRgba, ox: i32, oy: i32) {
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
            dst[di + 1] = (spr.px[si + 1] as u32 + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 2] = (spr.px[si + 2] as u32 + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
        }
    }
}

fn blit_sprite_alpha(dst: &mut [u8], spr: &SpriteRgba, ox: i32, oy: i32, alpha: u8) {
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
            dst[di] = (((spr.px[si] as u32 * amul) >> 8) + ((dst[di] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 1] = (((spr.px[si + 1] as u32 * amul) >> 8) + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 2] = (((spr.px[si + 2] as u32 * amul) >> 8) + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
        }
    }
}

#[inline]
fn sample_bilinear_pm(spr: &SpriteRgba, u: f32, v: f32) -> [u32; 4] {
    let fx = u.clamp(0.0, (spr.w - 1) as f32);
    let fy = v.clamp(0.0, (spr.h - 1) as f32);
    let x0 = fx.floor() as usize;
    let y0 = fy.floor() as usize;
    let x1 = (x0 + 1).min(spr.w - 1);
    let y1 = (y0 + 1).min(spr.h - 1);
    let wx = ((fx - x0 as f32) * 256.0) as u32;
    let wy = ((fy - y0 as f32) * 256.0) as u32;
    let iwx = 256 - wx;
    let iwy = 256 - wy;
    let i00 = (y0 * spr.w + x0) * 4;
    let i10 = (y0 * spr.w + x1) * 4;
    let i01 = (y1 * spr.w + x0) * 4;
    let i11 = (y1 * spr.w + x1) * 4;
    let w00 = iwx * iwy;
    let w10 = wx * iwy;
    let w01 = iwx * wy;
    let w11 = wx * wy;
    [
        (spr.px[i00] as u32 * w00 + spr.px[i10] as u32 * w10 + spr.px[i01] as u32 * w01 + spr.px[i11] as u32 * w11) >> 16,
        (spr.px[i00 + 1] as u32 * w00 + spr.px[i10 + 1] as u32 * w10 + spr.px[i01 + 1] as u32 * w01 + spr.px[i11 + 1] as u32 * w11) >> 16,
        (spr.px[i00 + 2] as u32 * w00 + spr.px[i10 + 2] as u32 * w10 + spr.px[i01 + 2] as u32 * w01 + spr.px[i11 + 2] as u32 * w11) >> 16,
        (spr.px[i00 + 3] as u32 * w00 + spr.px[i10 + 3] as u32 * w10 + spr.px[i01 + 3] as u32 * w01 + spr.px[i11 + 3] as u32 * w11) >> 16,
    ]
}

fn blit_sprite_scaled_raw(dst: &mut [u8], spr: &SpriteRgba, ox: i32, oy: i32, sw: i32, sh: i32) {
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

fn blit_sprite_scaled_alpha(dst: &mut [u8], spr: &SpriteRgba, ox: i32, oy: i32, sw: i32, sh: i32, alpha: u8) {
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
            dst[di + 1] = (((p[1] * amul) >> 8) + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 2] = (((p[2] * amul) >> 8) + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
        }
    }
}

#[inline]
fn tint_pedestal_px(r0: u32, g0: u32, b0: u32, a: u32, tint: [u8; 3]) -> (u32, u32, u32) {
    let lum = (77 * r0 + 150 * g0 + 29 * b0) >> 8;
    // Softly match local vat hue without clipping midtones, preserving glossy white rim highlights!
    let mut sr = (lum * tint[0] as u32) / 185;
    let mut sg = (lum * tint[1] as u32) / 185;
    let mut sb = (lum * tint[2] as u32) / 185;
    let hi_thresh = (a * 195) >> 8;
    if lum > hi_thresh {
        let spec = ((lum - hi_thresh) * 255) / (a - hi_thresh).max(1);
        sr = sr + (((a.saturating_sub(sr)) * spec) >> 9);
        sg = sg + (((a.saturating_sub(sg)) * spec) >> 9);
        sb = sb + (((a.saturating_sub(sb)) * spec) >> 9);
    }
    (sr.min(a), sg.min(a), sb.min(a))
}

fn blit_sprite_tinted(
    dst: &mut [u8],
    spr: &SpriteRgba,
    ox: i32,
    oy: i32,
    tint: [u8; 3],
    opacity: f32,
) {
    let om = (opacity * 255.0) as u32;
    for y in 0..spr.h {
        let dy = oy + y as i32;
        if dy < 0 || dy >= H_USIZE as i32 {
            continue;
        }
        let (x0, x1) = spr.spans[y];
        if x0 >= x1 {
            continue;
        }
        let row_src = y * spr.w;
        let dy_u = dy as usize;
        for x in (x0 as usize)..(x1 as usize) {
            let dx = ox + x as i32;
            if dx < 0 || dx >= W_USIZE as i32 {
                continue;
            }
            let si = (row_src + x) * 4;
            let a = (spr.px[si + 3] as u32 * om) >> 8;
            if a == 0 {
                continue;
            }
            let (sr, sg, sb) = tint_pedestal_px(
                (spr.px[si] as u32 * om) >> 8,
                (spr.px[si + 1] as u32 * om) >> 8,
                (spr.px[si + 2] as u32 * om) >> 8,
                a,
                tint,
            );
            let ia = 255 - a;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] = (sr + ((dst[di] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 1] = (sg + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 2] = (sb + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
        }
    }
}

fn blit_sprite_scaled_tinted(
    dst: &mut [u8],
    spr: &SpriteRgba,
    ox: i32,
    oy: i32,
    sw: i32,
    sh: i32,
    tint: [u8; 3],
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
            let (sr, sg, sb) = tint_pedestal_px(p[0], p[1], p[2], a, tint);
            let ia = 255 - a;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] = (sr + ((dst[di] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 1] = (sg + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 2] = (sb + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
        }
    }
}

fn blit_anchor_preserve_eyes(
    dst: &mut [u8],
    spr: &SpriteRgba,
    ox: i32,
    oy: i32,
    sw: i32,
    sh: i32,
    tint: [u8; 3],
    flip_180: bool,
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
        let sv = if flip_180 { (sh - 1 - ty) as f32 * sy_r } else { ty as f32 * sy_r };
        let dy_u = dy as usize;
        for tx in 0..sw {
            let dx = ox + tx;
            if dx < 0 || dx >= W_USIZE as i32 {
                continue;
            }
            let su = if flip_180 { (sw - 1 - tx) as f32 * sx_r } else { tx as f32 * sx_r };
            let p = sample_bilinear_pm(spr, su, sv);
            let a = p[3];
            if a == 0 {
                continue;
            }
            let r0 = p[0];
            let g0 = p[1];
            let b0 = p[2];
            let (sr, sg, sb) = if r0 > b0 + 18 {
                (r0, g0, b0)
            } else {
                let rr = ((r0 * 175 + ((r0 * tint[0] as u32) >> 8) * 80) >> 8).min(a);
                let gg = ((g0 * 175 + ((g0 * tint[1] as u32) >> 8) * 80) >> 8).min(a);
                let bb = ((b0 * 175 + ((b0 * tint[2] as u32) >> 8) * 80) >> 8).min(a);
                (rr, gg, bb)
            };
            let ia = 255 - a;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] = (sr + ((dst[di] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 1] = (sg + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 2] = (sb + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
        }
    }
}

fn make_slime_stamp(sz: usize, fac: Faction) -> SpriteRgba {
    let (base, hi, shade) = fac.palette();
    let mut px = vec![0u8; sz * sz * 4];
    let mut spans = Vec::with_capacity(sz);
    let c = (sz as f32 - 1.0) * 0.5;
    let r = c - 1.0;

    for y in 0..sz {
        let mut x0 = sz as u16;
        let mut x1 = 0u16;
        for x in 0..sz {
            let dx = x as f32 - c;
            let dy = y as f32 - c;
            let dist = (dx * dx + dy * dy).sqrt();
            let u = dist / r;
            if u > 1.05 {
                continue;
            }
            let a = ((1.05 - u) * 5.0).clamp(0.0, 1.0);
            let (cr, cg, cb) = if u > 0.78 {
                (shade[0] as f32 * 0.65, shade[1] as f32 * 0.65, shade[2] as f32 * 0.65)
            } else {
                let dspec = ((dx + r * 0.30).powi(2) + (dy + r * 0.30).powi(2)).sqrt() / (r * 0.35);
                if dspec < 0.75 {
                    let s = 1.0 - dspec;
                    (
                        hi[0] as f32 * (1.0 - s) + 255.0 * s,
                        hi[1] as f32 * (1.0 - s) + 255.0 * s,
                        hi[2] as f32 * (1.0 - s) + 255.0 * s,
                    )
                } else {
                    (
                        base[0] as f32 * (1.0 - u * 0.3) + hi[0] as f32 * (1.0 - u) * 0.35,
                        base[1] as f32 * (1.0 - u * 0.3) + hi[1] as f32 * (1.0 - u) * 0.35,
                        base[2] as f32 * (1.0 - u * 0.3) + hi[2] as f32 * (1.0 - u) * 0.35,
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
    SpriteRgba { w: sz, h: sz, px, spans }
}

fn make_bolt_stamp(sz: usize, fac: Faction) -> SpriteRgba {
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
            let star = ((dx + dy) / r).min(radial);
            if star > 1.0 {
                continue;
            }
            let a = (1.0 - star).powf(1.4);
            let core = (1.0 - radial * 2.2).clamp(0.0, 1.0);
            let cr = hi[0] as f32 * (1.0 - core) + 255.0 * core;
            let cg = hi[1] as f32 * (1.0 - core) + 255.0 * core;
            let cb = hi[2] as f32 * (1.0 - core) + 255.0 * core;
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
    SpriteRgba { w: sz, h: sz, px, spans }
}

fn make_bubble_stamp(sz: usize, rgb: [u8; 3]) -> SpriteRgba {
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
            let rim = (u * u) * 0.72 + 0.24;
            let edge = ((1.0 - u) * 4.0).clamp(0.0, 1.0);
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
    SpriteRgba { w: sz, h: sz, px, spans }
}

// ---------- Fast Zero-Alloc AA Primitives ----------

#[inline]
fn blend_px(dst: &mut [u8], x: i32, y: i32, r: u8, g: u8, b: u8, a: u8) {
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

fn fill_circle_aa(dst: &mut [u8], cx: f32, cy: f32, r: f32, rgba: [u8; 4]) {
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

fn stroke_circle_aa(dst: &mut [u8], cx: f32, cy: f32, r: f32, thickness: f32, rgba: [u8; 4]) {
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
                let a = (rgba[3] as f32 * cov) as u8;
                blend_px(dst, x, y, rgba[0], rgba[1], rgba[2], a);
            }
        }
    }
}

fn stroke_circle_dashed_aa(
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
                    blend_px(dst, x, y, rgba[0], rgba[1], rgba[2], (rgba[3] as f32 * cov) as u8);
                }
            }
        }
    }
}

fn stroke_arc_aa(dst: &mut [u8], cx: f32, cy: f32, r: f32, frac: f32, rgba: [u8; 4]) {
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
                    blend_px(dst, x, y, rgba[0], rgba[1], rgba[2], (rgba[3] as f32 * cov) as u8);
                }
            }
        }
    }
}

fn draw_dashed_line_aa(
    dst: &mut [u8],
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    thickness: f32,
    rgba: [u8; 4],
    dash_len: f32,
    phase: f32,
) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 2.0 {
        return;
    }
    let steps = (len / 2.0) as i32;
    for s in 0..=steps {
        let t = s as f32 / steps.max(1) as f32;
        let dist = t * len;
        if ((dist - phase).rem_euclid(dash_len * 2.0)) < dash_len {
            fill_circle_aa(dst, x1 + dx * t, y1 + dy * t, thickness * 0.5, rgba);
        }
    }
}

fn fill_rect_blend(dst: &mut [u8], x0: i32, y0: i32, w: i32, h: i32, rgba: [u8; 4]) {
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

fn stroke_rect_aa(dst: &mut [u8], x0: i32, y0: i32, w: i32, h: i32, rgba: [u8; 4]) {
    fill_rect_blend(dst, x0, y0, w, 2, rgba);
    fill_rect_blend(dst, x0, y0 + h - 2, w, 2, rgba);
    fill_rect_blend(dst, x0, y0, 2, h, rgba);
    fill_rect_blend(dst, x0 + w - 2, y0, 2, h, rgba);
}

fn fill_rounded_rect_aa(dst: &mut [u8], x0: i32, y0: i32, w: i32, h: i32, r: i32, rgba: [u8; 4]) {
    let rf = r as f32;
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
                blend_px(dst, x, y, rgba[0], rgba[1], rgba[2], (rgba[3] as f32 * cov) as u8);
            }
        }
    }
}

fn stroke_rounded_rect_aa(dst: &mut [u8], x0: i32, y0: i32, w: i32, h: i32, r: i32, rgba: [u8; 4]) {
    let rf = r as f32;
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
                blend_px(dst, x, y, rgba[0], rgba[1], rgba[2], (rgba[3] as f32 * cov) as u8);
            }
        }
    }
}
