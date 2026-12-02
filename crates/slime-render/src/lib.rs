use std::collections::HashMap;
use std::f32::consts::TAU;

use fontdue::{Font, FontSettings, Metrics};
use slime_core::levels::CAMPAIGN_LEVELS;
use slime_core::{
    Faction, Generator, GeneratorKind, LabWeapon, RadialAction, SimState, SlimeWall, StageMode,
    VatTheme, CANVAS_H, CANVAS_W, FORT_RANGE,
};
use tiny_skia::Pixmap;
use zune_jpeg::JpegDecoder;

static FONT_TTF: &[u8] = include_bytes!("../../../assets/fonts/DejaVuSans-Bold.ttf");

static BG_CH1_EMERALD: &[u8] = include_bytes!("../../../assets/backgrounds/bg_ch3_sanctum.jpg");
static BG_CH2_LAGOON: &[u8] = include_bytes!("../../../assets/backgrounds/bg_ch2_lagoon.jpg");
static BG_CH3_PLUM: &[u8] = include_bytes!("../../../assets/backgrounds/bg_ch1_reef.jpg");
static BG_CH4_AMBER: &[u8] = include_bytes!("../../../assets/backgrounds/bg_ch4_cavern.jpg");
static BG_CH5_FORTRESS: &[u8] = include_bytes!("../../../assets/backgrounds/bg_ch5_fortress.jpg");

static SPR_PEDESTAL: &[u8] = include_bytes!("../../../assets/sprites/pedestal.png");
static SPR_POD_SHELL: &[u8] = include_bytes!("../../../assets/sprites/pod_shell.png");
static SPR_POD_MASK: &[u8] = include_bytes!("../../../assets/sprites/pod_mask.png");

static SPR_SPAWNER_SHELLS: [&[u8]; 5] = [
    include_bytes!("../../../assets/sprites/spawner_0_shell.png"),
    include_bytes!("../../../assets/sprites/spawner_1_shell.png"),
    include_bytes!("../../../assets/sprites/spawner_2_shell.png"),
    include_bytes!("../../../assets/sprites/spawner_3_shell.png"),
    include_bytes!("../../../assets/sprites/spawner_4_shell.png"),
];
static SPR_SPAWNER_MASKS: [&[u8]; 5] = [
    include_bytes!("../../../assets/sprites/spawner_0_mask.png"),
    include_bytes!("../../../assets/sprites/spawner_1_mask.png"),
    include_bytes!("../../../assets/sprites/spawner_2_mask.png"),
    include_bytes!("../../../assets/sprites/spawner_3_mask.png"),
    include_bytes!("../../../assets/sprites/spawner_4_mask.png"),
];

static SPR_FORT_SHELLS: [&[u8]; 5] = [
    include_bytes!("../../../assets/sprites/fort_0_shell.png"),
    include_bytes!("../../../assets/sprites/fort_1_shell.png"),
    include_bytes!("../../../assets/sprites/fort_2_shell.png"),
    include_bytes!("../../../assets/sprites/fort_3_shell.png"),
    include_bytes!("../../../assets/sprites/fort_4_shell.png"),
];
static SPR_FORT_MASKS: [&[u8]; 5] = [
    include_bytes!("../../../assets/sprites/fort_0_mask.png"),
    include_bytes!("../../../assets/sprites/fort_1_mask.png"),
    include_bytes!("../../../assets/sprites/fort_2_mask.png"),
    include_bytes!("../../../assets/sprites/fort_3_mask.png"),
    include_bytes!("../../../assets/sprites/fort_4_mask.png"),
];

static SPR_LAB_SHELLS: [&[u8]; 3] = [
    include_bytes!("../../../assets/sprites/lab_0_shell.png"),
    include_bytes!("../../../assets/sprites/lab_1_shell.png"),
    include_bytes!("../../../assets/sprites/lab_2_shell.png"),
];
static SPR_LAB_MASKS: [&[u8]; 3] = [
    include_bytes!("../../../assets/sprites/lab_0_mask.png"),
    include_bytes!("../../../assets/sprites/lab_1_mask.png"),
    include_bytes!("../../../assets/sprites/lab_2_mask.png"),
];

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
    belly_dy: f32,
    ped_scale: f32,
}

impl UnitSprites {
    fn from_pair(shell_bytes: &[u8], mask_bytes: &[u8], anchor_frac_y: f32, ped_dy: i32, hat_dy_frac: f32, belly_dy: f32, ped_scale: f32) -> Self {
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
    pod: UnitSprites,
    spawners: [UnitSprites; 5],
    forts: [UnitSprites; 5],
    labs: [UnitSprites; 3],
    boss: UnitSprites,

    packet_stamps: [[SpriteRgba; 4]; 6],
    bolt_stamps: [SpriteRgba; 6],
    bubble_stamps: [SpriteRgba; 3],
    ambient_bubble: SpriteRgba,

    font: Font,
    glyphs: HashMap<(char, u16), CachedGlyph>,
    wave_scratch: Vec<f32>,
}

fn pick_unit_spec<'a>(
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

impl Renderer {
    pub fn new() -> Self {
        let pedestal = SpriteRgba::from_png(SPR_PEDESTAL);

        let pod = UnitSprites::from_pair(SPR_POD_SHELL, SPR_POD_MASK, 0.64, 6, 0.56, 3.0, 0.84);
        let spawners = [0, 1, 2, 3, 4].map(|i| {
            let p_scale = 0.84 + (i as f32) * 0.08;
            UnitSprites::from_pair(
                SPR_SPAWNER_SHELLS[i],
                SPR_SPAWNER_MASKS[i],
                0.66,
                7,
                0.56,
                2.0,
                p_scale,
            )
        });
        let forts = [0, 1, 2, 3, 4].map(|i| {
            let p_scale = 0.88 + (i as f32) * 0.06;
            UnitSprites::from_pair(
                SPR_FORT_SHELLS[i],
                SPR_FORT_MASKS[i],
                0.68,
                8,
                0.60,
                5.0,
                p_scale,
            )
        });
        let labs = [0, 1, 2].map(|i| {
            let p_scale = 0.86 + (i as f32) * 0.10;
            UnitSprites::from_pair(
                SPR_LAB_SHELLS[i],
                SPR_LAB_MASKS[i],
                0.72,
                7,
                0.64,
                5.0,
                p_scale,
            )
        });
        let boss = UnitSprites::from_pair(SPR_BOSS_SHELL, SPR_BOSS_MASK, 0.72, 10, 0.64, 2.0, 1.56);

        // Big, juicy Jelly Go packet orbs (38..64 px)
        let packet_stamps = [0, 1, 2, 3, 4, 5].map(|fi| {
            let fac = Faction::from_u32(fi);
            [
                make_slime_stamp(38, fac),
                make_slime_stamp(46, fac),
                make_slime_stamp(54, fac),
                make_slime_stamp(64, fac),
            ]
        });
        let bolt_stamps = [0, 1, 2, 3, 4, 5].map(|fi| make_bolt_stamp(24, Faction::from_u32(fi)));
        let bubble_stamps = [
            make_bubble_stamp(14, LabWeapon::Freeze.fume_rgb()),
            make_bubble_stamp(14, LabWeapon::Infect.fume_rgb()),
            make_bubble_stamp(14, LabWeapon::Capture.fume_rgb()),
        ];
        let ambient_bubble = make_bubble_stamp(16, [255, 255, 255]);

        let font = Font::from_bytes(FONT_TTF, FontSettings::default())
            .expect("embedded font failed to parse");

        let mut r = Self {
            bg_baked: vec![0u8; W_USIZE * H_USIZE * 4],
            bake_key: None,
            pedestal,
            pod,
            spawners,
            forts,
            labs,
            boss,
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

    fn unit_spec(&self, g: &Generator) -> &UnitSprites {
        match g.kind {
            GeneratorKind::House => &self.pod,
            GeneratorKind::Barracks => &self.spawners[(g.level as usize).min(4)],
            GeneratorKind::Fort => &self.forts[(g.level as usize).min(4)],
            GeneratorKind::Lab => &self.labs[(g.level as usize).min(2)],
            GeneratorKind::Boss => &self.boss,
        }
    }

    fn prewarm_glyphs(&mut self) {
        let sizes = [10u16, 11, 12, 13, 15, 17, 19, 22, 30];
        for sz in sizes {
            for b in 32u8..=126 {
                let ch = b as char;
                let (metrics, bitmap) = self.font.rasterize(ch, sz as f32);
                self.glyphs.insert((ch, sz), CachedGlyph { metrics, bitmap });
            }
            for ch in ['\u{00B7}', '\u{2605}', '\u{2191}'] {
                let (metrics, bitmap) = self.font.rasterize(ch, sz as f32);
                self.glyphs.insert((ch, sz), CachedGlyph { metrics, bitmap });
            }
        }
    }

    fn current_bake_key(&self, sim: &SimState) -> BakeKey {
        let mut gen_hash = 0xcbf29ce484222325u64;
        for g in &sim.generators {
            let v = ((g.x as i32) as u64)
                ^ (((g.y as i32) as u64) << 16)
                ^ ((g.kind as u64) << 32)
                ^ ((g.level as u64) << 36)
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

        generate_jelly_backdrop(&mut self.bg_baked, sim.theme, sim.backdrop as u8);

        if matches!(sim.mode, StageMode::MenuPreview | StageMode::VictoryPreview) {
            return;
        }

        // Subtle Jelly Go geometric dotted energy rings etched softly into the arena backdrop
        if sim.mode == StageMode::InteractiveArena {
            stroke_circle_dashed_aa(&mut self.bg_baked, 512.0, 320.0, 210.0, 1.4, [255, 255, 255, 20], 42, 0.0);
            stroke_circle_dashed_aa(&mut self.bg_baked, 512.0, 320.0, 330.0, 1.2, [255, 255, 255, 16], 56, 0.3);
        }

        // Tactile sculpted dark charcoal SlimeWalls
        for w in &sim.walls {
            bake_slime_barrier(&mut self.bg_baked, w);
        }

        // Bake grounded soft ambient shadow + crisp floating stone pedestal platform under every building
        let is_single_zoom =
            sim.mode == StageMode::GeneratorFillLab && sim.unit_focus.is_some();
        let zoom_scale: f32 = if is_single_zoom { 1.75 } else { 1.0 };

        for g in &sim.generators {
            let cx = g.x.round() as i32;
            let cy = g.y.round() as i32;
            let spec = self.unit_spec(g);
            let s = g.scale * zoom_scale;
            let pw = (self.pedestal.w as f32 * s * spec.ped_scale).round() as i32;
            let ph = (self.pedestal.h as f32 * s * spec.ped_scale * 0.78).round() as i32;
            let ped_x = cx - pw / 2;
            let ped_y = cy + ((spec.ped_dy as f32) * s).round() as i32;
            // Soft ambient drop ellipse under pedestal
            fill_ellipse_shadow(
                &mut self.bg_baked,
                g.x,
                (ped_y as f32) + (ph as f32) * 0.72,
                (pw as f32) * 0.56,
                (ph as f32) * 0.34,
                72,
            );
            if g.kind == GeneratorKind::Boss {
                fill_ellipse_glow(
                    &mut self.bg_baked,
                    g.x,
                    (ped_y as f32) + (ph as f32) * 0.45,
                    (pw as f32) * 0.58,
                    (ph as f32) * 0.38,
                    [235, 72, 118, 48],
                );
            }
            blit_pedestal_tinted(&mut self.bg_baked, &self.pedestal, ped_x, ped_y, pw, ph, sim.theme);
        }
    }

    pub fn render_into(&mut self, sim: &SimState, out_rgba: &mut [u8]) {
        let expected = W_USIZE * H_USIZE * 4;
        assert!(out_rgba.len() >= expected);
        let dst = &mut out_rgba[..expected];

        self.ensure_baked_bg(sim);
        dst.copy_from_slice(&self.bg_baked);

        // Soft luminous ambient floating bubbles (16 gentle multi-scale orbs)
        for idx in 0..16 {
            let (bx, by, br) = sim.ambient_bubble_pos(idx);
            let sw = ((br * 2.4).round() as i32).clamp(8, 22);
            let a = (28 + (idx % 4) * 14) as u8;
            blit_sprite_scaled_alpha(dst, &self.ambient_bubble, bx as i32 - sw / 2, by as i32 - sw / 2, sw, sw, a);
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
        let zoom_scale = if is_single_zoom { 1.75 } else { 1.0 };

        // Fort targeting range ring on hover / selection / tester
        for g in &sim.generators {
            if g.kind == GeneratorKind::Fort
                && (sim.selected_ids.contains(&g.id)
                    || sim.hovered_id == Some(g.id)
                    || (sim.mode == StageMode::GeneratorFillLab && !is_single_zoom))
            {
                let rng = if sim.mode == StageMode::GeneratorFillLab { 54.0 } else { FORT_RANGE };
                let rgb = g.faction.palette().1;
                stroke_circle_dashed_aa(
                    dst,
                    g.x,
                    g.y,
                    rng,
                    1.8,
                    [rgb[0], rgb[1], rgb[2], 150],
                    18,
                    sim.time * 1.2,
                );
            }
        }

        // Selection rings & glowing waypoint-aware aiming path
        for &sel in &sim.selected_ids {
            if let Some(g) = sim.generators.get(sel) {
                let r = (g.hit_radius() + 6.0) + (sim.time * 4.2).sin() * 2.2;
                stroke_circle_aa(dst, g.x, g.y, r, 3.0, [255, 255, 255, 240]);
                stroke_circle_aa(dst, g.x, g.y, r + 2.5, 2.0, [52, 178, 255, 230]);

                if sim.mode == StageMode::InteractiveArena && sim.pending_weapon.is_none() {
                    if let Some(hid) = sim.hovered_id.filter(|&hid| hid != sel) {
                        let pts = sim.compute_packet_path(sel, hid);
                        let mut prev = (g.x, g.y);
                        for pt in pts {
                            draw_jelly_dot_line_aa(dst, prev.0, prev.1, pt.0, pt.1, [255, 255, 255, 235], 14.0, sim.time * 32.0);
                            prev = pt;
                        }
                        let last = prev;
                        stroke_circle_aa(dst, last.0, last.1, 24.0 + (sim.time * 5.0).sin() * 2.0, 2.2, [255, 255, 255, 210]);
                    } else {
                        draw_jelly_dot_line_aa(dst, g.x, g.y, sim.pointer_x, sim.pointer_y, [255, 255, 255, 165], 14.0, sim.time * 24.0);
                    }
                }
            }
        }
        if let Some((lab_id, weapon)) = sim.pending_weapon {
            if let Some(g) = sim.generators.get(lab_id) {
                let c = weapon.fume_rgb();
                draw_jelly_dot_line_aa(dst, g.x, g.y, sim.pointer_x, sim.pointer_y, [c[0], c[1], c[2], 245], 12.0, sim.time * 36.0);
                stroke_circle_aa(dst, sim.pointer_x, sim.pointer_y, 17.0 + (sim.time * 6.0).sin() * 2.5, 2.8, [c[0], c[1], c[2], 250]);
            }
        }

        // Tutorial highlight halo & floating comic callout
        if let Some(tut) = &sim.tutorial {
            if tut.level == 1 && tut.step == 0 {
                if let Some(b) = sim.generators.iter().find(|g| g.faction == Faction::Blue) {
                    let pr = b.hit_radius() + 12.0 + (sim.time * 5.0).sin() * 4.5;
                    stroke_circle_aa(dst, b.x, b.y, pr, 3.0, [255, 255, 255, 235]);
                }
            } else if tut.level == 1 && tut.step == 1 {
                if let Some(r) = sim.generators.iter().find(|g| g.faction == Faction::Red) {
                    let pr = r.hit_radius() + 12.0 + (sim.time * 5.0).sin() * 4.5;
                    stroke_circle_aa(dst, r.x, r.y, pr, 3.0, [255, 118, 128, 240]);
                    self.draw_comic_cloud_tag(dst, r.x, r.y - 60.0, "Click to attack!");
                }
            }
        }

        // Draw all living Jelly Go creatures
        let show_all_stat_pills = sim.mode == StageMode::GeneratorFillLab;
        for g in &sim.generators {
            let eff_prod = if g.faction != Faction::Neutral
                && sim.boosts[g.faction as usize].prod_rem > 0.0
                && g.stats().prod > 0.0
            {
                g.stats().prod + 1.0
            } else {
                g.stats().prod
            };
            let boosts = if g.faction == Faction::Neutral {
                (false, false, false)
            } else {
                let fb = sim.boosts[g.faction as usize];
                (fb.prod_rem > 0.0, fb.defense_rem > 0.0, fb.speed_rem > 0.0)
            };
            self.draw_generator(
                dst,
                g,
                g.scale * zoom_scale,
                is_single_zoom,
                show_all_stat_pills,
                sim.hat_id,
                eff_prod,
                sim.time,
                sim.hovered_id == Some(g.id) || sim.selected_ids.contains(&g.id),
                boosts,
            );
        }

        // Exact Jelly Go Power-Up ("bonuslight" spotlight shaft + contested Neutral Power Orb)
        if let Some(orb) = &sim.bonus_orb {
            let c = orb.kind.rgb();
            // Vertical sunlit bonuslight spotlight beam beaming straight down onto target node
            let beam_y_bot = (orb.target_y + 42.0).min(H_USIZE as f32 - 1.0) as i32;
            for py in 0..=beam_y_bot {
                let ty = (py as f32 / beam_y_bot.max(1) as f32).clamp(0.0, 1.0);
                let half_w = 18.0 + ty * 20.0;
                let x0 = ((orb.x - half_w) as i32).max(0);
                let x1 = ((orb.x + half_w) as i32).min(W_USIZE as i32 - 1);
                let v_fade = (0.35 + ty * 0.65) * (0.85 + 0.15 * orb.pulse.sin());
                for px in x0..=x1 {
                    let u = ((px as f32 - orb.x).abs() / half_w).clamp(0.0, 1.0);
                    let a = ((1.0 - u * u) * 34.0 * v_fade) as u8;
                    blend_px(dst, px, py, c[0] / 2 + 127, c[1] / 2 + 127, c[2] / 2 + 127, a);
                }
            }
            if let Some(tg) = sim.generators.get(orb.target_id) {
                let pulse_r = tg.hit_radius() + 10.0 + orb.pulse.sin() * 3.5;
                stroke_circle_dashed_aa(dst, tg.x, tg.y, pulse_r, 2.5, [c[0], c[1], c[2], 215], 16, sim.time * 1.8);
            }
            let glow_r = 25.0 + orb.pulse.sin() * 3.0;
            fill_circle_aa(dst, orb.x, orb.y, glow_r, [c[0], c[1], c[2], 70]);
            fill_circle_aa(dst, orb.x, orb.y, 17.0, [255, 255, 255, 238]);
            fill_circle_aa(dst, orb.x, orb.y, 14.0, [c[0], c[1], c[2], 255]);
            stroke_circle_aa(dst, orb.x, orb.y, 17.0, 2.4, [20, 28, 38, 240]);
            let ch = match orb.kind {
                slime_core::BonusKind::Speed => "S",
                slime_core::BonusKind::Defense => "D",
                slime_core::BonusKind::Production => "P",
            };
            self.draw_text_outlined(dst, ch, orb.x, orb.y + 5.0, 15, [255, 255, 255, 255]);
            // Clear micro-pill above the orb explaining capture reward
            let cap_lbl = match orb.kind {
                slime_core::BonusKind::Speed => "CAPTURE: +50 SPD",
                slime_core::BonusKind::Defense => "CAPTURE: +1.5 DEF",
                slime_core::BonusKind::Production => "CAPTURE: +1/s PROD",
            };
            let cw = (self.measure_text(cap_lbl, 10) + 12.0).round() as i32;
            let cx0 = (orb.x as i32 - cw / 2).clamp(6, W_USIZE as i32 - cw - 6);
            let cy0 = (orb.y as i32 - 34).max(42);
            fill_rounded_rect_aa(dst, cx0, cy0, cw, 16, 6, [14, 22, 32, 215]);
            stroke_rounded_rect_aa(dst, cx0, cy0, cw, 16, 6, [c[0], c[1], c[2], 220]);
            self.draw_text_centered(dst, cap_lbl, cx0 as f32 + cw as f32 * 0.5, cy0 as f32 + 11.5, 10, [255, 255, 255, 255], false);
        }

        // Lab reagent fumes
        for b in &sim.weapon_bubbles {
            let p = (b.t / b.duration).clamp(0.0, 1.0);
            let alpha = ((1.0 - p) * 220.0) as u8;
            let (bx, by) = if is_single_zoom && !sim.generators.is_empty() {
                let g0 = &sim.generators[0];
                (g0.x + (b.x - g0.x) * zoom_scale, g0.y + (b.y - g0.y) * zoom_scale)
            } else {
                (b.x, b.y)
            };
            let stamp = &self.bubble_stamps[b.weapon as usize];
            blit_sprite_alpha(dst, stamp, bx as i32 - 7, by as i32 - 7, alpha);
        }

        // Big, juicy Jelly Go Slime Packets with soft wake & bold centered white unit numbers
        for p in &sim.packets {
            let sq = p.squash_factor();
            let rad = p.radius() * (if is_single_zoom { 1.35 } else { 1.0 });
            let stamp_idx = if rad < 20.0 {
                0
            } else if rad < 23.0 {
                1
            } else if rad < 26.0 {
                2
            } else {
                3
            };
            let stamp = &self.packet_stamps[p.faction as usize][stamp_idx];

            // Soft motion wake droplet trailing slightly behind packet
            let vlen = (p.vx * p.vx + p.vy * p.vy).sqrt();
            if vlen > 2.0 {
                let tx = -(p.vx / vlen);
                let ty = -(p.vy / vlen);
                let fc = p.faction.palette().1;
                fill_circle_aa(dst, p.x + tx * (rad * 0.58), p.y + ty * (rad * 0.58), rad * 0.52, [fc[0], fc[1], fc[2], 75]);
                fill_circle_aa(dst, p.x + tx * (rad * 0.95), p.y + ty * (rad * 0.95), rad * 0.30, [fc[0], fc[1], fc[2], 45]);
            }

            let target_d = rad * 2.0;
            let sw = (target_d * sq).round() as i32;
            let sh = (target_d / sq).round() as i32;
            blit_sprite_scaled_raw(dst, stamp, p.x as i32 - sw / 2, p.y as i32 - sh / 2, sw, sh);

            let txt = p.units.to_string();
            let fsz = if p.units >= 100 {
                13
            } else if rad >= 24.0 {
                17
            } else {
                15
            };
            self.draw_text_outlined(dst, &txt, p.x, p.y + (fsz as f32) * 0.35, fsz, [255, 255, 255, 255]);
        }

        // Fort Bolts, Electric Lab Laser Beams, & Capture Splashes
        for bolt in &sim.bolts {
            let stamp = &self.bolt_stamps[bolt.faction as usize];
            blit_sprite_raw(dst, stamp, bolt.x as i32 - (stamp.w as i32) / 2, bolt.y as i32 - (stamp.h as i32) / 2);
        }
        for beam in &sim.lab_beams {
            let p = (beam.t / beam.duration).clamp(0.0, 1.0);
            let fade = 1.0 - p * p;
            let c = beam.weapon.fume_rgb();
            draw_lab_laser_beam(dst, beam.x1, beam.y1, beam.x2, beam.y2, c, fade);
        }
        for sp in &sim.splashes {
            let p = (sp.t / sp.duration).clamp(0.0, 1.0);
            let r = 12.0 + sp.max_radius * p;
            let a = ((1.0 - p) * 205.0) as u8;
            let c = sp.faction.palette().1;
            stroke_circle_aa(dst, sp.x, sp.y, r, 3.2 * (1.0 - p * 0.5), [c[0], c[1], c[2], a]);
        }

        // Radial menu on single selected building
        if sim.mode == StageMode::InteractiveArena && sim.selected_ids.len() == 1 {
            if let Some(sel) = sim.selected_id {
                self.draw_radial_menu(dst, sim, sel);
            }
        }

        // Marquee box-select
        if let Some((x0, y0, x1, y1)) = sim.marquee_rect() {
            fill_rect_blend(dst, x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32, [60, 185, 255, 42]);
            stroke_rect_aa(dst, x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32, [120, 224, 255, 230]);
        }

        // Floating tags
        for tg in &sim.tags {
            let p = (tg.t / tg.duration).clamp(0.0, 1.0);
            let a = ((1.0 - p) * 255.0) as u8;
            self.draw_text_outlined(dst, &tg.text, tg.x, tg.y, 15, [tg.color[0], tg.color[1], tg.color[2], a]);
        }

        self.draw_hud(dst, sim, is_single_zoom);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_generator(
        &mut self,
        dst: &mut [u8],
        g: &Generator,
        scale: f32,
        is_single_zoom: bool,
        show_stat_pill: bool,
        hat_id: u8,
        eff_prod: f32,
        time: f32,
        is_focused: bool,
        boosts: (bool, bool, bool),
    ) {
        let boosted_glow = boosts.0 || boosts.1 || boosts.2;
        let (sq_x, sq_y) = g.squash_xy();
        let swell = g.swell_scale() / g.scale.max(0.01);
        let scale_x = scale * sq_x * ((swell - 1.0) * 0.45 + 1.0);
        let scale_y = scale * sq_y * ((swell - 1.0) * 0.45 + 1.0);

        let spec = pick_unit_spec(
            &self.pod,
            &self.spawners,
            &self.forts,
            &self.labs,
            &self.boss,
            g,
        );
        let ox = (g.x - (spec.anchor_x as f32) * scale_x).round() as i32;
        let oy = (g.y - (spec.anchor_y as f32) * scale_y).round() as i32;

        // 1. Translucent Jelly Fill + Luminance-Preserving Faceless Tier Shell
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

        // 2. Subtle animated rising effervescent bubbles scaled by generation speed
        if eff_prod > 0.0 && g.faction != Faction::Neutral && !g.frozen {
            let count = if eff_prod >= 5.0 {
                5
            } else if eff_prod >= 1.5 {
                4
            } else if eff_prod >= 0.8 {
                3
            } else {
                2
            };
            let rise_speed = 0.7 + eff_prod * 0.45;
            for k in 0..count {
                let t = ((time * rise_speed) + g.phase * 0.7 + (k as f32) * 0.37).fract();
                let bx = g.x + (((k as f32) * 2.1 + g.phase).sin()) * 13.0 * scale_x;
                let by = g.y + 10.0 * scale_y - t * 28.0 * scale_y;
                let alpha = ((1.0 - t) * 155.0) as u8;
                fill_circle_aa(dst, bx, by, (1.8 + (k % 2) as f32 * 0.8) * scale_x, [255, 255, 255, alpha]);
            }
        }

        // 2b. Expressive living Jelly Go eyes + pirate Boss character crest!
        draw_creature_eyes(dst, g, scale_x, scale_y, time, is_focused);
        if g.kind == GeneratorKind::Boss && matches!(g.faction, Faction::Red | Faction::Black) && !g.frozen {
            draw_boss_pirate_crest(dst, g.x, g.y + spec.hat_dy * scale_y, scale_x, g.faction);
        }

        // 3. Cosmetic Hat atop Blue player creatures (cleanly positioned on crown)
        if hat_id > 0 && g.faction == Faction::Blue && !g.frozen {
            draw_hat(dst, g.x, g.y + spec.hat_dy * scale_y, scale_x, hat_id);
        }

        // 4. Fort crystal flare when firing
        if g.kind == GeneratorKind::Fort && g.crystal_glow > 0.01 {
            let cy = g.y - 26.0 * scale_y;
            let a = (g.crystal_glow * 220.0) as u8;
            let c = g.faction.palette().1;
            fill_circle_aa(dst, g.x, cy, 14.0 * g.crystal_glow * scale_x, [c[0], c[1], c[2], a / 2]);
            fill_circle_aa(dst, g.x, cy, 6.0 * g.crystal_glow * scale_x, [255, 255, 255, a]);
        }

        // 5. Upgrade morph burst ring
        if g.morph_timer > 0.0 && g.morph_total > 0.0 {
            let p = 1.0 - (g.morph_timer / g.morph_total);
            let r = (20.0 + 38.0 * p) * scale_x;
            let a = ((1.0 - p) * 240.0) as u8;
            stroke_circle_aa(dst, g.x, g.y, r, 3.2, [255, 224, 96, a]);
        }

        // 6. Lab reagent badge + circular charge arc
        if let Some(w) = g.active_lab_weapon() {
            let wc = w.fume_rgb();
            let bx = g.x + 22.0 * scale_x;
            let by = g.y - 16.0 * scale_y;
            fill_circle_aa(dst, bx, by, 7.0, [20, 28, 36, 235]);
            fill_circle_aa(dst, bx, by, 4.8, [wc[0], wc[1], wc[2], 250]);
            if let Some((_, el, tot)) = g.lab_charge {
                let frac = (el / tot).clamp(0.0, 1.0);
                stroke_arc_aa(dst, bx, by, 9.2, frac, [wc[0], wc[1], wc[2], 245]);
            }
        }

        // 7. Frozen / Infected / Power-Up Buff aura ring
        if g.frozen {
            stroke_circle_aa(dst, g.x, g.y, 31.0 * scale_x, 2.4, [160, 240, 255, 225]);
        } else if g.infected {
            stroke_circle_aa(dst, g.x, g.y, 31.0 * scale_x, 2.4, [130, 242, 46, 225]);
        } else if boosted_glow {
            let buff_col = if boosts.0 {
                [88, 235, 122, 195]
            } else if boosts.1 {
                [255, 204, 66, 195]
            } else {
                [60, 212, 255, 195]
            };
            let br = (g.hit_radius() - 3.0) * scale_x + (time * 5.0).sin() * 1.5;
            stroke_circle_dashed_aa(dst, g.x, g.y, br, 2.0, buff_col, 14, -time * 1.5);
        }

        // 8. Crisp Jelly Go Centered White Unit Numeral right in the jelly belly!
        let belly_y = g.y + spec.belly_dy * scale_y;
        let num_txt = g.units.to_string();
        let num_sz = if g.kind == GeneratorKind::Boss {
            22
        } else if g.units >= 100 {
            15
        } else {
            17
        };
        self.draw_text_outlined(dst, &num_txt, g.x, belly_y + (num_sz as f32) * 0.36, num_sz, [255, 255, 255, 255]);

        // 9. Clean Tier Pips + Contextual Pedestal Pill (full chart in Unit Lab; focused-only in Arena!)
        let ped_lip_y = g.y + (spec.ped_dy as f32 + 23.0) * scale_y;
        if g.kind.max_level() > 0 && g.level > 0 {
            let pip_y = if show_stat_pill || is_focused {
                ped_lip_y + 11.0
            } else {
                g.y + (spec.ped_dy as f32 + 19.0) * scale_y
            };
            let n_pips = g.level as usize;
            let spacing = 8.0 * scale_x.min(1.2);
            let start_x = g.x - ((n_pips as f32 - 1.0) * spacing) * 0.5;
            for k in 0..n_pips {
                let px = start_x + (k as f32) * spacing;
                fill_circle_aa(dst, px, pip_y, 3.0, [16, 24, 34, 235]);
                fill_circle_aa(dst, px, pip_y, 2.0, [255, 218, 66, 255]);
            }
        }

        if show_stat_pill || is_focused {
            let st = g.stats();
            let info_str = match g.kind {
                GeneratorKind::House | GeneratorKind::Barracks | GeneratorKind::Boss => {
                    if g.faction == Faction::Neutral {
                        format!("+{}s", fmt_rate(st.prod))
                    } else if g.frozen {
                        "FROZEN".to_string()
                    } else {
                        format!("+{}/s", fmt_rate(eff_prod))
                    }
                }
                GeneratorKind::Fort => format!("x{:.1} DEF", st.def),
                GeneratorKind::Lab => {
                    if let Some(w) = g.lab_ready {
                        format!("{}!", w.label())
                    } else {
                        format!("SPD {}", st.speed as i32)
                    }
                }
            };
            let pill_w = (self.measure_text(&info_str, 10) + 12.0).round().max(40.0) as i32;
            let pill_h = 14;
            let px0 = (g.x as i32) - pill_w / 2;
            let py0 = (ped_lip_y as i32) - pill_h / 2;
            let bg_a = if is_focused { 225 } else { 188 };
            fill_rounded_rect_aa(dst, px0, py0, pill_w, pill_h, 5, [18, 26, 36, bg_a]);
            let badge_col = if boosted_glow {
                [118, 255, 160, 255]
            } else if g.kind == GeneratorKind::Barracks || g.kind == GeneratorKind::Boss || g.kind == GeneratorKind::House {
                if eff_prod >= 1.6 {
                    [130, 245, 165, 255]
                } else {
                    [215, 240, 255, 245]
                }
            } else {
                [255, 224, 130, 245]
            };
            stroke_rounded_rect_aa(dst, px0, py0, pill_w, pill_h, 5, [badge_col[0], badge_col[1], badge_col[2], 130]);
            self.draw_text_centered(dst, &info_str, g.x, ped_lip_y + 3.5, 10, badge_col, false);
        }

        if let Some(lbl) = g.label {
            let lbl_y = if is_single_zoom { g.y + 108.0 } else { ped_lip_y + 29.0 };
            self.draw_text_outlined(
                dst,
                lbl,
                g.x,
                lbl_y,
                if is_single_zoom { 15 } else { 11 },
                [245, 252, 255, 245],
            );
        }
    }

    fn draw_comic_cloud_tag(&self, dst: &mut [u8], cx: f32, cy: f32, msg: &str) {
        let tw = (self.measure_text(msg, 11) + 22.0).round() as i32;
        let x0 = (cx as i32 - tw / 2).clamp(8, W_USIZE as i32 - tw - 8);
        let y0 = (cy as i32 - 12).max(42);
        fill_rounded_rect_aa(dst, x0 - 1, y0 + 2, tw + 2, 24, 12, [12, 24, 38, 90]);
        fill_rounded_rect_aa(dst, x0, y0, tw, 24, 12, [252, 254, 255, 246]);
        stroke_rounded_rect_aa(dst, x0, y0, tw, 24, 12, [20, 42, 64, 235]);
        self.draw_text_centered(dst, msg, x0 as f32 + tw as f32 * 0.5, y0 as f32 + 16.0, 11, [16, 48, 86, 255], false);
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
        stroke_circle_aa(dst, g.x, g.y, 56.0 * scale, 1.8, [255, 255, 255, 175]);

        for btn in btns {
            let bx = g.x + (btn.x - g.x) * scale;
            let by = g.y + (btn.y - g.y) * scale;
            let r = (btn.radius + 3.5) * scale;
            let (bg, rim) = match btn.action {
                RadialAction::Upgrade => {
                    if btn.enabled {
                        ([248, 184, 34, 248], [255, 244, 175, 255])
                    } else {
                        ([76, 68, 48, 210], [160, 145, 108, 165])
                    }
                }
                RadialAction::ChargeWeapon(w) => {
                    let c = w.fume_rgb();
                    let bg = if btn.enabled { [18, 40, 62, 242] } else { [42, 50, 60, 200] };
                    (bg, [c[0], c[1], c[2], if btn.enabled { 255 } else { 125 }])
                }
                RadialAction::BuildBarracks => {
                    let bg = if btn.enabled { [24, 86, 162, 242] } else { [44, 52, 62, 200] };
                    (bg, if btn.enabled { [135, 224, 255, 255] } else { [130, 146, 158, 140] })
                }
                RadialAction::BuildFort => {
                    let bg = if btn.enabled { [176, 102, 24, 242] } else { [44, 52, 62, 200] };
                    (bg, if btn.enabled { [255, 216, 118, 255] } else { [130, 146, 158, 140] })
                }
                RadialAction::BuildLab => {
                    let bg = if btn.enabled { [26, 134, 88, 242] } else { [44, 52, 62, 200] };
                    (bg, if btn.enabled { [132, 252, 185, 255] } else { [130, 146, 158, 140] })
                }
            };
            fill_circle_aa(dst, bx, by + 1.5, r + 1.5, [12, 20, 30, 140]);
            fill_circle_aa(dst, bx, by, r, bg);
            // Glossy top crescent sheen like Jelly Go buttons
            fill_circle_aa(dst, bx, by - r * 0.34, r * 0.56, [255, 255, 255, if btn.enabled { 56 } else { 20 }]);
            stroke_circle_aa(dst, bx, by, r, 2.5, rim);

            let fg = if btn.enabled {
                [255, 255, 255, 255]
            } else {
                [175, 188, 198, 220]
            };
            let cost_s = format!("-{}", btn.cost);
            if btn.action == RadialAction::Upgrade {
                // Iconic glossy golden UP-ARROW upgrade disk!
                self.draw_text_outlined(dst, "\u{2191}", bx, by - 1.0, 17, [255, 255, 255, fg[3]]);
                self.draw_text_outlined(dst, &cost_s, bx, by + 14.0, 12, [255, 248, 185, fg[3]]);
            } else {
                let sub = match btn.action {
                    RadialAction::BuildBarracks => "+0.4/s",
                    RadialAction::BuildFort => "x2 DEF",
                    RadialAction::BuildLab => "Labs",
                    _ => "",
                };
                if sub.is_empty() {
                    self.draw_text_centered(dst, btn.title, bx, by - 1.0, 11, fg, false);
                    self.draw_text_centered(dst, &cost_s, bx, by + 11.0, 11, [255, 224, 110, fg[3]], false);
                } else {
                    self.draw_text_centered(dst, btn.title, bx, by - 5.5, 10, fg, false);
                    self.draw_text_centered(dst, &cost_s, bx, by + 5.5, 11, [255, 224, 110, fg[3]], false);
                    self.draw_text_centered(dst, sub, bx, by + 15.0, 10, [160, 252, 198, fg[3]], false);
                }
            }
        }
    }

    fn draw_hud(&self, dst: &mut [u8], sim: &SimState, is_single_zoom: bool) {
        // Lightweight translucent stage pill top-left
        let badge = match sim.mode {
            StageMode::InteractiveArena => format!("STAGE {}/75 · {}", sim.current_level, sim.theme.name()),
            StageMode::GeneratorFillLab if is_single_zoom => format!(
                "UNIT LAB · {} {} L{}",
                sim.tester_faction.name(),
                sim.unit_focus.unwrap().label(),
                sim.tester_level
            ),
            StageMode::GeneratorFillLab => format!("ALL TIER EVOLUTIONS · {}", sim.theme.name()),
            StageMode::FactionsShowcase => "ALL FACTIONS & BOSS".to_string(),
            _ => "SLIME SURGE".to_string(),
        };
        let bw = (self.measure_text(&badge, 11) + 20.0).round().max(154.0) as i32;
        fill_rounded_rect_aa(dst, 14, 11, bw, 24, 11, [14, 26, 40, 168]);
        stroke_rounded_rect_aa(dst, 14, 11, bw, 24, 11, [255, 255, 255, 125]);
        self.draw_text_left(dst, &badge, 24.0, 27.0, 11, [245, 252, 255, 255]);

        // Compact Top-Center Inspector Pill placed cleanly inside the open gap between Stage Badge & Timer!
        let inspect_id = sim.hovered_id.or_else(|| {
            if sim.selected_ids.len() == 1 { sim.selected_id } else { None }
        });
        if sim.mode == StageMode::InteractiveArena {
            if let Some(gid) = inspect_id {
                if let Some(g) = sim.generators.get(gid) {
                    let st = sim.effective_stats(g);
                    let extra = if g.faction != Faction::Blue && g.faction != Faction::Neutral {
                        if let Some(ai_desc) = sim.describe_faction_ai(g.faction) {
                            format!("  ·  AI: {}", ai_desc)
                        } else {
                            String::new()
                        }
                    } else {
                        match g.kind.next_upgrade_cost(g.level) {
                            Some(c) => format!("  ·  Upgrade -{}", c),
                            None if g.kind == GeneratorKind::House => "  ·  Click to Morph".to_string(),
                            None => "  ·  MAX TIER".to_string(),
                        }
                    };
                    let txt = format!(
                        "{} {} L{}  ·  +{}/s  ·  {}/{}  ·  x{:.1}{}",
                        g.faction.name(),
                        g.kind.label(),
                        g.level,
                        fmt_rate(st.prod),
                        g.units,
                        st.cap,
                        st.def,
                        extra
                    );
                    let left_lim = 14 + bw + 10;
                    let right_lim = 924;
                    let avail = (right_lim - left_lim).max(240);
                    let iw = (self.measure_text(&txt, 11) + 28.0).round().clamp(250.0, avail as f32) as i32;
                    let ix = left_lim + (avail - iw) / 2;
                    fill_rounded_rect_aa(dst, ix, 11, iw, 24, 11, [14, 26, 40, 196]);
                    let fc = g.faction.palette().1;
                    stroke_rounded_rect_aa(dst, ix, 11, iw, 24, 11, [fc[0], fc[1], fc[2], 195]);
                    fill_circle_aa(dst, ix as f32 + 12.0, 23.0, 4.5, [fc[0], fc[1], fc[2], 255]);
                    self.draw_text_centered(dst, &txt, ix as f32 + iw as f32 * 0.5 + 5.0, 27.0, 11, [245, 252, 255, 255], false);
                }
            }

            // Compact Par timer badge top-right
            let secs = sim.time as u32;
            let t_str = format!("{:02}:{:02}", secs / 60, secs % 60);
            fill_rounded_rect_aa(dst, 936, 11, 74, 24, 11, [14, 26, 40, 168]);
            stroke_rounded_rect_aa(dst, 936, 11, 74, 24, 11, [255, 255, 255, 125]);
            self.draw_text_centered(dst, &t_str, 973.0, 27.0, 12, [255, 255, 255, 255], false);

            // Jelly Go Power Countdown Clock(s) tucked cleanly in the open bottom-left slot beside Dominance Bar!
            let active_boosts = sim.active_bonus_badges();
            for (bi, (fac, bkind, rem, dur)) in active_boosts.iter().take(2).enumerate() {
                let py = 602;
                let px = 14 + (bi as i32) * 112;
                let pw = 108;
                let ph = 23;
                let fcol = fac.palette().1;
                let bcol = bkind.rgb();
                fill_rounded_rect_aa(dst, px, py, pw, ph, 10, [14, 26, 40, 212]);
                stroke_rounded_rect_aa(dst, px, py, pw, ph, 10, [fcol[0], fcol[1], fcol[2], 205]);
                // Radial countdown clock icon on left
                let cx = px as f32 + 13.0;
                let cy = py as f32 + 11.5;
                fill_circle_aa(dst, cx, cy, 7.2, [24, 38, 54, 255]);
                stroke_arc_aa(dst, cx, cy, 7.0, (*rem / dur.max(1.0)).clamp(0.0, 1.0), [bcol[0], bcol[1], bcol[2], 255]);
                fill_circle_aa(dst, cx, cy, 3.0, [fcol[0], fcol[1], fcol[2], 255]);
                let btxt = format!("{} {}s", bkind.label(), rem.ceil() as i32);
                self.draw_text_left(dst, &btxt, cx + 11.0, py as f32 + 15.5, 10, [245, 252, 255, 255]);
            }
        }

        // Authentic Jelly Go Bottom Numeric Dominance Power Bar!
        if matches!(sim.mode, StageMode::InteractiveArena | StageMode::FactionsShowcase) {
            let bx = 242i32;
            let by = 604i32;
            let bw = 540i32;
            let bh = 20i32;
            fill_rounded_rect_aa(dst, bx - 3, by - 3, bw + 6, bh + 6, 11, [14, 22, 34, 220]);
            let order = [
                Faction::Blue,
                Faction::Green,
                Faction::Orange,
                Faction::Red,
                Faction::Black,
            ];
            let totals = sim.faction_power_totals();
            let mut cur_x = bx;
            let total_sum: f32 = order
                .iter()
                .map(|&f| sim.hud_shares[f as usize])
                .sum::<f32>()
                .max(0.001);
            let active_factions: Vec<Faction> = order
                .into_iter()
                .filter(|&f| sim.hud_shares[f as usize] > 0.002)
                .collect();
            for (idx, &fac) in active_factions.iter().enumerate() {
                let frac = sim.hud_shares[fac as usize] / total_sum;
                let seg_w = if idx + 1 == active_factions.len() {
                    (bx + bw) - cur_x
                } else {
                    (bw as f32 * frac).round() as i32
                };
                if seg_w > 0 {
                    let c = fac.palette().0;
                    let hi = fac.palette().1;
                    fill_rect_blend(dst, cur_x, by, seg_w, bh, [c[0], c[1], c[2], 250]);
                    fill_rect_blend(dst, cur_x, by + 1, seg_w, 6, [hi[0], hi[1], hi[2], 155]);
                    if seg_w >= 28 {
                        let cnt = totals
                            .iter()
                            .find(|&&(f, _)| f == fac)
                            .map(|&(_, v)| v)
                            .unwrap_or(0);
                        let lbl = cnt.to_string();
                        self.draw_text_outlined(dst, &lbl, cur_x as f32 + seg_w as f32 * 0.5, by as f32 + 14.5, 12, [255, 255, 255, 255]);
                    }
                    cur_x += seg_w;
                }
            }
            stroke_rounded_rect_aa(dst, bx - 3, by - 3, bw + 6, bh + 6, 11, [255, 255, 255, 210]);
        }

        // Friendly Jelly Go ocean-blue Tutorial card cleanly positioned above dominance bar
        if sim.mode == StageMode::InteractiveArena {
            if let Some(tut) = &sim.tutorial {
                if let Some(msg) = tut.message() {
                    fill_rounded_rect_aa(dst, 192, 554, 640, 36, 14, [16, 102, 192, 232]);
                    fill_rounded_rect_aa(dst, 196, 556, 632, 12, 6, [92, 178, 255, 70]);
                    stroke_rounded_rect_aa(dst, 192, 554, 640, 36, 14, [242, 250, 255, 235]);
                    self.draw_text_outlined(dst, msg, 512.0, 577.0, 13, [255, 255, 255, 255]);
                }
            }
        }
    }

    fn draw_victory_overlay(&self, dst: &mut [u8], _sim: &SimState) {
        fill_rounded_rect_aa(dst, 282, 155, 460, 310, 20, [18, 30, 44, 235]);
        stroke_rounded_rect_aa(dst, 282, 155, 460, 310, 20, [115, 240, 185, 230]);
        self.draw_text_centered(dst, "STAGE COMPLETE!", 512.0, 236.0, 30, [130, 255, 195, 255], true);
        for star in 0..3 {
            let sx = 442.0 + (star as f32) * 70.0;
            fill_circle_aa(dst, sx, 336.0, 18.0, [255, 218, 66, 250]);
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

    fn draw_text_outlined(
        &self,
        dst: &mut [u8],
        text: &str,
        cx: f32,
        baseline_y: f32,
        size: u16,
        rgba: [u8; 4],
    ) {
        let w = self.measure_text(text, size);
        let x0 = cx - w * 0.5;
        let dark = [14, 20, 28, rgba[3]];
        for &(ox, oy) in &[
            (-1.2, 0.0),
            (1.2, 0.0),
            (0.0, -1.2),
            (0.0, 1.2),
            (-0.9, -0.9),
            (0.9, 0.9),
            (0.9, -0.9),
            (-0.9, 0.9),
        ] {
            self.draw_text_left(dst, text, x0 + ox, baseline_y + oy, size, dark);
        }
        self.draw_text_left(dst, text, x0, baseline_y, size, rgba);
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
            self.draw_text_left(dst, text, x0 + 1.0, baseline_y + 1.2, size, [14, 20, 28, rgba[3]]);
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

fn fmt_rate(v: f32) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{}", v.round() as i32)
    } else {
        format!("{:.1}", v)
    }
}

/// Decodes the bespoke 1024x640 Jelly Go chapter backdrop JPEG cleanly into RGBA,
/// softly balancing exposure & subtle horizontal flip on secondary stage variants.
fn generate_jelly_backdrop(dst: &mut [u8], theme: VatTheme, variant: u8) {
    let bytes = match theme {
        VatTheme::EasyEmerald => BG_CH1_EMERALD,
        VatTheme::EasyAqua => BG_CH2_LAGOON,
        VatTheme::MidDeepSea => BG_CH3_PLUM,
        VatTheme::HardViolet => BG_CH4_AMBER,
        VatTheme::HardCrimson => BG_CH5_FORTRESS,
    };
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

fn fill_ellipse_shadow(dst: &mut [u8], cx: f32, cy: f32, rx: f32, ry: f32, max_alpha: u8) {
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

fn fill_ellipse_glow(dst: &mut [u8], cx: f32, cy: f32, rx: f32, ry: f32, rgba: [u8; 4]) {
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
                blend_px(dst, x, y, rgba[0], rgba[1], rgba[2], ((rgba[3] as f32) * falloff) as u8);
            }
        }
    }
}

/// Color-grades the olive floating pedestal stone smoothly per biome chapter while retaining full rim/bevel lighting.
fn blit_pedestal_tinted(dst: &mut [u8], spr: &SpriteRgba, ox: i32, oy: i32, sw: i32, sh: i32, theme: VatTheme) {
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
            let lum = (p[0] as f32 * 0.30 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11) / 255.0;
            let tr = (p[0] as f32 * 0.34 + lum * 255.0 * tint[0] * 0.72).min(a as f32) as u32;
            let tg = (p[1] as f32 * 0.34 + lum * 255.0 * tint[1] * 0.72).min(a as f32) as u32;
            let tb = (p[2] as f32 * 0.34 + lum * 255.0 * tint[2] * 0.72).min(a as f32) as u32;
            let ia = 255 - a;
            let di = (dy_u * W_USIZE + dx as usize) * 4;
            dst[di] = (tr + ((dst[di] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 1] = (tg + ((dst[di + 1] as u32 * ia) >> 8)).min(255) as u8;
            dst[di + 2] = (tb + ((dst[di + 2] as u32 * ia) >> 8)).min(255) as u8;
        }
    }
}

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
        let lid_col = if frozen { [180, 245, 255, 240] } else { [18, 28, 38, 235] };
        draw_line_aa(dst, ex - r * 0.85, ey, ex + r * 0.85, ey, 2.0, lid_col);
        return;
    }
    // Crisp dark rim + glossy white sclera
    fill_circle_aa(dst, ex, ey, r + 1.25, [16, 26, 36, 235]);
    fill_circle_aa(dst, ex, ey, r, [250, 253, 255, 255]);
    let iris_col = if infected { [112, 224, 38, 255] } else { [14, 22, 32, 255] };
    let px = ex + gx * (r * 0.32);
    let py = ey + gy * (r * 0.28);
    fill_circle_aa(dst, px, py, r * 0.48, iris_col);
    // Tiny specular catchlight
    fill_circle_aa(dst, px - r * 0.16, py - r * 0.18, (r * 0.18).max(1.0), [255, 255, 255, 245]);

    if hostile_brow != 0 {
        let dir = hostile_brow as f32; // -1 left eye, +1 right eye angled fiercely on brow ridge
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

fn draw_creature_eyes(dst: &mut [u8], g: &Generator, sx: f32, sy: f32, time: f32, is_focused: bool) {
    let blink = !g.frozen && !is_focused && ((time + (g.id as f32) * 1.73).rem_euclid(4.5) < 0.13);
    let (gx, gy) = if g.kind == GeneratorKind::Fort {
        (g.aim_angle.cos(), g.aim_angle.sin() * 0.7)
    } else if g.faction == Faction::Blue {
        ((time * 0.9 + g.phase).sin() * 0.35, -0.15)
    } else if g.faction == Faction::Neutral {
        (0.0, 0.0)
    } else {
        (-(time * 0.8 + g.phase).cos() * 0.35, 0.1)
    };
    let fierce = matches!(g.faction, Faction::Red | Faction::Black) && !g.frozen;

    match g.kind {
        GeneratorKind::House => {
            let ey = g.y - 11.5 * sy;
            let sep = 5.4 * sx;
            let r = 3.9 * sx;
            draw_single_eye(dst, g.x - sep, ey, r, gx, gy, blink, g.frozen, g.infected, if fierce { -1 } else { 0 });
            draw_single_eye(dst, g.x + sep, ey, r, gx, gy, blink, g.frozen, g.infected, if fierce { 1 } else { 0 });
        }
        GeneratorKind::Barracks => {
            let ey = g.y - (10.5 + g.level as f32 * 0.8) * sy;
            let sep = (5.6 + g.level as f32 * 0.45) * sx;
            let r = (3.9 + g.level as f32 * 0.22) * sx;
            draw_single_eye(dst, g.x - sep, ey, r, gx, gy, blink, g.frozen, g.infected, if fierce { -1 } else { 0 });
            draw_single_eye(dst, g.x + sep, ey, r, gx, gy, blink, g.frozen, g.infected, if fierce { 1 } else { 0 });
        }
        GeneratorKind::Fort => {
            let ey = g.y - (12.5 + g.level as f32 * 1.2) * sy;
            let r = (5.4 + g.level as f32 * 0.32) * sx;
            draw_single_eye(dst, g.x, ey, r, gx, gy, blink, g.frozen, g.infected, 0);
        }
        GeneratorKind::Lab => {
            // Mad-scientist goggle strap + bright circular monocular lens around flask neck
            let ey = g.y - (16.5 + g.level as f32 * 2.0) * sy;
            let hw = (11.2 + g.level as f32 * 1.1) * sx;
            draw_line_aa(dst, g.x - hw, ey, g.x + hw, ey, 3.6 * sy, [24, 30, 38, 240]);
            let r = (5.4 + g.level as f32 * 0.35) * sx;
            fill_circle_aa(dst, g.x, ey, r + 2.0, [74, 86, 98, 250]);
            draw_single_eye(dst, g.x, ey, r, gx, gy, blink, g.frozen, g.infected, 0);
        }
        GeneratorKind::Boss => {
            let ey = g.y - 19.5 * sy;
            let sep = 10.5 * sx;
            let r = 6.1 * sx;
            draw_single_eye(dst, g.x - sep, ey, r, gx, gy, blink, g.frozen, g.infected, -1);
            draw_single_eye(dst, g.x + sep, ey, r, gx, gy, blink, g.frozen, g.infected, 1);
        }
    }
}

fn draw_boss_pirate_crest(dst: &mut [u8], cx: f32, top_y: f32, s: f32, fac: Faction) {
    let base_col = if fac == Faction::Black { [32, 34, 42, 255] } else { [46, 26, 32, 255] };
    let trim_col = if fac == Faction::Black { [245, 200, 72, 255] } else { [255, 86, 86, 255] };
    // Iconic tricorn pirate crest resting snugly on the Boss crown
    let anchor_y = top_y + 11.5 * s;
    for row in 0..17 {
        let p = row as f32 / 16.0;
        let y = anchor_y - (row as f32) * s;
        let hw = (22.0 * (1.0 - p * 0.68)).max(4.5) * s;
        fill_rounded_rect_aa(dst, (cx - hw) as i32, y as i32, (hw * 2.0) as i32, (2.2 * s).max(1.5) as i32, 2, base_col);
    }
    fill_rounded_rect_aa(dst, (cx - 25.0 * s) as i32, (anchor_y - 1.5 * s) as i32, (50.0 * s) as i32, (4.0 * s) as i32, 2, trim_col);
    fill_circle_aa(dst, cx, anchor_y - 8.5 * s, 4.0 * s, [248, 250, 252, 255]);
    fill_circle_aa(dst, cx - 1.4 * s, anchor_y - 8.8 * s, 1.0 * s, [20, 24, 30, 255]);
    fill_circle_aa(dst, cx + 1.4 * s, anchor_y - 8.8 * s, 1.0 * s, [20, 24, 30, 255]);
}

fn draw_lab_laser_beam(dst: &mut [u8], x1: f32, y1: f32, x2: f32, y2: f32, col: [u8; 3], fade: f32) {
    let a_outer = (fade * 125.0) as u8;
    let a_mid = (fade * 230.0) as u8;
    let a_core = (fade * 255.0) as u8;
    draw_line_aa(dst, x1, y1, x2, y2, 10.5 * fade.max(0.3), [col[0], col[1], col[2], a_outer]);
    draw_line_aa(dst, x1, y1, x2, y2, 5.2 * fade.max(0.3), [col[0], col[1], col[2], a_mid]);
    draw_line_aa(dst, x1, y1, x2, y2, 2.2, [255, 255, 255, a_core]);
    // Starburst impact flare at target
    for k in 0..6 {
        let ang = (k as f32) * (std::f32::consts::PI / 3.0);
        let len = (24.0 + (k % 2) as f32 * 8.0) * fade.max(0.4);
        draw_line_aa(dst, x2, y2, x2 + ang.cos() * len, y2 + ang.sin() * len, 2.6, [255, 255, 255, a_mid]);
    }
    fill_circle_aa(dst, x2, y2, 16.0 * fade.max(0.35), [col[0], col[1], col[2], a_outer]);
    fill_circle_aa(dst, x2, y2, 7.0 * fade.max(0.35), [255, 255, 255, a_core]);
}

fn draw_line_aa(dst: &mut [u8], x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, rgba: [u8; 4]) {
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

fn draw_jelly_dot_line_aa(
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
        fill_circle_aa(dst, px, py, 3.0, [14, 24, 36, (rgba[3] as u32 * 140 / 255) as u8]);
        fill_circle_aa(dst, px, py, 2.1, rgba);
        d += spacing;
    }
}

/// Sculpted dark charcoal-obsidian SlimeWall barriers with soft cast shadow and crisp rim bevel
fn bake_slime_barrier(dst: &mut [u8], w: &SlimeWall) {
    let dx = w.x2 - w.x1;
    let dy = w.y2 - w.y1;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let pad = (w.thickness + 10.0) as i32;
    let min_x = (w.x1.min(w.x2) as i32 - pad).max(0);
    let max_x = (w.x1.max(w.x2) as i32 + pad).min(W_USIZE as i32 - 1);
    let min_y = (w.y1.min(w.y2) as i32 - pad).max(0);
    let max_y = (w.y1.max(w.y2) as i32 + pad).min(H_USIZE as i32 - 1);

    // 1. Soft underwater ambient drop shadow slightly below obstacle
    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let fx = px as f32 - 1.5;
            let fy = py as f32 - 4.5;
            let t = (((fx - w.x1) * dx + (fy - w.y1) * dy) / (len * len)).clamp(0.0, 1.0);
            let cx = w.x1 + dx * t;
            let cy = w.y1 + dy * t;
            let dist = ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy)).sqrt();
            let srad = w.thickness + 3.5;
            if dist < srad {
                let sa = ((1.0 - dist / srad).powf(1.6) * 95.0) as u8;
                blend_px(dst, px, py, 6, 10, 16, sa);
            }
        }
    }

    // 2. Smooth uniform capsule body with clean rounded tips, crisp dark outline, & glossy ridge
    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let fx = px as f32;
            let fy = py as f32;
            let t = (((fx - w.x1) * dx + (fy - w.y1) * dy) / (len * len)).clamp(0.0, 1.0);
            let cx = w.x1 + dx * t;
            let cy = w.y1 + dy * t;
            let rad = w.thickness;
            let dist = ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy)).sqrt();
            if dist > rad + 1.4 {
                continue;
            }
            let edge_a = ((rad + 1.1 - dist) / 1.4).clamp(0.0, 1.0);
            let u = dist / rad.max(1.0);
            let hl = ((fx - cx) * -0.45 + (fy - cy) * -0.75) / rad.max(1.0);
            let (r, g, b) = if u > 0.78 {
                (14.0, 18.0, 26.0)
            } else if hl > 0.34 && u < 0.70 {
                (82.0, 96.0, 114.0)
            } else {
                (30.0 + (1.0 - u) * 18.0, 38.0 + (1.0 - u) * 20.0, 50.0 + (1.0 - u) * 24.0)
            };
            let di = (py as usize * W_USIZE + px as usize) * 4;
            let ia = 1.0 - edge_a;
            dst[di] = (r * edge_a + dst[di] as f32 * ia) as u8;
            dst[di + 1] = (g * edge_a + dst[di + 1] as f32 * ia) as u8;
            dst[di + 2] = (b * edge_a + dst[di + 2] as f32 * ia) as u8;
        }
    }
}

/// Luminance-preserving translucent jelly creature composer (faceless glossy tier shells + fill level).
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
            let mut fr = (base[0] as f32 * fill_shade + shade[0] as f32 * (1.0 - l) * 0.35).min(255.0);
            let mut fg = (base[1] as f32 * fill_shade + shade[1] as f32 * (1.0 - l) * 0.35).min(255.0);
            let mut fb = (base[2] as f32 * fill_shade + shade[2] as f32 * (1.0 - l) * 0.35).min(255.0);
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
            let glass_r = base[0] as f32 * 0.42 + 245.0 * 0.58;
            let glass_g = base[1] as f32 * 0.42 + 245.0 * 0.58;
            let glass_b = base[2] as f32 * 0.42 + 245.0 * 0.58;
            let empty_r = (bg_r * 0.24 + glass_r * 0.76) * (0.48 + 0.52 * l);
            let empty_g = (bg_g * 0.24 + glass_g * 0.76) * (0.48 + 0.52 * l);
            let empty_b = (bg_b * 0.24 + glass_b * 0.76) * (0.48 + 0.52 * l);

            let fill_shade = 0.36 + 0.64 * l;
            let mut fr = (base[0] as f32 * fill_shade + shade[0] as f32 * (1.0 - l) * 0.35).min(255.0);
            let mut fg = (base[1] as f32 * fill_shade + shade[1] as f32 * (1.0 - l) * 0.35).min(255.0);
            let mut fb = (base[2] as f32 * fill_shade + shade[2] as f32 * (1.0 - l) * 0.35).min(255.0);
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

/// Renders cute cosmetic hats unlocked by achievements (1..=16) right onto Blue player jellies.
fn draw_hat(dst: &mut [u8], cx: f32, top_y: f32, s: f32, hat_id: u8) {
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
            for row in 0..16 {
                let p = row as f32 / 15.0;
                let y = top_y - (row as f32) * s;
                let hw = (14.0 * (1.0 - p)).max(1.5) * s;
                fill_rect_blend(dst, (cx - hw) as i32, y as i32, (hw * 2.0) as i32, 2, [64, 72, 185, 250]);
            }
            fill_rect_blend(dst, (cx - 17.0 * s) as i32, (top_y - 2.0 * s) as i32, (34.0 * s) as i32, (4.0 * s) as i32, [48, 54, 150, 255]);
        }
        3 => {
            stroke_circle_aa(dst, cx, top_y - 7.0 * s, 12.0 * s, 2.5, [255, 232, 102, 240]);
        }
        4 => {
            fill_rect_blend(dst, (cx - 15.0 * s) as i32, (top_y - 2.0 * s) as i32, (30.0 * s) as i32, (3.0 * s) as i32, [30, 34, 42, 255]);
            fill_rect_blend(dst, (cx - 10.0 * s) as i32, (top_y - 14.0 * s) as i32, (20.0 * s) as i32, (12.0 * s) as i32, [34, 38, 48, 255]);
            fill_rect_blend(dst, (cx - 10.0 * s) as i32, (top_y - 4.0 * s) as i32, (20.0 * s) as i32, (2.0 * s) as i32, [215, 52, 62, 255]);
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
            fill_circle_aa(dst, cx - 8.0 * s, top_y - 4.0 * s, 5.0 * s, [c[0], c[1], c[2], 250]);
            fill_circle_aa(dst, cx + 8.0 * s, top_y - 4.0 * s, 5.0 * s, [c[0], c[1], c[2], 250]);
            fill_circle_aa(dst, cx, top_y - 7.0 * s, 4.0 * s, [255, 255, 255, 245]);
        }
        _ => {
            fill_circle_aa(dst, cx, top_y - 6.0 * s, 7.5 * s, [255, 216, 62, 255]);
            stroke_circle_aa(dst, cx, top_y - 6.0 * s, 7.5 * s, 1.5, [28, 36, 44, 225]);
        }
    }
}

/// Renders a vivid chapter-matched thumbnail of any level (1..=75) for Level Select cards!
pub fn render_level_thumb(level_num: u8, out_rgba: &mut [u8], w: u32, h: u32) {
    let idx = ((level_num.clamp(1, 75)) - 1) as usize;
    let lvl = &CAMPAIGN_LEVELS[idx];
    let theme = VatTheme::from_u32(lvl.chapter as u32);
    let (top, bot, wave_hi, ray_col) = match theme {
        VatTheme::EasyEmerald => ([14, 108, 72], [8, 52, 40], [116, 212, 118], [248, 240, 168]),
        VatTheme::EasyAqua => ([22, 162, 186], [10, 68, 106], [90, 212, 226], [220, 250, 210]),
        VatTheme::MidDeepSea => ([116, 42, 92], [24, 18, 54], [180, 96, 168], [250, 198, 130]),
        VatTheme::HardViolet => ([44, 72, 82], [22, 34, 44], [218, 158, 88], [248, 206, 134]),
        VatTheme::HardCrimson => ([140, 26, 72], [18, 24, 78], [190, 92, 168], [216, 196, 245]),
    };

    let wu = w as usize;
    let hu = h as usize;
    for y in 0..hu {
        let ty = y as f32 / (hu.max(1) as f32 - 1.0);
        let br = top[0] as f32 + (bot[0] as f32 - top[0] as f32) * ty;
        let bg = top[1] as f32 + (bot[1] as f32 - top[1] as f32) * ty;
        let bb = top[2] as f32 + (bot[2] as f32 - top[2] as f32) * ty;
        for x in 0..wu {
            let tx = x as f32 / (wu.max(1) as f32 - 1.0);
            let wv = ((tx * 4.2 + ty * 4.8).sin() * 0.5 + 0.5).powf(2.0) * 0.28;
            let ray = ((1.0 - ty) * (1.0 - ((tx - 0.5) * 1.9).abs()).clamp(0.0, 1.0)).powf(1.8) * 0.34;
            let r = (br * (1.0 - wv) + wave_hi[0] as f32 * wv) * (1.0 - ray) + ray_col[0] as f32 * ray;
            let g = (bg * (1.0 - wv) + wave_hi[1] as f32 * wv) * (1.0 - ray) + ray_col[1] as f32 * ray;
            let b = (bb * (1.0 - wv) + wave_hi[2] as f32 * wv) * (1.0 - ray) + ray_col[2] as f32 * ray;
            let i = (y * wu + x) * 4;
            out_rgba[i] = r.clamp(0.0, 255.0) as u8;
            out_rgba[i + 1] = g.clamp(0.0, 255.0) as u8;
            out_rgba[i + 2] = b.clamp(0.0, 255.0) as u8;
            out_rgba[i + 3] = 255;
        }
    }

    let sx = w as f32 / CANVAS_W as f32;
    let sy = h as f32 / CANVAS_H as f32;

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
                        out_rgba[i] = 20;
                        out_rgba[i + 1] = 24;
                        out_rgba[i + 2] = 32;
                    }
                }
            }
        }
    }

    for b in lvl.buildings {
        let cx = b.x * sx;
        let cy = b.y * sy;
        let fac = Faction::from_level(b.faction);
        let col = fac.palette().1;
        let hi = fac.palette().0;
        let r = if b.kind == slime_core::levels::LevelKind::Boss { 6.8 } else { 4.5 };
        for py in ((cy - r - 1.5) as i32).max(0)..=((cy + r + 1.5) as i32).min(h as i32 - 1) {
            for px in ((cx - r - 1.5) as i32).max(0)..=((cx + r + 1.5) as i32).min(w as i32 - 1) {
                let dx = px as f32 - cx;
                let dy = py as f32 - cy;
                let d = (dx * dx + dy * dy).sqrt();
                if d <= r + 1.0 {
                    let i = (py as usize * wu + px as usize) * 4;
                    if d > r - 0.85 {
                        if fac == Faction::Blue {
                            out_rgba[i] = 225;
                            out_rgba[i + 1] = 248;
                            out_rgba[i + 2] = 255;
                        } else {
                            out_rgba[i] = 18;
                            out_rgba[i + 1] = 24;
                            out_rgba[i + 2] = 32;
                        }
                    } else if dx + dy < -r * 0.35 {
                        out_rgba[i] = ((col[0] as u16 + 255) / 2) as u8;
                        out_rgba[i + 1] = ((col[1] as u16 + 255) / 2) as u8;
                        out_rgba[i + 2] = ((col[2] as u16 + 255) / 2) as u8;
                    } else {
                        out_rgba[i] = ((col[0] as u16 * 2 + hi[0] as u16) / 3) as u8;
                        out_rgba[i + 1] = ((col[1] as u16 * 2 + hi[1] as u16) / 3) as u8;
                        out_rgba[i + 2] = ((col[2] as u16 * 2 + hi[2] as u16) / 3) as u8;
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

fn make_slime_stamp(sz: usize, fac: Faction) -> SpriteRgba {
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
                // Crisp dark gelatinous rim outline
                (shade[0] as f32 * 0.38, shade[1] as f32 * 0.38, shade[2] as f32 * 0.38)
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
                blend_px(dst, x, y, rgba[0], rgba[1], rgba[2], (rgba[3] as f32 * cov) as u8);
            }
        }
    }
}

fn stroke_rounded_rect_aa(dst: &mut [u8], x0: i32, y0: i32, w: i32, h: i32, r: i32, rgba: [u8; 4]) {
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
                blend_px(dst, x, y, rgba[0], rgba[1], rgba[2], (rgba[3] as f32 * cov) as u8);
            }
        }
    }
}
