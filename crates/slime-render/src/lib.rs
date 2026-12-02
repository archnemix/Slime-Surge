use std::collections::HashMap;
use std::f32::consts::TAU;

use fontdue::{Font, FontSettings, Metrics};
use slime_core::levels::CAMPAIGN_LEVELS;
use slime_core::{
    Faction, Generator, GeneratorKind, LabWeapon, RadialAction, SimState, SlimeWall, StageMode,
    VatTheme, CANVAS_H, CANVAS_W, FORT_RANGE,
};
use tiny_skia::Pixmap;

static FONT_TTF: &[u8] = include_bytes!("../../../assets/fonts/DejaVuSans-Bold.ttf");

static SPR_PEDESTAL: &[u8] = include_bytes!("../../../assets/sprites/pedestal.png");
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

struct ChamberMask {
    w: usize,
    h: usize,
    alpha: Vec<u8>,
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

struct UnitSprites {
    shell: SpriteRgba,
    mask: ChamberMask,
    anchor_x: i32,
    anchor_y: i32,
    ped_dy: i32,
    hat_dy: f32,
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
    bg_baked: Vec<u8>,
    bake_key: Option<BakeKey>,

    pedestal: SpriteRgba,
    units: [UnitSprites; 5],

    packet_stamps: [[SpriteRgba; 4]; 6],
    bolt_stamps: [SpriteRgba; 6],
    bubble_stamps: [SpriteRgba; 3],
    ambient_bubble: SpriteRgba,

    font: Font,
    glyphs: HashMap<(char, u16), CachedGlyph>,
    wave_scratch: Vec<f32>,
}

impl Renderer {
    pub fn new() -> Self {
        let pedestal = SpriteRgba::from_png(SPR_PEDESTAL);

        // Exact clean quantized living-creature dimensions:
        // Pod 72x58, Spawner 74x82, Fort 90x85, Lab 61x84, Boss 156x85
        let units = [
            UnitSprites {
                shell: SpriteRgba::from_png(SPR_POD_SHELL),
                mask: ChamberMask::from_png(SPR_POD_MASK),
                anchor_x: 36,
                anchor_y: 34,
                ped_dy: 8,
                hat_dy: -31.0,
            },
            UnitSprites {
                shell: SpriteRgba::from_png(SPR_SPAWNER_SHELL),
                mask: ChamberMask::from_png(SPR_SPAWNER_MASK),
                anchor_x: 37,
                anchor_y: 48,
                ped_dy: 9,
                hat_dy: -46.0,
            },
            UnitSprites {
                shell: SpriteRgba::from_png(SPR_FORT_SHELL),
                mask: ChamberMask::from_png(SPR_FORT_MASK),
                anchor_x: 45,
                anchor_y: 50,
                ped_dy: 9,
                hat_dy: -44.0,
            },
            UnitSprites {
                shell: SpriteRgba::from_png(SPR_LAB_SHELL),
                mask: ChamberMask::from_png(SPR_LAB_MASK),
                anchor_x: 30,
                anchor_y: 49,
                ped_dy: 10,
                hat_dy: -47.0,
            },
            UnitSprites {
                shell: SpriteRgba::from_png(SPR_BOSS_SHELL),
                mask: ChamberMask::from_png(SPR_BOSS_MASK),
                anchor_x: 78,
                anchor_y: 46,
                ped_dy: 12,
                hat_dy: -44.0,
            },
        ];

        let packet_stamps = [0, 1, 2, 3, 4, 5].map(|fi| {
            let fac = Faction::from_u32(fi);
            [
                make_slime_stamp(18, fac),
                make_slime_stamp(24, fac),
                make_slime_stamp(30, fac),
                make_slime_stamp(38, fac),
            ]
        });
        let bolt_stamps = [0, 1, 2, 3, 4, 5].map(|fi| make_bolt_stamp(22, Faction::from_u32(fi)));
        let bubble_stamps = [
            make_bubble_stamp(13, LabWeapon::Freeze.fume_rgb()),
            make_bubble_stamp(13, LabWeapon::Infect.fume_rgb()),
            make_bubble_stamp(13, LabWeapon::Capture.fume_rgb()),
        ];
        let ambient_bubble = make_bubble_stamp(12, [255, 255, 255]);

        let font = Font::from_bytes(FONT_TTF, FontSettings::default())
            .expect("embedded font failed to parse");

        let mut r = Self {
            bg_baked: vec![0u8; W_USIZE * H_USIZE * 4],
            bake_key: None,
            pedestal,
            units,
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
                ^ ((g.kind as u64) << 32)
                ^ (((g.scale * 100.0) as u64) << 40);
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

        generate_calm_backdrop(&mut self.bg_baked, sim.theme, sim.backdrop as u8);

        if matches!(sim.mode, StageMode::MenuPreview | StageMode::VictoryPreview) {
            return;
        }

        // Bake calm solid black/charcoal SlimeWalls (clean, legible, zero corner monsters!)
        for w in &sim.walls {
            bake_slime_barrier(&mut self.bg_baked, w);
        }

        // Bake ultra-calm soft ground puddles beneath creatures so they sit naturally on the stage
        let is_single_zoom =
            sim.mode == StageMode::GeneratorFillLab && sim.unit_focus.is_some();
        let zoom_scale: f32 = if is_single_zoom { 1.85 } else { 1.0 };

        for g in &sim.generators {
            let cx = g.x.round() as i32;
            let cy = g.y.round() as i32;
            let spec = &self.units[g.kind as usize];
            let s = g.scale * zoom_scale;
            let local_tint = sample_calm_puddle_tint(&self.bg_baked, cx, cy);
            let pw = (self.pedestal.w as f32 * s * if g.kind == GeneratorKind::Boss { 1.45 } else { 0.88 }).round() as i32;
            let ph = (self.pedestal.h as f32 * s * 0.72).round() as i32;
            let ped_x = cx - pw / 2;
            let ped_y = cy + ((spec.ped_dy as f32) * s).round() as i32;
            blit_sprite_scaled_tinted_alpha(&mut self.bg_baked, &self.pedestal, ped_x, ped_y, pw, ph, local_tint, 132);
        }
    }

    pub fn render_into(&mut self, sim: &SimState, out_rgba: &mut [u8]) {
        let expected = W_USIZE * H_USIZE * 4;
        assert!(out_rgba.len() >= expected);
        let dst = &mut out_rgba[..expected];

        self.ensure_baked_bg(sim);
        dst.copy_from_slice(&self.bg_baked);

        // Gentle soft mist bubbles drifting slowly
        for idx in 0..6 {
            let (bx, by, _) = sim.ambient_bubble_pos(idx);
            blit_sprite_alpha(dst, &self.ambient_bubble, bx as i32 - 6, by as i32 - 6, 48);
        }

        if sim.mode == StageMode::MenuPreview {
            return;
        }
        if sim.mode == StageMode::VictoryPreview {
            self.draw_victory_overlay(dst, sim);
            return;
        }

        let is_single_zoom =
            sim.mode == StageMode::GeneratorFillLab && sim.unit_focus.is_some();
        let zoom_scale = if is_single_zoom { 1.85 } else { 1.0 };

        // Fort targeting range ring ONLY on hover / selection / tester
        for g in &sim.generators {
            if g.kind == GeneratorKind::Fort
                && (sim.selected_ids.contains(&g.id)
                    || sim.hovered_id == Some(g.id)
                    || (sim.mode == StageMode::GeneratorFillLab && !is_single_zoom))
            {
                let rng = if sim.mode == StageMode::GeneratorFillLab { 54.0 } else { FORT_RANGE };
                let rgb = g.faction.palette().0;
                stroke_circle_dashed_aa(
                    dst,
                    g.x,
                    g.y,
                    rng,
                    1.5,
                    [rgb[0], rgb[1], rgb[2], 125],
                    16,
                    sim.time * 1.2,
                );
            }
        }

        // Selection rings & gentle aiming dash
        for &sel in &sim.selected_ids {
            if let Some(g) = sim.generators.get(sel) {
                let r = (g.hit_radius() + 5.0) + (sim.time * 4.0).sin() * 2.0;
                stroke_circle_aa(dst, g.x, g.y, r, 2.5, [255, 255, 255, 230]);
                stroke_circle_aa(dst, g.x, g.y, r + 2.4, 1.8, [26, 146, 245, 210]);

                if sim.mode == StageMode::InteractiveArena && sim.pending_weapon.is_none() {
                    let (col, lw) = if sim.hovered_id.map_or(false, |hid| hid != sel) {
                        ([20, 138, 242, 195], 2.5)
                    } else {
                        ([28, 138, 232, 110], 1.7)
                    };
                    draw_dashed_line_aa(dst, g.x, g.y, sim.pointer_x, sim.pointer_y, lw, col, 12.0, sim.time * 22.0);
                }
            }
        }
        if let Some((lab_id, weapon)) = sim.pending_weapon {
            if let Some(g) = sim.generators.get(lab_id) {
                let c = weapon.fume_rgb();
                draw_dashed_line_aa(dst, g.x, g.y, sim.pointer_x, sim.pointer_y, 2.5, [c[0], c[1], c[2], 235], 10.0, sim.time * 32.0);
                stroke_circle_aa(dst, sim.pointer_x, sim.pointer_y, 15.0 + (sim.time * 6.0).sin() * 2.5, 2.4, [c[0], c[1], c[2], 240]);
            }
        }

        // Tutorial highlight halo
        if let Some(tut) = &sim.tutorial {
            if tut.level == 1 && tut.step == 0 {
                if let Some(b) = sim.generators.iter().find(|g| g.faction == Faction::Blue) {
                    let pr = b.hit_radius() + 10.0 + (sim.time * 5.0).sin() * 4.0;
                    stroke_circle_aa(dst, b.x, b.y, pr, 2.5, [30, 145, 255, 195]);
                }
            } else if tut.level == 1 && tut.step == 1 {
                if let Some(r) = sim.generators.iter().find(|g| g.faction == Faction::Red) {
                    let pr = r.hit_radius() + 10.0 + (sim.time * 5.0).sin() * 4.0;
                    stroke_circle_aa(dst, r.x, r.y, pr, 2.5, [235, 50, 62, 195]);
                }
            }
        }

        // Draw all living jelly creatures
        for g in &sim.generators {
            self.draw_generator(dst, g, g.scale * zoom_scale, is_single_zoom, sim.hat_id);
        }

        // Descending Bonus Orb
        if let Some(orb) = &sim.bonus_orb {
            let c = orb.kind.rgb();
            fill_circle_aa(dst, orb.x, orb.y, 15.0, [255, 255, 255, 215]);
            fill_circle_aa(dst, orb.x, orb.y, 12.0, [c[0], c[1], c[2], 245]);
            stroke_circle_aa(dst, orb.x, orb.y, 15.0, 2.0, [28, 36, 44, 220]);
            let ch = match orb.kind {
                slime_core::BonusKind::Speed => "S",
                slime_core::BonusKind::Defense => "D",
                slime_core::BonusKind::Production => "P",
            };
            self.draw_text_centered(dst, ch, orb.x, orb.y + 4.5, 13, [255, 255, 255, 255], true);
        }

        // Lab reagent fumes
        for b in &sim.weapon_bubbles {
            let p = (b.t / b.duration).clamp(0.0, 1.0);
            let alpha = ((1.0 - p) * 210.0) as u8;
            let (bx, by) = if is_single_zoom && !sim.generators.is_empty() {
                let g0 = &sim.generators[0];
                (g0.x + (b.x - g0.x) * zoom_scale, g0.y + (b.y - g0.y) * zoom_scale)
            } else {
                (b.x, b.y)
            };
            let stamp = &self.bubble_stamps[b.weapon as usize];
            blit_sprite_alpha(dst, stamp, bx as i32 - 6, by as i32 - 6, alpha);
        }

        // Traveling Slime Packets
        for p in &sim.packets {
            let sq = p.squash_factor();
            let rad = p.radius() * (if is_single_zoom { 1.35 } else { 1.0 });
            let size_idx = if rad < 11.0 { 0 } else if rad < 13.5 { 1 } else if rad < 16.5 { 2 } else { 3 };
            let stamp = &self.packet_stamps[p.faction as usize][size_idx];

            let sw = (stamp.w as f32 * sq).round() as i32;
            let sh = (stamp.h as f32 / sq).round() as i32;
            blit_sprite_scaled_raw(dst, stamp, p.x as i32 - sw / 2, p.y as i32 - sh / 2, sw, sh);

            if p.units >= 4 {
                let txt = p.units.to_string();
                self.draw_text_centered(dst, &txt, p.x, p.y + 4.0, 11, [255, 255, 255, 255], true);
            }
        }

        // Fort Bolts & Capture Splashes
        for bolt in &sim.bolts {
            let stamp = &self.bolt_stamps[bolt.faction as usize];
            blit_sprite_raw(dst, stamp, bolt.x as i32 - (stamp.w as i32) / 2, bolt.y as i32 - (stamp.h as i32) / 2);
        }
        for sp in &sim.splashes {
            let p = (sp.t / sp.duration).clamp(0.0, 1.0);
            let r = 10.0 + sp.max_radius * p;
            let a = ((1.0 - p) * 190.0) as u8;
            let c = sp.faction.palette().0;
            stroke_circle_aa(dst, sp.x, sp.y, r, 2.8 * (1.0 - p * 0.5), [c[0], c[1], c[2], a]);
        }

        // Radial menu on single selected building
        if sim.mode == StageMode::InteractiveArena && sim.selected_ids.len() == 1 {
            if let Some(sel) = sim.selected_id {
                self.draw_radial_menu(dst, sim, sel);
            }
        }

        // Marquee box-select
        if let Some((x0, y0, x1, y1)) = sim.marquee_rect() {
            fill_rect_blend(dst, x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32, [35, 160, 255, 36]);
            stroke_rect_aa(dst, x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32, [28, 138, 240, 210]);
        }

        // Floating tags
        for tg in &sim.tags {
            let p = (tg.t / tg.duration).clamp(0.0, 1.0);
            let a = ((1.0 - p) * 255.0) as u8;
            self.draw_text_centered(dst, &tg.text, tg.x, tg.y, 13, [255, 255, 255, a], true);
        }

        self.draw_hud(dst, sim, is_single_zoom);
    }

    fn draw_generator(
        &mut self,
        dst: &mut [u8],
        g: &Generator,
        scale: f32,
        is_single_zoom: bool,
        hat_id: u8,
    ) {
        let (sq_x, sq_y) = g.squash_xy();
        let swell = g.swell_scale() / g.scale.max(0.01);
        let scale_x = scale * sq_x * ((swell - 1.0) * 0.45 + 1.0);
        let scale_y = scale * sq_y * ((swell - 1.0) * 0.45 + 1.0);

        let spec = &self.units[g.kind as usize];
        let ox = (g.x - (spec.anchor_x as f32) * scale_x).round() as i32;
        let oy = (g.y - (spec.anchor_y as f32) * scale_y).round() as i32;

        // 1. Translucent Jelly Fill + Luminance-Preserving Shell
        let (base_rgb, hi_rgb, shade_rgb) = if g.frozen {
            ([148, 224, 252], [225, 252, 255], [76, 160, 206])
        } else {
            g.faction.palette()
        };
        let fill_pct = g.fill_ratio();

        if (scale_x - 1.0).abs() < 0.015 && (scale_y - 1.0).abs() < 0.015 {
            composite_jelly_creature(
                dst,
                &spec.shell,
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
        } else {
            let sw = (spec.shell.w as f32 * scale_x).round() as i32;
            let sh = (spec.shell.h as f32 * scale_y).round() as i32;
            composite_jelly_creature_scaled(
                dst,
                &spec.shell,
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
        }

        // 2. Cute Cosmetic Hat atop Blue player creatures!
        if hat_id > 0 && g.faction == Faction::Blue && !g.frozen {
            draw_hat(dst, g.x, g.y + spec.hat_dy * scale_y, scale_x, hat_id);
        }

        // 3. Fort glow flare when firing
        if g.kind == GeneratorKind::Fort && g.crystal_glow > 0.01 {
            let cy = g.y - 28.0 * scale_y;
            let a = (g.crystal_glow * 210.0) as u8;
            let c = g.faction.palette().1;
            fill_circle_aa(dst, g.x, cy, 12.0 * g.crystal_glow * scale_x, [c[0], c[1], c[2], a / 2]);
            fill_circle_aa(dst, g.x, cy, 5.5 * g.crystal_glow * scale_x, [255, 255, 255, a]);
        }

        // 4. Upgrade morph ring
        if g.morph_timer > 0.0 && g.morph_total > 0.0 {
            let p = 1.0 - (g.morph_timer / g.morph_total);
            let r = (18.0 + 34.0 * p) * scale_x;
            let a = ((1.0 - p) * 230.0) as u8;
            stroke_circle_aa(dst, g.x, g.y, r, 3.0, [255, 224, 96, a]);
        }

        // 5. Lab reagent dot + circular charge ring
        if let Some(w) = g.active_lab_weapon() {
            let wc = w.fume_rgb();
            let bx = g.x + 22.0 * scale_x;
            let by = g.y - 16.0 * scale_y;
            fill_circle_aa(dst, bx, by, 6.5, [28, 36, 44, 225]);
            fill_circle_aa(dst, bx, by, 4.5, [wc[0], wc[1], wc[2], 250]);
            if let Some((_, el, tot)) = g.lab_charge {
                let frac = (el / tot).clamp(0.0, 1.0);
                stroke_arc_aa(dst, bx, by, 8.8, frac, [wc[0], wc[1], wc[2], 240]);
            }
        }

        // 6. Frozen / Infected gentle ring
        if g.frozen {
            stroke_circle_aa(dst, g.x, g.y, 29.0 * scale_x, 2.2, [160, 240, 255, 215]);
        } else if g.infected {
            stroke_circle_aa(dst, g.x, g.y, 29.0 * scale_x, 2.2, [125, 232, 42, 215]);
        }

        // 7. Clean Jelly Go Pill Counter + Upgrade Level Stars tucked cleanly below pill
        let count_y = if g.kind == GeneratorKind::Boss {
            g.y + 42.0 * scale_y
        } else {
            g.y + 30.0 * scale_y
        };
        let pill_w = if g.units >= 100 { 38 } else { 30 };
        let pill_h = 16;
        let px0 = (g.x as i32) - pill_w / 2;
        let py0 = (count_y as i32) - pill_h / 2;
        fill_rounded_rect_aa(dst, px0, py0, pill_w, pill_h, 6, [24, 34, 44, 215]);
        let fc = g.faction.palette().1;
        stroke_rounded_rect_aa(dst, px0, py0, pill_w, pill_h, 6, [fc[0], fc[1], fc[2], 215]);
        let num_txt = g.units.to_string();
        self.draw_text_centered(dst, &num_txt, g.x, count_y + 4.5, 13, [255, 255, 255, 255], false);

        if g.kind.max_level() > 0 && g.level > 0 {
            let pip_y = count_y + 13.5;
            let n_pips = g.level as usize;
            let spacing = 7.2;
            let start_x = g.x - ((n_pips as f32 - 1.0) * spacing) * 0.5;
            for k in 0..n_pips {
                let px = start_x + (k as f32) * spacing;
                fill_circle_aa(dst, px, pip_y, 2.7, [26, 34, 42, 230]);
                fill_circle_aa(dst, px, pip_y, 1.8, [255, 218, 72, 255]);
            }
        }

        if let Some(lbl) = g.label {
            let lbl_y = if is_single_zoom { g.y + 104.0 } else { count_y + 27.0 };
            self.draw_text_centered(
                dst,
                lbl,
                g.x,
                lbl_y,
                if is_single_zoom { 15 } else { 11 },
                [32, 46, 58, 240],
                false,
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
        stroke_circle_aa(dst, g.x, g.y, 54.0 * scale, 1.4, [255, 255, 255, 135]);

        for btn in btns {
            let bx = g.x + (btn.x - g.x) * scale;
            let by = g.y + (btn.y - g.y) * scale;
            let r = btn.radius * scale;
            let bg = if btn.enabled {
                [26, 48, 66, 232]
            } else {
                [54, 64, 74, 195]
            };
            let rim = match btn.action {
                RadialAction::ChargeWeapon(w) => {
                    let c = w.fume_rgb();
                    [c[0], c[1], c[2], if btn.enabled { 250 } else { 125 }]
                }
                _ => {
                    if btn.enabled {
                        [110, 224, 255, 245]
                    } else {
                        [130, 146, 158, 140]
                    }
                }
            };
            fill_circle_aa(dst, bx, by, r, bg);
            stroke_circle_aa(dst, bx, by, r, 2.0, rim);

            let fg = if btn.enabled {
                [255, 255, 255, 255]
            } else {
                [180, 192, 202, 220]
            };
            self.draw_text_centered(dst, btn.title, bx, by - 1.0, 11, fg, false);
            let cost_s = format!("-{}", btn.cost);
            self.draw_text_centered(dst, &cost_s, bx, by + 11.0, 11, [255, 224, 110, fg[3]], false);
        }
    }

    fn draw_hud(&self, dst: &mut [u8], sim: &SimState, is_single_zoom: bool) {
        // Minimal clean top-left level badge
        let badge = match sim.mode {
            StageMode::InteractiveArena => format!("LEVEL {} · {}", sim.current_level, sim.theme.name()),
            StageMode::GeneratorFillLab if is_single_zoom => format!(
                "UNIT LAB · {} {} L{}",
                sim.tester_faction.name(),
                sim.unit_focus.unwrap().label(),
                sim.tester_level
            ),
            StageMode::GeneratorFillLab => format!("ALL UNITS · {}", sim.theme.name()),
            StageMode::FactionsShowcase => "ALL FACTIONS & BOSS".to_string(),
            _ => "SLIME-SURGE".to_string(),
        };
        fill_rounded_rect_aa(dst, 14, 12, 235, 26, 9, [24, 38, 50, 195]);
        stroke_rounded_rect_aa(dst, 14, 12, 235, 26, 9, [255, 255, 255, 130]);
        self.draw_text_left(dst, &badge, 24.0, 29.0, 11, [245, 252, 255, 250]);

        // Top-center smooth Jelly Go dominance bar
        if matches!(sim.mode, StageMode::InteractiveArena | StageMode::FactionsShowcase) {
            let bx = 362i32;
            let by = 15i32;
            let bw = 300i32;
            let bh = 16i32;
            fill_rounded_rect_aa(dst, bx - 2, by - 2, bw + 4, bh + 4, 8, [22, 32, 42, 210]);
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
                    fill_rect_blend(dst, cur_x, by, seg_w, bh, [c[0], c[1], c[2], 245]);
                    let hi = fac.palette().1;
                    fill_rect_blend(dst, cur_x, by + 1, seg_w, 4, [hi[0], hi[1], hi[2], 140]);
                    cur_x += seg_w;
                }
            }
            stroke_rounded_rect_aa(dst, bx - 2, by - 2, bw + 4, bh + 4, 8, [255, 255, 255, 175]);

            // Compact elapsed timer top-right
            if sim.mode == StageMode::InteractiveArena {
                let secs = sim.time as u32;
                let t_str = format!("{:02}:{:02}", secs / 60, secs % 60);
                fill_rounded_rect_aa(dst, 932, 12, 76, 26, 9, [24, 38, 50, 195]);
                self.draw_text_centered(dst, &t_str, 970.0, 29.0, 13, [255, 255, 255, 250], false);
            }
        }

        // Bottom tutorial banner (when active) or crisp gentle control tip on L1/L2
        if sim.mode == StageMode::InteractiveArena {
            if let Some(tut) = &sim.tutorial {
                if let Some(msg) = tut.message() {
                    fill_rounded_rect_aa(dst, 212, 594, 600, 32, 10, [24, 38, 50, 215]);
                    stroke_rounded_rect_aa(dst, 212, 594, 600, 32, 10, [115, 224, 255, 195]);
                    self.draw_text_centered(dst, msg, 512.0, 615.0, 13, [255, 255, 255, 255], false);
                }
            }
        }
    }

    fn draw_victory_overlay(&self, dst: &mut [u8], _sim: &SimState) {
        fill_rounded_rect_aa(dst, 282, 155, 460, 310, 20, [22, 36, 48, 225]);
        stroke_rounded_rect_aa(dst, 282, 155, 460, 310, 20, [115, 240, 185, 220]);
        self.draw_text_centered(dst, "LEVEL COMPLETE!", 512.0, 236.0, 30, [130, 255, 195, 255], true);
        for star in 0..3 {
            let sx = 442.0 + (star as f32) * 70.0;
            fill_circle_aa(dst, sx, 336.0, 18.0, [255, 218, 66, 248]);
            fill_circle_aa(dst, sx, 336.0, 8.5, [255, 250, 205, 255]);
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
            self.draw_text_left(dst, text, x0 + 1.0, baseline_y + 1.2, size, [16, 24, 32, rgba[3]]);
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

/// Generates a calm, soft pastel matte gradient backdrop per chapter (no glaring hotspots or clutter).
fn generate_calm_backdrop(dst: &mut [u8], theme: VatTheme, variant: u8) {
    let (top, bot, orb_col) = match theme {
        VatTheme::EasyEmerald => ([226.0, 245.0, 230.0], [186.0, 224.0, 195.0], [255.0, 255.0, 255.0]),
        VatTheme::EasyAqua => ([222.0, 241.0, 248.0], [178.0, 216.0, 232.0], [255.0, 255.0, 255.0]),
        VatTheme::MidDeepSea => ([234.0, 228.0, 246.0], [198.0, 189.0, 224.0], [255.0, 255.0, 255.0]),
        VatTheme::HardViolet => ([250.0, 236.0, 220.0], [228.0, 198.0, 168.0], [255.0, 250.0, 240.0]),
        VatTheme::HardCrimson => ([214.0, 224.0, 234.0], [172.0, 188.0, 204.0], [244.0, 248.0, 252.0]),
    };

    let orbs: [(f32, f32, f32, f32); 5] = if variant % 2 == 0 {
        [
            (220.0, 160.0, 190.0, 0.08),
            (790.0, 480.0, 230.0, 0.09),
            (540.0, 240.0, 150.0, 0.06),
            (150.0, 520.0, 140.0, 0.07),
            (860.0, 140.0, 160.0, 0.07),
        ]
    } else {
        [
            (310.0, 420.0, 210.0, 0.09),
            (740.0, 180.0, 185.0, 0.08),
            (512.0, 320.0, 260.0, 0.05),
            (130.0, 160.0, 145.0, 0.07),
            (900.0, 510.0, 155.0, 0.07),
        ]
    };

    for y in 0..H_USIZE {
        let fy = y as f32;
        let ty = fy / (H_USIZE as f32 - 1.0);
        // Subtle gentle vertical + soft corner vignette
        let base_r = top[0] + (bot[0] - top[0]) * ty;
        let base_g = top[1] + (bot[1] - top[1]) * ty;
        let base_b = top[2] + (bot[2] - top[2]) * ty;
        let row_off = y * W_USIZE;
        for x in 0..W_USIZE {
            let fx = x as f32;
            let dx = (fx - 512.0) / 512.0;
            let dy = (fy - 320.0) / 320.0;
            let vig = 1.0 - (dx * dx + dy * dy) * 0.045;
            let mut m = 0.0f32;
            for &(ox, oy, orad, oa) in &orbs {
                let d2 = (fx - ox) * (fx - ox) + (fy - oy) * (fy - oy);
                if d2 < orad * orad {
                    let d = d2.sqrt() / orad;
                    m += (1.0 - d * d) * oa;
                }
            }
            let r = (base_r * vig * (1.0 - m) + orb_col[0] * m).clamp(0.0, 255.0) as u8;
            let g = (base_g * vig * (1.0 - m) + orb_col[1] * m).clamp(0.0, 255.0) as u8;
            let b = (base_b * vig * (1.0 - m) + orb_col[2] * m).clamp(0.0, 255.0) as u8;
            let i = (row_off + x) * 4;
            dst[i] = r;
            dst[i + 1] = g;
            dst[i + 2] = b;
            dst[i + 3] = 255;
        }
    }
}

fn sample_calm_puddle_tint(bg: &[u8], cx: i32, cy: i32) -> [u8; 3] {
    let x = cx.clamp(0, W_USIZE as i32 - 1) as usize;
    let y = cy.clamp(0, H_USIZE as i32 - 1) as usize;
    let i = (y * W_USIZE + x) * 4;
    // Gently darken & cool the local backdrop so puddle grounds the jelly creature cleanly
    [
        (bg[i] as f32 * 0.78).max(40.0) as u8,
        (bg[i + 1] as f32 * 0.80).max(40.0) as u8,
        (bg[i + 2] as f32 * 0.82).max(44.0) as u8,
    ]
}

/// Clean solid dark charcoal/ink slime barriers matching Jelly Go walls (no monster eyes!)
fn bake_slime_barrier(dst: &mut [u8], w: &SlimeWall) {
    let dx = w.x2 - w.x1;
    let dy = w.y2 - w.y1;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let pad = (w.thickness + 8.0) as i32;
    let min_x = (w.x1.min(w.x2) as i32 - pad).max(0);
    let max_x = (w.x1.max(w.x2) as i32 + pad).min(W_USIZE as i32 - 1);
    let min_y = (w.y1.min(w.y2) as i32 - pad).max(0);
    let max_y = (w.y1.max(w.y2) as i32 + pad).min(H_USIZE as i32 - 1);

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let fx = px as f32;
            let fy = py as f32;
            let t = (((fx - w.x1) * dx + (fy - w.y1) * dy) / (len * len)).clamp(0.0, 1.0);
            let cx = w.x1 + dx * t;
            let cy = w.y1 + dy * t;
            let end_bulb = 1.0 + 0.14 * ((1.0 - (t * 2.0 - 1.0).abs()).powf(0.4).min(1.0) * -0.4 + 0.25);
            let rad = w.thickness * end_bulb;
            let dist = ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy)).sqrt();
            if dist > rad + 1.5 {
                continue;
            }
            let edge_a = ((rad + 1.2 - dist) / 1.5).clamp(0.0, 1.0);
            let u = dist / rad.max(1.0);
            let hl = ((fx - cx) * -0.5 + (fy - cy) * -0.7) / rad.max(1.0);
            let (r, g, b) = if u > 0.80 {
                (14.0, 18.0, 22.0)
            } else if hl > 0.38 && u < 0.70 {
                (64.0, 74.0, 84.0)
            } else {
                (28.0 + (1.0 - u) * 14.0, 34.0 + (1.0 - u) * 16.0, 42.0 + (1.0 - u) * 18.0)
            };
            let di = (py as usize * W_USIZE + px as usize) * 4;
            let ia = 1.0 - edge_a;
            dst[di] = (r * edge_a + dst[di] as f32 * ia) as u8;
            dst[di + 1] = (g * edge_a + dst[di + 1] as f32 * ia) as u8;
            dst[di + 2] = (b * edge_a + dst[di + 2] as f32 * ia) as u8;
        }
    }
}

/// Luminance-preserving translucent jelly creature composer (validates 1:1 with verified sheet3.png!).
fn composite_jelly_creature(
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
        wave_buf[x] = y_cut_base + (fx * 0.17 + phase).sin() * 1.6 + (fx * 0.09 - phase * 1.2).cos() * 0.7;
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
                // Outline, eyes, white sclera, specular dots: composite directly!
                let ia = 255 - sa;
                dst[di] = (shell.px[si] as u32 + ((dst[di] as u32 * ia) >> 8)).min(255) as u8;
                dst[di + 1] = (shell.px[si + 1] as u32 + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
                dst[di + 2] = (shell.px[si + 2] as u32 + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
                continue;
            }

            let l = (0.299 * sr + 0.587 * sg + 0.114 * sb).clamp(0.0, 1.0);
            let yc = wave_buf[x];
            let below = ((fy - (yc - 1.5)) / 2.2).clamp(0.0, 1.0);
            let crest = (1.0 - ((fy - yc).abs() / 2.2)).clamp(0.0, 1.0);

            // Empty translucent upper dome softly tinted by owning faction hue for instant low-HP readability!
            let bg_r = dst[di] as f32;
            let bg_g = dst[di + 1] as f32;
            let bg_b = dst[di + 2] as f32;
            let glass_r = base[0] as f32 * 0.40 + 245.0 * 0.60;
            let glass_g = base[1] as f32 * 0.40 + 245.0 * 0.60;
            let glass_b = base[2] as f32 * 0.40 + 245.0 * 0.60;
            let empty_r = (bg_r * 0.34 + glass_r * 0.66) * (0.48 + 0.52 * l);
            let empty_g = (bg_g * 0.34 + glass_g * 0.66) * (0.48 + 0.52 * l);
            let empty_b = (bg_b * 0.34 + glass_b * 0.66) * (0.48 + 0.52 * l);

            // Filled jelly liquid with smooth luminance shading + bright meniscus crest
            let fill_shade = 0.35 + 0.65 * l;
            let mut fr = (base[0] as f32 * fill_shade + shade[0] as f32 * (1.0 - l) * 0.35).min(255.0);
            let mut fg = (base[1] as f32 * fill_shade + shade[1] as f32 * (1.0 - l) * 0.35).min(255.0);
            let mut fb = (base[2] as f32 * fill_shade + shade[2] as f32 * (1.0 - l) * 0.35).min(255.0);
            if l > 0.80 {
                let spec = ((l - 0.80) / 0.20) * 0.60;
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

            let a_f = (sa as f32 / 255.0) * (0.86 + 0.14 * below);
            let ia_f = 1.0 - a_f;
            dst[di] = (fin_r * a_f + bg_r * ia_f).clamp(0.0, 255.0) as u8;
            dst[di + 1] = (fin_g * a_f + bg_g * ia_f).clamp(0.0, 255.0) as u8;
            dst[di + 2] = (fin_b * a_f + bg_b * ia_f).clamp(0.0, 255.0) as u8;
        }
    }
}

fn composite_jelly_creature_scaled(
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
            let mx = (u.clamp(0.0, (mask.w - 1) as f32)).floor() as usize;
            let my = (v.clamp(0.0, (mask.h - 1) as f32)).floor() as usize;
            let mx1 = (mx + 1).min(mask.w - 1);
            let my1 = (my + 1).min(mask.h - 1);
            let fx = u - mx as f32;
            let fy = v - my as f32;
            let m00 = mask.alpha[my * mask.w + mx] as f32;
            let m10 = mask.alpha[my * mask.w + mx1] as f32;
            let m01 = mask.alpha[my1 * mask.w + mx] as f32;
            let m11 = mask.alpha[my1 * mask.w + mx1] as f32;
            let ma_f = (m00 * (1.0 - fx) * (1.0 - fy) + m10 * fx * (1.0 - fy) + m01 * (1.0 - fx) * fy + m11 * fx * fy).round();
            let ma = ma_f as u32;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            if ma <= 2 {
                let ia = 255 - sa;
                dst[di] = (p[0] + ((dst[di] as u32 * ia) >> 8)).min(255) as u8;
                dst[di + 1] = (p[1] + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
                dst[di + 2] = (p[2] + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
                continue;
            }

            let sr = p[0] as f32 / sa.max(1) as f32;
            let sg = p[1] as f32 / sa.max(1) as f32;
            let sb = p[2] as f32 / sa.max(1) as f32;
            let l = (0.299 * sr + 0.587 * sg + 0.114 * sb).clamp(0.0, 1.0);
            let yc = y_cut_base + (u * 0.17 + phase).sin() * 1.6 + (u * 0.09 - phase * 1.2).cos() * 0.7;
            let below = ((v - (yc - 1.5)) / 2.2).clamp(0.0, 1.0);
            let crest = (1.0 - ((v - yc).abs() / 2.2)).clamp(0.0, 1.0);

            let bg_r = dst[di] as f32;
            let bg_g = dst[di + 1] as f32;
            let bg_b = dst[di + 2] as f32;
            let glass_r = base[0] as f32 * 0.40 + 245.0 * 0.60;
            let glass_g = base[1] as f32 * 0.40 + 245.0 * 0.60;
            let glass_b = base[2] as f32 * 0.40 + 245.0 * 0.60;
            let empty_r = (bg_r * 0.34 + glass_r * 0.66) * (0.48 + 0.52 * l);
            let empty_g = (bg_g * 0.34 + glass_g * 0.66) * (0.48 + 0.52 * l);
            let empty_b = (bg_b * 0.34 + glass_b * 0.66) * (0.48 + 0.52 * l);

            let fill_shade = 0.35 + 0.65 * l;
            let mut fr = (base[0] as f32 * fill_shade + shade[0] as f32 * (1.0 - l) * 0.35).min(255.0);
            let mut fg = (base[1] as f32 * fill_shade + shade[1] as f32 * (1.0 - l) * 0.35).min(255.0);
            let mut fb = (base[2] as f32 * fill_shade + shade[2] as f32 * (1.0 - l) * 0.35).min(255.0);
            if l > 0.80 {
                let spec = ((l - 0.80) / 0.20) * 0.60;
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

            let a_f = (sa as f32 / 255.0) * (0.86 + 0.14 * below);
            let ia_f = 1.0 - a_f;
            dst[di] = (fin_r * a_f + bg_r * ia_f).clamp(0.0, 255.0) as u8;
            dst[di + 1] = (fin_g * a_f + bg_g * ia_f).clamp(0.0, 255.0) as u8;
            dst[di + 2] = (fin_b * a_f + bg_b * ia_f).clamp(0.0, 255.0) as u8;
        }
    }
}

/// Renders cute cosmetic hats unlocked by achievements (1..=16) right onto Blue player jellies.
fn draw_hat(dst: &mut [u8], cx: f32, top_y: f32, s: f32, hat_id: u8) {
    match hat_id {
        1 => {
            // Crisp Royal 3-Point Gold Crown with dark outline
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
                        let col = if rim { [28, 34, 42, 245] } else { [255, 212, 54, 255] };
                        blend_px(dst, cx as i32 + px, y as i32, col[0], col[1], col[2], col[3]);
                    }
                }
            }
            for &jx in &[-8.5, 0.0, 8.5] {
                fill_circle_aa(dst, cx + jx * s, top_y - 12.0 * s, 2.2 * s, [255, 232, 92, 255]);
            }
        }
        2 => {
            // Wizard Cone
            for row in 0..16 {
                let p = row as f32 / 15.0;
                let y = top_y - (row as f32) * s;
                let hw = (14.0 * (1.0 - p)).max(1.5) * s;
                fill_rect_blend(dst, (cx - hw) as i32, y as i32, (hw * 2.0) as i32, 2, [64, 72, 185, 250]);
            }
            fill_rect_blend(dst, (cx - 17.0 * s) as i32, (top_y - 2.0 * s) as i32, (34.0 * s) as i32, (4.0 * s) as i32, [48, 54, 150, 255]);
        }
        3 => {
            // Golden Halo
            stroke_circle_aa(dst, cx, top_y - 7.0 * s, 12.0 * s, 2.5, [255, 232, 102, 240]);
        }
        4 => {
            // Top Hat
            fill_rect_blend(dst, (cx - 15.0 * s) as i32, (top_y - 2.0 * s) as i32, (30.0 * s) as i32, (3.0 * s) as i32, [30, 34, 42, 255]);
            fill_rect_blend(dst, (cx - 10.0 * s) as i32, (top_y - 14.0 * s) as i32, (20.0 * s) as i32, (12.0 * s) as i32, [34, 38, 48, 255]);
            fill_rect_blend(dst, (cx - 10.0 * s) as i32, (top_y - 4.0 * s) as i32, (20.0 * s) as i32, (2.0 * s) as i32, [215, 52, 62, 255]);
        }
        5 => {
            // Cozy Red Beanie
            fill_circle_aa(dst, cx, top_y - 1.0 * s, 12.0 * s, [224, 58, 68, 250]);
            fill_circle_aa(dst, cx, top_y - 13.0 * s, 4.0 * s, [255, 255, 255, 255]);
        }
        6..=10 => {
            // Viking / Leaf / Bow / Party / Headphones variants
            let cols = [
                [245, 190, 50],
                [88, 215, 110],
                [245, 96, 168],
                [76, 198, 255],
                [175, 110, 245],
            ];
            let c = cols[((hat_id - 6) as usize) % 5];
            fill_circle_aa(dst, cx - 8.0 * s, top_y - 4.0 * s, 5.0 * s, [c[0], c[1], c[2], 250]);
            fill_circle_aa(dst, cx + 8.0 * s, top_y - 4.0 * s, 5.0 * s, [c[0], c[1], c[2], 250]);
            fill_circle_aa(dst, cx, top_y - 7.0 * s, 4.0 * s, [255, 255, 255, 245]);
        }
        _ => {
            // High-tier Champion Star Crest
            fill_circle_aa(dst, cx, top_y - 6.0 * s, 7.5 * s, [255, 216, 62, 255]);
            stroke_circle_aa(dst, cx, top_y - 6.0 * s, 7.5 * s, 1.5, [28, 36, 44, 225]);
        }
    }
}

/// Renders a miniature calm thumbnail of any level (1..=75) for Level Select cards!
pub fn render_level_thumb(level_num: u8, out_rgba: &mut [u8], w: u32, h: u32) {
    let idx = ((level_num.clamp(1, 75)) - 1) as usize;
    let lvl = &CAMPAIGN_LEVELS[idx];
    let theme = VatTheme::from_u32(lvl.chapter as u32);
    let (top, bot) = match theme {
        VatTheme::EasyEmerald => ([226.0, 245.0, 230.0], [186.0, 224.0, 195.0]),
        VatTheme::EasyAqua => ([222.0, 241.0, 248.0], [178.0, 216.0, 232.0]),
        VatTheme::MidDeepSea => ([234.0, 228.0, 246.0], [198.0, 189.0, 224.0]),
        VatTheme::HardViolet => ([250.0, 236.0, 220.0], [228.0, 198.0, 168.0]),
        VatTheme::HardCrimson => ([214.0, 224.0, 234.0], [172.0, 188.0, 204.0]),
    };

    let wu = w as usize;
    let hu = h as usize;
    for y in 0..hu {
        let ty = y as f32 / (hu.max(1) as f32 - 1.0);
        let r = (top[0] + (bot[0] - top[0]) * ty) as u8;
        let g = (top[1] + (bot[1] - top[1]) * ty) as u8;
        let b = (top[2] + (bot[2] - top[2]) * ty) as u8;
        for x in 0..wu {
            let i = (y * wu + x) * 4;
            out_rgba[i] = r;
            out_rgba[i + 1] = g;
            out_rgba[i + 2] = b;
            out_rgba[i + 3] = 255;
        }
    }

    let sx = w as f32 / CANVAS_W as f32;
    let sy = h as f32 / CANVAS_H as f32;

    // Tiny walls
    for wl in lvl.walls {
        let x1 = wl.x1 * sx;
        let y1 = wl.y1 * sy;
        let x2 = wl.x2 * sx;
        let y2 = wl.y2 * sy;
        let steps = ((x2 - x1).hypot(y2 - y1) * 1.5).max(4.0) as i32;
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let px = (x1 + (x2 - x1) * t) as i32;
            let py = (y1 + (y2 - y1) * t) as i32;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let xx = px + dx;
                    let yy = py + dy;
                    if xx >= 0 && yy >= 0 && xx < w as i32 && yy < h as i32 {
                        let i = (yy as usize * wu + xx as usize) * 4;
                        out_rgba[i] = 28;
                        out_rgba[i + 1] = 34;
                        out_rgba[i + 2] = 42;
                    }
                }
            }
        }
    }

    // Tiny building jelly dots
    for b in lvl.buildings {
        let cx = b.x * sx;
        let cy = b.y * sy;
        let fac = Faction::from_level(b.faction);
        let col = fac.palette().0;
        let r = if b.kind == slime_core::levels::LevelKind::Boss { 6.2 } else { 4.0 };
        for py in ((cy - r - 1.0) as i32).max(0)..=((cy + r + 1.0) as i32).min(h as i32 - 1) {
            for px in ((cx - r - 1.0) as i32).max(0)..=((cx + r + 1.0) as i32).min(w as i32 - 1) {
                let d = ((px as f32 - cx).powi(2) + (py as f32 - cy).powi(2)).sqrt();
                if d <= r + 1.0 {
                    let i = (py as usize * wu + px as usize) * 4;
                    if d > r - 0.8 {
                        out_rgba[i] = 24;
                        out_rgba[i + 1] = 32;
                        out_rgba[i + 2] = 40;
                    } else {
                        out_rgba[i] = col[0];
                        out_rgba[i + 1] = col[1];
                        out_rgba[i + 2] = col[2];
                    }
                }
            }
        }
    }
}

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

fn blit_sprite_scaled_tinted_alpha(
    dst: &mut [u8],
    spr: &SpriteRgba,
    ox: i32,
    oy: i32,
    sw: i32,
    sh: i32,
    tint: [u8; 3],
    opacity: u8,
) {
    if sw <= 0 || sh <= 0 {
        return;
    }
    let om = opacity as u32;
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
            let a = (p[3] * om) >> 8;
            if a == 0 {
                continue;
            }
            let lum = (77 * p[0] + 150 * p[1] + 29 * p[2]) >> 8;
            let sr = ((lum * tint[0] as u32) >> 8).min(a);
            let sg = ((lum * tint[1] as u32) >> 8).min(a);
            let sb = ((lum * tint[2] as u32) >> 8).min(a);
            let ia = 255 - a;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] = (((sr * om) >> 8) + ((dst[di] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 1] = (((sg * om) >> 8) + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 2] = (((sb * om) >> 8) + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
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
                (shade[0] as f32 * 0.45, shade[1] as f32 * 0.45, shade[2] as f32 * 0.45)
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
                        base[0] as f32 * (1.0 - u * 0.25) + hi[0] as f32 * (1.0 - u) * 0.35,
                        base[1] as f32 * (1.0 - u * 0.25) + hi[1] as f32 * (1.0 - u) * 0.35,
                        base[2] as f32 * (1.0 - u * 0.25) + hi[2] as f32 * (1.0 - u) * 0.35,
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
            let rim = (u * u) * 0.65 + 0.25;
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
                blend_px(dst, x, y, rgba[0], rgba[1], rgba[2], (rgba[3] as f32 * cov) as u8);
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
