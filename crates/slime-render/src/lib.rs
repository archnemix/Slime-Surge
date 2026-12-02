use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use fontdue::{Font, FontSettings, Metrics};
use slime_core::{
    Faction, Generator, GeneratorKind, LabWeapon, RadialAction, SimState, StageMode, VatTheme,
    CANVAS_H, CANVAS_W, FORT_RANGE, STAGE_OFFSET_X, STAGE_OFFSET_Y,
};
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, Path,
    PathBuilder, Pixmap, PixmapMut, PixmapPaint, Point, RadialGradient, SpreadMode, Stroke,
    StrokeDash, Transform,
};
use zune_jpeg::JpegDecoder;

static BG_ARENA_JPG: &[u8] = include_bytes!("../../../assets/bg/bg_arena.jpg");
static BG_MENU_JPG: &[u8] = include_bytes!("../../../assets/bg/bg_menu.jpg");
static BG_VICTORY_JPG: &[u8] = include_bytes!("../../../assets/bg/bg_victory.jpg");
static FONT_TTF: &[u8] = include_bytes!("../../../assets/fonts/DejaVuSans-Bold.ttf");

const GEN_SCRATCH_SZ: u32 = 184;
const GEN_HALF: f32 = 92.0;

#[derive(Clone)]
struct CachedGlyph {
    metrics: Metrics,
    bitmap: Vec<u8>,
}

pub struct Renderer {
    arena_raw: Vec<u8>,
    menu_bg: Vec<u8>,
    victory_bg: Vec<u8>,
    arena_tinted: Vec<u8>,
    cached_theme: Option<VatTheme>,
    font: Font,
    glyphs: HashMap<(char, u16), CachedGlyph>,
    gen_pixmap: Pixmap,
    gen_mask: Mask,
}

impl Renderer {
    pub fn new() -> Self {
        let arena_raw = decode_jpeg_rgba(BG_ARENA_JPG);
        let menu_bg = decode_jpeg_rgba(BG_MENU_JPG);
        let victory_bg = decode_jpeg_rgba(BG_VICTORY_JPG);
        let font = Font::from_bytes(FONT_TTF, FontSettings::default())
            .expect("embedded font failed to parse");

        let mut r = Self {
            arena_tinted: arena_raw.clone(),
            arena_raw,
            menu_bg,
            victory_bg,
            cached_theme: Some(VatTheme::BioSlate),
            font,
            glyphs: HashMap::new(),
            gen_pixmap: Pixmap::new(GEN_SCRATCH_SZ, GEN_SCRATCH_SZ).unwrap(),
            gen_mask: Mask::new(GEN_SCRATCH_SZ, GEN_SCRATCH_SZ).unwrap(),
        };
        r.prewarm_glyphs();
        r
    }

    fn prewarm_glyphs(&mut self) {
        let sizes = [11u16, 13, 18, 22, 32];
        for sz in sizes {
            for b in 32u8..=126 {
                let ch = b as char;
                let (metrics, bitmap) = self.font.rasterize(ch, sz as f32);
                self.glyphs.insert((ch, sz), CachedGlyph { metrics, bitmap });
            }
        }
    }

    fn ensure_theme_bg(&mut self, theme: VatTheme) {
        if self.cached_theme == Some(theme) {
            return;
        }
        self.cached_theme = Some(theme);
        if theme == VatTheme::BioSlate {
            self.arena_tinted.copy_from_slice(&self.arena_raw);
            return;
        }
        let target: [f32; 3] = match theme {
            VatTheme::BioSlate => [1.0, 1.0, 1.0],
            VatTheme::EmeraldMutagen => [0.58, 1.18, 0.72],
            VatTheme::AmberCatalyst => [1.26, 0.92, 0.56],
            VatTheme::VioletPlasma => [1.05, 0.68, 1.24],
            VatTheme::CrimsonSurge => [1.26, 0.58, 0.68],
        };
        for (dst, src) in self
            .arena_tinted
            .chunks_exact_mut(4)
            .zip(self.arena_raw.chunks_exact(4))
        {
            let r = (src[0] as f32 * target[0]).min(255.0) as u8;
            let g = (src[1] as f32 * target[1]).min(255.0) as u8;
            let b = (src[2] as f32 * target[2]).min(255.0) as u8;
            dst[0] = r;
            dst[1] = g;
            dst[2] = b;
            dst[3] = 255;
        }
    }

    pub fn render_into(&mut self, sim: &SimState, out_rgba: &mut [u8]) {
        let expected = (CANVAS_W * CANVAS_H * 4) as usize;
        assert!(out_rgba.len() >= expected);

        match sim.mode {
            StageMode::MenuPreview => {
                out_rgba[..expected].copy_from_slice(&self.menu_bg);
                let mut pm = PixmapMut::from_bytes(&mut out_rgba[..expected], CANVAS_W, CANVAS_H)
                    .expect("pixmap mut");
                self.draw_menu_overlay(&mut pm, sim);
                return;
            }
            StageMode::VictoryPreview => {
                out_rgba[..expected].copy_from_slice(&self.victory_bg);
                let mut pm = PixmapMut::from_bytes(&mut out_rgba[..expected], CANVAS_W, CANVAS_H)
                    .expect("pixmap mut");
                self.draw_victory_overlay(&mut pm, sim);
                return;
            }
            _ => {
                self.ensure_theme_bg(sim.theme);
                out_rgba[..expected].copy_from_slice(&self.arena_tinted);
            }
        }

        let mut pm =
            PixmapMut::from_bytes(&mut out_rgba[..expected], CANVAS_W, CANVAS_H).expect("pixmap mut");

        // 1. Subtle animated bio-vat micro-bubbles in background
        self.draw_vat_bubbles(&mut pm, sim);

        let stage_xf = Transform::from_translate(STAGE_OFFSET_X, STAGE_OFFSET_Y);

        // 2. Viscous slime barrier walls
        for w in &sim.walls {
            draw_slime_wall(&mut pm, w.x1, w.y1, w.x2, w.y2, w.thickness, stage_xf);
        }

        // 3. Fort range ring on hover / selection
        for g in &sim.generators {
            if g.kind == GeneratorKind::Fort
                && (sim.selected_id == Some(g.id)
                    || sim.hovered_id == Some(g.id)
                    || sim.mode == StageMode::GeneratorFillLab)
            {
                let rng = if sim.mode == StageMode::GeneratorFillLab {
                    54.0
                } else {
                    FORT_RANGE
                };
                draw_fort_range(&mut pm, g, rng, stage_xf);
            }
        }

        // 4. Selection ring & targeting sightline
        if let Some(sel) = sim.selected_id {
            if let Some(g) = sim.generators.get(sel) {
                draw_selection_ring(&mut pm, g, sim.time, stage_xf);
                if sim.mode == StageMode::InteractiveArena && sim.pending_weapon.is_none() {
                    draw_aim_line(&mut pm, g, sim.pointer_x, sim.pointer_y, sim.hovered_id, stage_xf);
                }
            }
        }
        if let Some((lab_id, weapon)) = sim.pending_weapon {
            if let Some(g) = sim.generators.get(lab_id) {
                draw_weapon_aim(&mut pm, g, weapon, sim.pointer_x, sim.pointer_y, sim.time, stage_xf);
            }
        }

        // 5. Pedestals under all generators
        for g in &sim.generators {
            draw_pedestal(&mut pm, g, sim.theme, stage_xf);
        }

        // 6. Generator bodies + clipped wavy liquid fill + state overlays
        for g in &sim.generators {
            self.draw_generator(&mut pm, g, sim);
        }

        // 7. Flying slime packets & Fort turret bolts
        for p in &sim.packets {
            draw_packet(&mut pm, p, stage_xf);
        }
        for b in &sim.bolts {
            draw_turret_bolt(&mut pm, b, stage_xf);
        }

        // 8. Splashes & Floating tags
        for s in &sim.splashes {
            draw_splash(&mut pm, s, stage_xf);
        }

        // 9. Crisp outlined unit counts + labels on top of generators & packets
        for g in &sim.generators {
            let cap = g.stats().cap;
            let num_color = if !g.faction.is_neutral() && g.units >= cap {
                [0xFF, 0xEC, 0x42] // crisp bright yellow when at or above cap
            } else {
                [0xFF, 0xFF, 0xFF]
            };
            let gx = STAGE_OFFSET_X + g.x;
            let gy = STAGE_OFFSET_Y + g.y + if g.kind == GeneratorKind::Lab { 10.0 } else { 8.0 };
            let txt = g.units.to_string();
            let sz = if g.kind == GeneratorKind::Boss { 22 } else { 18 };
            self.draw_outlined_text(&mut pm, &txt, gx, gy, sz, num_color, true);

            if let Some(lbl) = g.label {
                self.draw_outlined_text(
                    &mut pm,
                    lbl,
                    STAGE_OFFSET_X + g.x,
                    STAGE_OFFSET_Y + g.y + 42.0 * g.swell_scale().min(1.15),
                    11,
                    [0xDC, 0xF4, 0xFA],
                    true,
                );
            }
        }

        for p in &sim.packets {
            let txt = p.units.to_string();
            self.draw_outlined_text(
                &mut pm,
                &txt,
                STAGE_OFFSET_X + p.x,
                STAGE_OFFSET_Y + p.y + 4.0,
                13,
                [0xFF, 0xFF, 0xFF],
                true,
            );
        }

        for tg in &sim.tags {
            let alpha = ((1.0 - (tg.t / tg.duration)).clamp(0.0, 1.0) * 255.0) as u8;
            if alpha > 16 {
                self.draw_outlined_text(
                    &mut pm,
                    &tg.text,
                    STAGE_OFFSET_X + tg.x,
                    STAGE_OFFSET_Y + tg.y,
                    13,
                    tg.color,
                    true,
                );
            }
        }

        // 10. Radial context buttons on selected generator
        if sim.mode == StageMode::InteractiveArena {
            if let Some(sel) = sim.selected_id {
                let btns = sim.radial_buttons_for(sel);
                for btn in &btns {
                    self.draw_radial_button(&mut pm, btn, stage_xf);
                }
            }
        }

        // 11. Minimalist outer-frame HUD (Faction power gauge + subtle header pill)
        self.draw_hud(&mut pm, sim);
    }

    fn draw_vat_bubbles(&self, pm: &mut PixmapMut, sim: &SimState) {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        for i in 0..16 {
            let (x, y, r) = sim.ambient_bubble_pos(i);
            paint.set_color_rgba8(205, 248, 255, 28);
            if let Some(p) = circle_path(x, y, r) {
                pm.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
            }
            paint.set_color_rgba8(245, 255, 255, 52);
            if let Some(p) = circle_path(x - r * 0.28, y - r * 0.28, r * 0.35) {
                pm.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }
    }

    fn draw_generator(&mut self, pm: &mut PixmapMut, g: &Generator, sim: &SimState) {
        self.gen_pixmap.fill(Color::TRANSPARENT);
        self.gen_mask.clear();

        // Elastic squash-and-stretch on morph or capture splash
        let (mut sx, mut sy) = (1.0f32, 1.0f32);
        if g.morph_timer > 0.0 && g.morph_total > 0.0 {
            let p = 1.0 - (g.morph_timer / g.morph_total);
            let wob = (p * TAU * 2.5).sin() * (1.0 - p) * 0.24;
            sx += wob;
            sy -= wob;
        } else if g.capture_splash > 0.0 {
            let p = g.capture_splash / 0.45;
            let wob = (p * PI * 3.0).sin() * p * 0.16;
            sx += wob;
            sy -= wob * 0.8;
        } else {
            // Subtle idle breathing pulse
            let breath = (g.phase).sin() * 0.022;
            sx += breath;
            sy -= breath * 0.8;
        }

        let swell = g.swell_scale();
        sx *= swell;
        sy *= swell;

        let local_xf = Transform::from_translate(GEN_HALF, GEN_HALF + 10.0)
            .pre_scale(sx, sy);

        let body_path = build_generator_body(g, g.phase);

        // 1. Dark translucent outer vessel shell (empty part above liquid line!)
        let (core, hi, shade) = g.faction.palette();
        {
            let mut gpm = self.gen_pixmap.as_mut();
            let mut shell_paint = Paint::default();
            shell_paint.anti_alias = true;
            shell_paint.shader = LinearGradient::new(
                Point::from_xy(0.0, -45.0),
                Point::from_xy(0.0, 26.0),
                vec![
                    GradientStop::new(0.0, Color::from_rgba8(22, 34, 44, 155)),
                    GradientStop::new(1.0, Color::from_rgba8(12, 20, 28, 195)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            )
            .unwrap();
            gpm.fill_path(&body_path, &shell_paint, FillRule::Winding, local_xf, None);
        }

        // 2. Mask interior cavity and draw clipped wavy liquid slime fill!
        self.gen_mask
            .fill_path(&body_path, FillRule::Winding, true, local_xf);

        let fill_ratio = g.fill_ratio();
        let (min_y, max_y) = body_y_bounds(g.kind);
        let liquid_top = max_y - (max_y - min_y) * fill_ratio;
        let wave_amp = if fill_ratio >= 0.99 {
            0.4
        } else {
            2.8 * (1.0 - (fill_ratio - 0.5).abs() * 0.6)
        };
        let liquid_path = build_liquid_wave_path(-70.0, 70.0, liquid_top, max_y + 18.0, g.phase, wave_amp);

        {
            let mut gpm = self.gen_pixmap.as_mut();
            let mut liq_paint = Paint::default();
            liq_paint.anti_alias = true;
            liq_paint.shader = LinearGradient::new(
                Point::from_xy(-25.0, min_y),
                Point::from_xy(15.0, max_y),
                vec![
                    GradientStop::new(0.0, Color::from_rgba8(hi[0], hi[1], hi[2], 245)),
                    GradientStop::new(0.35, Color::from_rgba8(core[0], core[1], core[2], 250)),
                    GradientStop::new(1.0, Color::from_rgba8(shade[0], shade[1], shade[2], 255)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            )
            .unwrap();
            gpm.fill_path(
                &liquid_path,
                &liq_paint,
                FillRule::Winding,
                local_xf,
                Some(&self.gen_mask),
            );

            // Bright liquid meniscus crest line on top of slime surface!
            let crest = build_wave_crest_path(-65.0, 65.0, liquid_top, g.phase, wave_amp);
            let mut crest_paint = Paint::default();
            crest_paint.anti_alias = true;
            crest_paint.set_color_rgba8(
                hi[0].saturating_add(38),
                hi[1].saturating_add(38),
                hi[2].saturating_add(38),
                215,
            );
            let crest_stroke = Stroke {
                width: 2.3,
                line_cap: LineCap::Round,
                ..Default::default()
            };
            gpm.stroke_path(
                &crest,
                &crest_paint,
                &crest_stroke,
                local_xf,
                Some(&self.gen_mask),
            );

            // Tiny rising bubbles inside the liquid slime
            let mut bpaint = Paint::default();
            bpaint.anti_alias = true;
            bpaint.set_color_rgba8(255, 255, 255, 90);
            for bi in 0..3 {
                let bfx = -12.0 + (bi as f32) * 12.0 + (g.phase * 0.7 + bi as f32).sin() * 3.0;
                let span = (max_y - liquid_top - 4.0).max(4.0);
                let bfy = max_y - ((g.phase * 7.0 + bi as f32 * 13.0) % span);
                if let Some(bp) = circle_path(bfx, bfy, 2.0 + (bi % 2) as f32 * 0.9) {
                    gpm.fill_path(&bp, &bpaint, FillRule::Winding, local_xf, Some(&self.gen_mask));
                }
            }

            // Soft specular rim highlight across upper-left outer membrane
            let mut spec_paint = Paint::default();
            spec_paint.anti_alias = true;
            spec_paint.set_color_rgba8(255, 255, 255, 76);
            if let Some(hl) = build_specular_crescent(g.kind) {
                gpm.fill_path(&hl, &spec_paint, FillRule::Winding, local_xf, Some(&self.gen_mask));
            }
        }

        // 3. Crisp dark cel-shaded outer outline + architectural tier details
        {
            let mut gpm = self.gen_pixmap.as_mut();
            let mut out_paint = Paint::default();
            out_paint.anti_alias = true;
            out_paint.set_color_rgba8(11, 20, 29, 245);
            let out_stroke = Stroke {
                width: 2.5,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            };
            gpm.stroke_path(&body_path, &out_paint, &out_stroke, local_xf, None);

            // Kind-specific tier ornaments (spawner collar pips, lab rings/weapon arc, fort visor, boss crown)
            draw_generator_ornaments(&mut gpm, g, sim.time, local_xf);

            // Expressive cel-shaded eyes!
            draw_generator_eyes(&mut gpm, g, sim, local_xf);

            // Frozen / Infected overlays
            if g.frozen {
                draw_frozen_shell(&mut gpm, &body_path, g.phase, local_xf);
            } else if g.infected {
                draw_infected_spores(&mut gpm, g.phase, local_xf);
            }
        }

        // Blit scratch generator pixmap onto main canvas
        let dest_x = (STAGE_OFFSET_X + g.x - GEN_HALF).round() as i32;
        let dest_y = (STAGE_OFFSET_Y + g.y - GEN_HALF - 10.0).round() as i32;
        pm.draw_pixmap(
            dest_x,
            dest_y,
            self.gen_pixmap.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }

    fn draw_radial_button(&mut self, pm: &mut PixmapMut, btn: &slime_core::RadialButton, stage_xf: Transform) {
        let mut paint = Paint::default();
        paint.anti_alias = true;

        // Shadow
        paint.set_color_rgba8(6, 12, 18, 145);
        if let Some(sp) = circle_path(btn.x, btn.y + 3.0, btn.radius + 2.0) {
            pm.fill_path(&sp, &paint, FillRule::Winding, stage_xf, None);
        }

        // Pill circle fill
        let (top_c, bot_c) = if btn.enabled {
            (
                Color::from_rgba8(34, 96, 128, 245),
                Color::from_rgba8(16, 48, 68, 245),
            )
        } else {
            (
                Color::from_rgba8(42, 52, 60, 210),
                Color::from_rgba8(24, 30, 36, 210),
            )
        };
        paint.shader = LinearGradient::new(
            Point::from_xy(btn.x, btn.y - btn.radius),
            Point::from_xy(btn.x, btn.y + btn.radius),
            vec![
                GradientStop::new(0.0, top_c),
                GradientStop::new(1.0, bot_c),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap();
        if let Some(cp) = circle_path(btn.x, btn.y, btn.radius) {
            pm.fill_path(&cp, &paint, FillRule::Winding, stage_xf, None);
            paint.shader = tiny_skia::Shader::SolidColor(if btn.enabled {
                Color::from_rgba8(130, 232, 255, 235)
            } else {
                Color::from_rgba8(100, 118, 130, 175)
            });
            pm.stroke_path(
                &cp,
                &paint,
                &Stroke {
                    width: 2.0,
                    ..Default::default()
                },
                stage_xf,
                None,
            );
        }

        // Crisp mini glyph / cost inside radial button
        let short = match btn.action {
            RadialAction::BuildBarracks => "SPN",
            RadialAction::BuildFort => "BST",
            RadialAction::BuildLab => "LAB",
            RadialAction::Upgrade => "UP+",
            RadialAction::ChargeWeapon(LabWeapon::Freeze) => "ICE",
            RadialAction::ChargeWeapon(LabWeapon::Infect) => "TOX",
            RadialAction::ChargeWeapon(LabWeapon::Capture) => "SRG",
        };
        let col = if btn.enabled {
            [0xFF, 0xFF, 0xFF]
        } else {
            [0x9A, 0xA8, 0xB4]
        };
        self.draw_outlined_text(
            pm,
            short,
            STAGE_OFFSET_X + btn.x,
            STAGE_OFFSET_Y + btn.y - 1.0,
            11,
            col,
            true,
        );
        self.draw_outlined_text(
            pm,
            &btn.cost.to_string(),
            STAGE_OFFSET_X + btn.x,
            STAGE_OFFSET_Y + btn.y + 13.0,
            11,
            if btn.enabled {
                [0xFF, 0xE6, 0x45]
            } else {
                [0xB0, 0x72, 0x72]
            },
            true,
        );
    }

    fn draw_hud(&mut self, pm: &mut PixmapMut, sim: &SimState) {
        // Minimalist bottom Faction Power Balance bar inside bottom vat margin (y=615)
        let totals = sim.faction_power_totals();
        let grand: i32 = totals.iter().map(|t| t.1).sum();
        if grand > 0 && sim.mode != StageMode::GeneratorFillLab {
            let bx = 262.0f32;
            let by = 612.0f32;
            let bw = 500.0f32;
            let bh = 12.0f32;
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.set_color_rgba8(10, 18, 24, 215);
            if let Some(bg) = rounded_rect_path(bx - 3.0, by - 3.0, bw + 6.0, bh + 6.0, 8.0) {
                pm.fill_path(&bg, &paint, FillRule::Winding, Transform::identity(), None);
            }
            let mut cur_x = bx;
            for (idx, (fac, sum)) in totals.iter().enumerate() {
                let seg_w = if idx + 1 == totals.len() {
                    (bx + bw) - cur_x
                } else {
                    (bw * (*sum as f32 / grand as f32)).max(4.0)
                };
                let (c, hi, _) = fac.palette();
                paint.shader = LinearGradient::new(
                    Point::from_xy(cur_x, by),
                    Point::from_xy(cur_x, by + bh),
                    vec![
                        GradientStop::new(0.0, Color::from_rgba8(hi[0], hi[1], hi[2], 245)),
                        GradientStop::new(1.0, Color::from_rgba8(c[0], c[1], c[2], 245)),
                    ],
                    SpreadMode::Pad,
                    Transform::identity(),
                )
                .unwrap();
                if let Some(r) = tiny_skia::Rect::from_xywh(cur_x, by, seg_w.max(1.0), bh) {
                    pm.fill_rect(r, &paint, Transform::identity(), None);
                }
                cur_x += seg_w;
            }
            paint.shader = tiny_skia::Shader::SolidColor(Color::from_rgba8(140, 210, 225, 160));
            if let Some(br) = rounded_rect_path(bx - 1.0, by - 1.0, bw + 2.0, bh + 2.0, 6.0) {
                pm.stroke_path(
                    &br,
                    &paint,
                    &Stroke {
                        width: 1.5,
                        ..Default::default()
                    },
                    Transform::identity(),
                    None,
                );
            }
        }

        // Subtle Stage / Vat Theme pill in top vat margin
        let title = match sim.mode {
            StageMode::InteractiveArena => {
                if let Some((_, w)) = sim.pending_weapon {
                    format!("TARGET GENERATOR FOR {}", w.label().to_uppercase())
                } else {
                    format!("SLIME-SURGE  ·  {}", sim.theme.name())
                }
            }
            StageMode::GeneratorFillLab => "GENERATOR ANATOMY & LIQUID FILL LAB".to_string(),
            StageMode::FactionsShowcase => format!("FACTIONS & SURGE COMBAT  ·  {}", sim.theme.name()),
            StageMode::MenuPreview | StageMode::VictoryPreview => String::new(),
        };
        if !title.is_empty() {
            self.draw_outlined_text(pm, &title, 512.0, 24.0, 13, [0xD4, 0xF5, 0xFC], true);
        }
    }

    fn draw_menu_overlay(&mut self, pm: &mut PixmapMut, _sim: &SimState) {
        self.draw_outlined_text(pm, "SLIME-SURGE", 512.0, 165.0, 32, [0x76, 0xEE, 0xFF], true);
        self.draw_outlined_text(
            pm,
            "TACTICAL BIO-VAT STRATEGY",
            512.0,
            202.0,
            13,
            [0xDC, 0xF7, 0xFF],
            true,
        );
        // Clean 2013-style Play button pill
        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.shader = LinearGradient::new(
            Point::from_xy(512.0, 290.0),
            Point::from_xy(512.0, 344.0),
            vec![
                GradientStop::new(0.0, Color::from_rgba8(42, 184, 242, 245)),
                GradientStop::new(1.0, Color::from_rgba8(12, 98, 165, 245)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap();
        if let Some(r) = rounded_rect_path(412.0, 290.0, 200.0, 54.0, 27.0) {
            pm.fill_path(&r, &paint, FillRule::Winding, Transform::identity(), None);
            paint.shader = tiny_skia::Shader::SolidColor(Color::from_rgba8(180, 245, 255, 240));
            pm.stroke_path(
                &r,
                &paint,
                &Stroke {
                    width: 2.5,
                    ..Default::default()
                },
                Transform::identity(),
                None,
            );
        }
        self.draw_outlined_text(pm, "PLAY", 512.0, 324.0, 22, [0xFF, 0xFF, 0xFF], true);
    }

    fn draw_victory_overlay(&mut self, pm: &mut PixmapMut, _sim: &SimState) {
        self.draw_outlined_text(
            pm,
            "CHAMBER PURIFIED!",
            512.0,
            148.0,
            32,
            [0xFF, 0xEC, 0x5E],
            true,
        );
        self.draw_outlined_text(
            pm,
            "ALL SLIME GENERATORS CAPTURED",
            512.0,
            188.0,
            13,
            [0xE4, 0xFB, 0xFF],
            true,
        );
    }

    fn draw_outlined_text(
        &mut self,
        pm: &mut PixmapMut,
        text: &str,
        cx: f32,
        baseline_y: f32,
        size: u16,
        color: [u8; 3],
        centered: bool,
    ) {
        let mut total_w = 0.0f32;
        for ch in text.chars() {
            if let Some(g) = self.glyphs.get(&(ch, size)) {
                total_w += g.metrics.advance_width;
            } else {
                let (metrics, bitmap) = self.font.rasterize(ch, size as f32);
                total_w += metrics.advance_width;
                self.glyphs.insert((ch, size), CachedGlyph { metrics, bitmap });
            }
        }
        let start_x = if centered { cx - total_w * 0.5 } else { cx };

        // Pass 1: crisp dark outline offsets
        let offsets = [
            (-1.5f32, 0.0f32),
            (1.5, 0.0),
            (0.0, -1.5),
            (0.0, 1.5),
            (-1.1, -1.1),
            (1.1, -1.1),
            (-1.1, 1.1),
            (1.1, 1.1),
        ];
        for &(ox, oy) in &offsets {
            self.blit_text_pass(pm, text, start_x + ox, baseline_y + oy, size, [8, 14, 20]);
        }
        // Pass 2: crisp foreground glyph fill
        self.blit_text_pass(pm, text, start_x, baseline_y, size, color);
    }

    fn blit_text_pass(
        &self,
        pm: &mut PixmapMut,
        text: &str,
        start_x: f32,
        baseline_y: f32,
        size: u16,
        rgb: [u8; 3],
    ) {
        let w = pm.width() as i32;
        let h = pm.height() as i32;
        let data = pm.data_mut();
        let mut pen_x = start_x;
        for ch in text.chars() {
            let Some(g) = self.glyphs.get(&(ch, size)) else {
                continue;
            };
            let gx = (pen_x + g.metrics.xmin as f32).round() as i32;
            let gy =
                (baseline_y - (g.metrics.height as f32 + g.metrics.ymin as f32)).round() as i32;
            for row in 0..g.metrics.height {
                let py = gy + row as i32;
                if py < 0 || py >= h {
                    continue;
                }
                for col in 0..g.metrics.width {
                    let px = gx + col as i32;
                    if px < 0 || px >= w {
                        continue;
                    }
                    let a = g.bitmap[row * g.metrics.width + col];
                    if a == 0 {
                        continue;
                    }
                    let idx = ((py * w + px) * 4) as usize;
                    let af = a as u16;
                    let inv = 255 - af;
                    data[idx] = ((rgb[0] as u16 * af + data[idx] as u16 * inv) / 255) as u8;
                    data[idx + 1] =
                        ((rgb[1] as u16 * af + data[idx + 1] as u16 * inv) / 255) as u8;
                    data[idx + 2] =
                        ((rgb[2] as u16 * af + data[idx + 2] as u16 * inv) / 255) as u8;
                }
            }
            pen_x += g.metrics.advance_width;
        }
    }
}

fn decode_jpeg_rgba(bytes: &[u8]) -> Vec<u8> {
    let mut dec = JpegDecoder::new(bytes);
    let rgb = dec.decode().expect("embedded JPEG decode failed");
    let info = dec.info().expect("embedded JPEG info missing");
    assert_eq!(info.width, CANVAS_W as u16);
    assert_eq!(info.height, CANVAS_H as u16);
    let mut rgba = Vec::with_capacity((CANVAS_W * CANVAS_H * 4) as usize);
    for px in rgb.chunks_exact(3) {
        rgba.push(px[0]);
        rgba.push(px[1]);
        rgba.push(px[2]);
        rgba.push(255);
    }
    rgba
}

fn body_y_bounds(kind: GeneratorKind) -> (f32, f32) {
    match kind {
        GeneratorKind::House => (-44.0, 20.0),
        GeneratorKind::Barracks => (-52.0, 22.0),
        GeneratorKind::Fort => (-46.0, 22.0),
        GeneratorKind::Lab => (-64.0, 22.0),
        GeneratorKind::Boss => (-64.0, 26.0),
    }
}

fn build_generator_body(g: &Generator, phase: f32) -> Path {
    let mut pb = PathBuilder::new();
    match g.kind {
        GeneratorKind::House => {
            // Plump droplet slime dome + curved spout antenna at top
            let sway = (phase * 0.9).sin() * 4.0;
            pb.move_to(-26.0, 10.0);
            pb.cubic_to(-29.0, -14.0, -14.0, -28.0, -5.0, -31.0);
            pb.cubic_to(-6.0, -42.0, 2.0 + sway, -49.0, 10.0 + sway, -44.0);
            pb.cubic_to(6.0 + sway * 0.4, -38.0, 5.0, -34.0, 7.0, -30.0);
            pb.cubic_to(19.0, -27.0, 29.0, -13.0, 26.0, 10.0);
            pb.cubic_to(24.0, 20.0, 12.0, 22.0, 0.0, 22.0);
            pb.cubic_to(-12.0, 22.0, -24.0, 20.0, -26.0, 10.0);
            pb.close();
        }
        GeneratorKind::Barracks => {
            // Plump powerhouse dome with 2..6 distinct, non-overlapping swaying slime-emitter tentacles
            let tent_count = (g.level as usize) + 2;
            let base_r = 27.0 + (g.level as f32) * 1.6;
            pb.move_to(-base_r, 12.0);
            pb.cubic_to(-base_r - 3.0, -8.0, -base_r * 0.90, -22.0, -base_r * 0.78, -27.0);

            let span_start = -base_r * 0.78;
            let span_end = base_r * 0.78;
            let step = (span_end - span_start) / (tent_count as f32);
            for i in 0..tent_count {
                let x0 = span_start + i as f32 * step;
                let x1 = x0 + step;
                let xm = (x0 + x1) * 0.5;
                let norm = (i as f32 - (tent_count as f32 - 1.0) * 0.5) / ((tent_count as f32).max(2.0) * 0.5);
                let h = 15.0 + (1.0 - norm.abs()) * 5.0 + (g.level as f32) * 0.9;
                let sway = (phase * 1.15 + i as f32 * 0.85).sin() * 2.4 + norm * 3.5;
                let tip_y = -28.0 - h;
                pb.cubic_to(x0 + 0.5, -32.0, xm - step * 0.28 + sway, tip_y, xm + sway, tip_y);
                pb.cubic_to(xm + step * 0.28 + sway, tip_y, x1 - 0.5, -32.0, x1, -27.0);
            }

            pb.cubic_to(base_r * 0.90, -22.0, base_r + 3.0, -8.0, base_r, 12.0);
            pb.cubic_to(base_r - 2.0, 21.0, 12.0, 23.0, 0.0, 23.0);
            pb.cubic_to(-12.0, 23.0, -base_r + 2.0, 21.0, -base_r, 12.0);
            pb.close();
        }
        GeneratorKind::Fort => {
            // Broad sturdy bastion with crenellated slime battlements (2..4 merlons by level)
            let w = 29.0 + (g.level as f32) * 1.2;
            let merlons = if g.level <= 1 { 2 } else { 3 };
            pb.move_to(-w, 12.0);
            pb.cubic_to(-w - 2.0, -8.0, -w, -26.0, -w + 3.0, -38.0);
            // Crenellation profile across top
            let top_w = (w - 3.0) * 2.0;
            let segs = merlons * 2 - 1;
            let seg_w = top_w / segs as f32;
            let mut cx = -w + 3.0;
            for s in 0..segs {
                let nx = cx + seg_w;
                if s % 2 == 0 {
                    // Raised merlon
                    pb.line_to(cx + 1.5, -45.0);
                    pb.line_to(nx - 1.5, -45.0);
                    pb.line_to(nx, -36.0);
                } else {
                    // Dip embrasure
                    pb.line_to(nx, -36.0);
                }
                cx = nx;
            }
            pb.line_to(w - 3.0, -38.0);
            pb.cubic_to(w, -26.0, w + 2.0, -8.0, w, 12.0);
            pb.cubic_to(w - 3.0, 22.0, 14.0, 23.0, 0.0, 23.0);
            pb.cubic_to(-14.0, 23.0, -w + 3.0, 22.0, -w, 12.0);
            pb.close();
        }
        GeneratorKind::Lab => {
            // Sleek conical Erlenmeyer alembic flask with flared lip (or curled horn at L2!)
            let curl = if g.level >= 2 { 9.0 + (phase * 0.9).sin() * 2.5 } else { 0.0 };
            let neck_w = 8.5;
            pb.move_to(-30.0, 12.0);
            pb.cubic_to(-32.0, -2.0, -14.0, -20.0, -neck_w, -35.0);
            pb.cubic_to(-neck_w, -46.0, -neck_w - 3.0 + curl * 0.4, -56.0, -neck_w - 4.0 + curl, -58.0);
            pb.cubic_to(-4.0 + curl, -64.0, 6.0 + curl, -64.0, neck_w + 4.0 + curl, -58.0);
            pb.cubic_to(neck_w + 3.0 + curl * 0.3, -55.0, neck_w, -46.0, neck_w, -35.0);
            pb.cubic_to(14.0, -20.0, 32.0, -2.0, 30.0, 12.0);
            pb.cubic_to(27.0, 21.0, 14.0, 23.0, 0.0, 23.0);
            pb.cubic_to(-14.0, 23.0, -27.0, 21.0, -30.0, 12.0);
            pb.close();
        }
        GeneratorKind::Boss => {
            // Massive 6-tentacle Sovereign Slime Overlord with crisp fanned crown
            let w = 36.0;
            pb.move_to(-w, 13.0);
            pb.cubic_to(-w - 4.0, -8.0, -w + 0.0, -23.0, -29.0, -30.0);
            let tent = 6usize;
            let step = 58.0 / tent as f32;
            for i in 0..tent {
                let x0 = -29.0 + i as f32 * step;
                let x1 = x0 + step;
                let xm = (x0 + x1) * 0.5;
                let norm = (i as f32 - 2.5) / 2.5;
                let sway = (phase * 1.05 + i as f32 * 0.9).sin() * 2.5 + norm * 4.0;
                let tip_y = -55.0 + (norm.abs() * 5.0);
                pb.cubic_to(x0 + 0.5, -36.0, xm - step * 0.25 + sway, tip_y, xm + sway, tip_y);
                pb.cubic_to(xm + step * 0.25 + sway, tip_y, x1 - 0.5, -36.0, x1, -30.0);
            }
            pb.cubic_to(w - 0.0, -23.0, w + 4.0, -8.0, w, 13.0);
            pb.cubic_to(w - 4.0, 25.0, 16.0, 26.0, 0.0, 26.0);
            pb.cubic_to(-16.0, 26.0, -w + 4.0, 25.0, -w, 13.0);
            pb.close();
        }
    }
    pb.finish().unwrap()
}

fn build_liquid_wave_path(x0: f32, x1: f32, y_top: f32, y_bot: f32, phase: f32, amp: f32) -> Path {
    let mut pb = PathBuilder::new();
    let steps = 20;
    pb.move_to(x0, y_bot);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = x0 + (x1 - x0) * t;
        let y = y_top + (x * 0.14 + phase).sin() * amp;
        pb.line_to(x, y);
    }
    pb.line_to(x1, y_bot);
    pb.close();
    pb.finish().unwrap()
}

fn build_wave_crest_path(x0: f32, x1: f32, y_top: f32, phase: f32, amp: f32) -> Path {
    let mut pb = PathBuilder::new();
    let steps = 20;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = x0 + (x1 - x0) * t;
        let y = y_top + (x * 0.14 + phase).sin() * amp;
        if i == 0 {
            pb.move_to(x, y);
        } else {
            pb.line_to(x, y);
        }
    }
    pb.finish().unwrap()
}

fn build_specular_crescent(kind: GeneratorKind) -> Option<Path> {
    let mut pb = PathBuilder::new();
    match kind {
        GeneratorKind::Lab => {
            pb.move_to(-18.0, -2.0);
            pb.cubic_to(-15.0, -16.0, -8.0, -28.0, -4.0, -34.0);
            pb.cubic_to(-7.0, -26.0, -10.0, -14.0, -12.0, -1.0);
            pb.close();
        }
        _ => {
            pb.move_to(-21.0, -4.0);
            pb.cubic_to(-22.0, -18.0, -13.0, -26.0, -4.0, -27.0);
            pb.cubic_to(-11.0, -22.0, -15.0, -14.0, -15.0, -3.0);
            pb.close();
        }
    }
    pb.finish()
}

fn draw_generator_ornaments(pm: &mut PixmapMut, g: &Generator, time: f32, xf: Transform) {
    let mut paint = Paint::default();
    paint.anti_alias = true;
    match g.kind {
        GeneratorKind::Barracks if g.level > 0 => {
            // Tier pips across bottom rim collar
            let n = g.level as usize;
            let start_x = -((n as f32 - 1.0) * 8.0) * 0.5;
            for i in 0..n {
                let px = start_x + i as f32 * 8.0;
                paint.set_color_rgba8(255, 240, 120, 230);
                if let Some(c) = circle_path(px, 18.0, 2.5) {
                    pm.fill_path(&c, &paint, FillRule::Winding, xf, None);
                }
                paint.set_color_rgba8(12, 22, 30, 230);
                if let Some(c) = circle_path(px, 18.0, 2.5) {
                    pm.stroke_path(
                        &c,
                        &paint,
                        &Stroke {
                            width: 1.0,
                            ..Default::default()
                        },
                        xf,
                        None,
                    );
                }
            }
        }
        GeneratorKind::Fort => {
            // Armored visor collar + tier pips
            if g.level >= 2 {
                paint.set_color_rgba8(16, 26, 36, 155);
                if let Some(r) = rounded_rect_path(-23.0, -32.0, 46.0, 6.0, 3.0) {
                    pm.fill_path(&r, &paint, FillRule::Winding, xf, None);
                }
            }
            for i in 0..(g.level as usize) {
                let px = -((g.level as f32 - 1.0) * 8.0) * 0.5 + i as f32 * 8.0;
                paint.set_color_rgba8(160, 235, 255, 225);
                if let Some(c) = circle_path(px, 18.0, 2.4) {
                    pm.fill_path(&c, &paint, FillRule::Winding, xf, None);
                }
            }
        }
        GeneratorKind::Lab => {
            // Goggle band + side condenser coils on L1+ + weapon charge arc!
            paint.set_color_rgba8(18, 24, 30, 240);
            if let Some(r) = rounded_rect_path(-13.0, -29.0, 26.0, 6.0, 3.0) {
                pm.fill_path(&r, &paint, FillRule::Winding, xf, None);
            }
            if g.level >= 1 {
                // Dark-outlined glowing glass side condenser loops matching cel style
                let mut pb = PathBuilder::new();
                pb.move_to(-15.0, -16.0);
                pb.cubic_to(-26.0, -18.0, -28.0, -2.0, -23.0, 3.0);
                pb.move_to(15.0, -16.0);
                pb.cubic_to(26.0, -18.0, 28.0, -2.0, 23.0, 3.0);
                if let Some(p) = pb.finish() {
                    paint.set_color_rgba8(11, 20, 29, 235);
                    pm.stroke_path(
                        &p,
                        &paint,
                        &Stroke {
                            width: 5.5,
                            line_cap: LineCap::Round,
                            ..Default::default()
                        },
                        xf,
                        None,
                    );
                    paint.set_color_rgba8(110, 240, 190, 220);
                    pm.stroke_path(
                        &p,
                        &paint,
                        &Stroke {
                            width: 2.5,
                            line_cap: LineCap::Round,
                            ..Default::default()
                        },
                        xf,
                        None,
                    );
                }
            }
            // Active weapon charge progress arc around collar
            if let Some((w, elapsed, total)) = g.lab_charge {
                let frac = (elapsed / total).clamp(0.0, 1.0);
                let c = match w {
                    LabWeapon::Freeze => [110, 238, 255],
                    LabWeapon::Infect => [170, 255, 80],
                    LabWeapon::Capture => [255, 210, 75],
                };
                draw_arc(pm, 0.0, -6.0, 35.0, -PI * 0.5, -PI * 0.5 + frac * TAU, c, 3.5, xf);
            } else if let Some(w) = g.lab_ready {
                let pulse = (time * 6.0).sin() * 0.5 + 0.5;
                let c = match w {
                    LabWeapon::Freeze => [120, 245, 255],
                    LabWeapon::Infect => [180, 255, 95],
                    LabWeapon::Capture => [255, 224, 90],
                };
                draw_arc(
                    pm,
                    0.0,
                    -6.0,
                    36.0 + pulse * 2.5,
                    0.0,
                    TAU,
                    c,
                    2.6,
                    xf,
                );
            }
        }
        GeneratorKind::Boss => {
            // Golden Sovereign Crown floating cleanly over brow
            let mut pb = PathBuilder::new();
            pb.move_to(-16.0, -34.0);
            pb.line_to(-19.0, -48.0);
            pb.line_to(-8.0, -40.0);
            pb.line_to(0.0, -52.0);
            pb.line_to(8.0, -40.0);
            pb.line_to(19.0, -48.0);
            pb.line_to(16.0, -34.0);
            pb.close();
            if let Some(crown) = pb.finish() {
                paint.shader = LinearGradient::new(
                    Point::from_xy(0.0, -52.0),
                    Point::from_xy(0.0, -34.0),
                    vec![
                        GradientStop::new(0.0, Color::from_rgba8(255, 238, 110, 255)),
                        GradientStop::new(1.0, Color::from_rgba8(210, 130, 18, 255)),
                    ],
                    SpreadMode::Pad,
                    Transform::identity(),
                )
                .unwrap();
                pm.fill_path(&crown, &paint, FillRule::Winding, xf, None);
                paint.shader = tiny_skia::Shader::SolidColor(Color::from_rgba8(22, 16, 8, 245));
                pm.stroke_path(
                    &crown,
                    &paint,
                    &Stroke {
                        width: 2.0,
                        line_join: LineJoin::Round,
                        ..Default::default()
                    },
                    xf,
                    None,
                );
            }
        }
        _ => {}
    }
}

fn draw_generator_eyes(pm: &mut PixmapMut, g: &Generator, sim: &SimState, xf: Transform) {
    let mut paint = Paint::default();
    paint.anti_alias = true;

    let look_dx = ((sim.pointer_x - g.x) / 220.0).clamp(-1.0, 1.0) * 1.8;
    let look_dy = ((sim.pointer_y - g.y) / 220.0).clamp(-1.0, 1.0) * 1.5;

    let is_angry_black = g.faction == Faction::Black;

    match g.kind {
        GeneratorKind::Fort => {
            // Single Cyclops Sentinel eye tracking hostile aim_angle
            let ex = 0.0;
            let ey = -14.0;
            draw_single_eye(
                pm,
                ex,
                ey,
                7.2,
                g.aim_angle.cos() * 2.2,
                g.aim_angle.sin() * 2.0,
                g.frozen,
                g.infected,
                is_angry_black,
                xf,
            );
        }
        GeneratorKind::Lab => {
            // Single goggle-lens eye
            let ex = 0.0;
            let ey = -26.0;
            paint.set_color_rgba8(14, 22, 30, 255);
            if let Some(ring) = circle_path(ex, ey, 8.6) {
                pm.fill_path(&ring, &paint, FillRule::Winding, xf, None);
            }
            draw_single_eye(
                pm,
                ex,
                ey,
                6.2,
                look_dx,
                look_dy,
                g.frozen,
                g.infected,
                is_angry_black,
                xf,
            );
        }
        GeneratorKind::Boss => {
            // Wide fierce Boss eyes
            draw_single_eye(pm, -10.5, -14.0, 6.8, look_dx, look_dy, g.frozen, g.infected, true, xf);
            draw_single_eye(pm, 10.5, -14.0, 6.8, look_dx, look_dy, g.frozen, g.infected, true, xf);
        }
        GeneratorKind::House | GeneratorKind::Barracks => {
            // Twin cute/determined eyes
            draw_single_eye(
                pm,
                -7.0,
                -11.0,
                5.4,
                look_dx,
                look_dy,
                g.frozen,
                g.infected,
                is_angry_black,
                xf,
            );
            draw_single_eye(
                pm,
                7.0,
                -11.0,
                5.4,
                look_dx,
                look_dy,
                g.frozen,
                g.infected,
                is_angry_black,
                xf,
            );
        }
    }
}

fn draw_single_eye(
    pm: &mut PixmapMut,
    x: f32,
    y: f32,
    r: f32,
    px: f32,
    py: f32,
    frozen: bool,
    infected: bool,
    crimson_pupil: bool,
    xf: Transform,
) {
    let mut paint = Paint::default();
    paint.anti_alias = true;

    // Sclera
    paint.set_color_rgba8(248, 252, 255, 250);
    if let Some(c) = circle_path(x, y, r) {
        pm.fill_path(&c, &paint, FillRule::Winding, xf, None);
        paint.set_color_rgba8(14, 22, 30, 235);
        pm.stroke_path(
            &c,
            &paint,
            &Stroke {
                width: 1.4,
                ..Default::default()
            },
            xf,
            None,
        );
    }

    if frozen {
        // Sleepy frosted half-lid line
        paint.set_color_rgba8(40, 100, 130, 230);
        let mut pb = PathBuilder::new();
        pb.move_to(x - r * 0.75, y);
        pb.line_to(x + r * 0.75, y);
        if let Some(p) = pb.finish() {
            pm.stroke_path(
                &p,
                &paint,
                &Stroke {
                    width: 2.0,
                    line_cap: LineCap::Round,
                    ..Default::default()
                },
                xf,
                None,
            );
        }
        return;
    }

    // Pupil
    if crimson_pupil {
        paint.set_color_rgba8(245, 58, 68, 255);
    } else if infected {
        paint.set_color_rgba8(120, 210, 40, 255);
    } else {
        paint.set_color_rgba8(16, 24, 34, 255);
    }
    if let Some(p) = circle_path(x + px, y + py, r * 0.45) {
        pm.fill_path(&p, &paint, FillRule::Winding, xf, None);
    }
    // Glossy specular catchlight
    paint.set_color_rgba8(255, 255, 255, 240);
    if let Some(sp) = circle_path(x + px - r * 0.16, y + py - r * 0.18, r * 0.19) {
        pm.fill_path(&sp, &paint, FillRule::Winding, xf, None);
    }
}

fn draw_frozen_shell(pm: &mut PixmapMut, body: &Path, phase: f32, xf: Transform) {
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.shader = LinearGradient::new(
        Point::from_xy(-25.0, -50.0),
        Point::from_xy(25.0, 22.0),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(210, 250, 255, 135)),
            GradientStop::new(0.5, Color::from_rgba8(120, 224, 250, 110)),
            GradientStop::new(1.0, Color::from_rgba8(72, 165, 210, 145)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap();
    pm.fill_path(body, &paint, FillRule::Winding, xf, None);

    // Jagged ice rim + crystal shards
    paint.shader = tiny_skia::Shader::SolidColor(Color::from_rgba8(205, 248, 255, 230));
    pm.stroke_path(
        body,
        &paint,
        &Stroke {
            width: 3.0,
            line_join: LineJoin::Miter,
            ..Default::default()
        },
        xf,
        None,
    );

    let spark_a = ((phase * 2.0).sin() * 0.35 + 0.65) * 230.0;
    paint.shader = tiny_skia::Shader::SolidColor(Color::from_rgba8(230, 252, 255, spark_a as u8));
    for (sx, sy) in [(-24.0, -24.0), (22.0, -18.0), (0.0, -42.0)] {
        let mut pb = PathBuilder::new();
        pb.move_to(sx, sy - 6.0);
        pb.line_to(sx + 4.0, sy);
        pb.line_to(sx, sy + 6.0);
        pb.line_to(sx - 4.0, sy);
        pb.close();
        if let Some(d) = pb.finish() {
            pm.fill_path(&d, &paint, FillRule::Winding, xf, None);
        }
    }
}

fn draw_infected_spores(pm: &mut PixmapMut, phase: f32, xf: Transform) {
    let mut paint = Paint::default();
    paint.anti_alias = true;
    for i in 0..5 {
        let a = phase * 0.9 + (i as f32) * 1.25;
        let r = 24.0 + (i % 2) as f32 * 8.0;
        let sx = a.cos() * r;
        let sy = -10.0 + a.sin() * (r * 0.72);
        let sr = 3.2 + (phase * 1.7 + i as f32).sin().abs() * 2.0;
        paint.set_color_rgba8(178, 255, 70, 185);
        if let Some(c) = circle_path(sx, sy, sr) {
            pm.fill_path(&c, &paint, FillRule::Winding, xf, None);
        }
        paint.set_color_rgba8(95, 32, 130, 190);
        if let Some(c) = circle_path(sx, sy, sr) {
            pm.stroke_path(
                &c,
                &paint,
                &Stroke {
                    width: 1.2,
                    ..Default::default()
                },
                xf,
                None,
            );
        }
    }
}

fn draw_pedestal(pm: &mut PixmapMut, g: &Generator, theme: VatTheme, xf: Transform) {
    let scale = g.swell_scale().min(1.32);
    let p_xf = xf.pre_translate(g.x, g.y + 18.0 * scale).pre_scale(scale, scale);

    let mut paint = Paint::default();
    paint.anti_alias = true;

    // Soft cast shadow
    paint.set_color_rgba8(7, 15, 22, 110);
    if let Some(sh) = ellipse_path(0.0, 16.0, 41.0, 16.0) {
        pm.fill_path(&sh, &paint, FillRule::Winding, p_xf, None);
    }

    // Subtle faction aura glow when owned
    if !g.faction.is_neutral() {
        let (c, _, _) = g.faction.palette();
        paint.set_color_rgba8(c[0], c[1], c[2], 56);
        if let Some(aura) = ellipse_path(0.0, 5.0, 40.0, 15.0) {
            pm.fill_path(&aura, &paint, FillRule::Winding, p_xf, None);
        }
    }

    // Conical bio-dish colors harmonized with current VatTheme
    let (rim_hi, body_mid, body_dark) = match theme {
        VatTheme::BioSlate => ([94, 152, 168], [46, 86, 100], [22, 46, 56]),
        VatTheme::EmeraldMutagen => ([90, 172, 128], [38, 96, 68], [18, 52, 36]),
        VatTheme::AmberCatalyst => ([178, 136, 86], [104, 72, 42], [54, 34, 20]),
        VatTheme::VioletPlasma => ([146, 108, 178], [76, 50, 108], [38, 24, 58]),
        VatTheme::CrimsonSurge => ([168, 94, 112], [96, 42, 56], [48, 20, 28]),
    };

    // Funnel stem base
    let mut pb = PathBuilder::new();
    pb.move_to(-34.0, 2.0);
    pb.cubic_to(-31.0, 16.0, -18.0, 24.0, 0.0, 24.0);
    pb.cubic_to(18.0, 24.0, 31.0, 16.0, 34.0, 2.0);
    pb.close();
    if let Some(funnel) = pb.finish() {
        paint.shader = LinearGradient::new(
            Point::from_xy(-30.0, 0.0),
            Point::from_xy(30.0, 24.0),
            vec![
                GradientStop::new(0.0, Color::from_rgba8(body_mid[0], body_mid[1], body_mid[2], 255)),
                GradientStop::new(1.0, Color::from_rgba8(body_dark[0], body_dark[1], body_dark[2], 255)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap();
        pm.fill_path(&funnel, &paint, FillRule::Winding, p_xf, None);
        paint.shader = tiny_skia::Shader::SolidColor(Color::from_rgba8(11, 20, 28, 240));
        pm.stroke_path(
            &funnel,
            &paint,
            &Stroke {
                width: 2.0,
                ..Default::default()
            },
            p_xf,
            None,
        );
    }

    // Top elliptical bio-dish rim
    if let Some(rim) = ellipse_path(0.0, 2.0, 35.0, 12.0) {
        paint.shader = LinearGradient::new(
            Point::from_xy(0.0, -10.0),
            Point::from_xy(0.0, 14.0),
            vec![
                GradientStop::new(0.0, Color::from_rgba8(rim_hi[0], rim_hi[1], rim_hi[2], 255)),
                GradientStop::new(1.0, Color::from_rgba8(body_mid[0], body_mid[1], body_mid[2], 255)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap();
        pm.fill_path(&rim, &paint, FillRule::Winding, p_xf, None);
        paint.shader = tiny_skia::Shader::SolidColor(Color::from_rgba8(11, 20, 28, 240));
        pm.stroke_path(
            &rim,
            &paint,
            &Stroke {
                width: 2.0,
                ..Default::default()
            },
            p_xf,
            None,
        );
    }
}

fn draw_slime_wall(
    pm: &mut PixmapMut,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    thickness: f32,
    xf: Transform,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(x1, y1);
    pb.line_to(x2, y2);
    let Some(line) = pb.finish() else {
        return;
    };

    let mut paint = Paint::default();
    paint.anti_alias = true;

    // Outer shadow / dark outline
    paint.set_color_rgba8(8, 12, 16, 235);
    pm.stroke_path(
        &line,
        &paint,
        &Stroke {
            width: thickness + 6.0,
            line_cap: LineCap::Round,
            ..Default::default()
        },
        xf,
        None,
    );
    // Dark viscous tar/slime core
    paint.set_color_rgba8(28, 42, 52, 250);
    pm.stroke_path(
        &line,
        &paint,
        &Stroke {
            width: thickness,
            line_cap: LineCap::Round,
            ..Default::default()
        },
        xf,
        None,
    );
    // Glossy edge highlight
    paint.set_color_rgba8(115, 185, 205, 110);
    pm.stroke_path(
        &line,
        &paint,
        &Stroke {
            width: 3.0,
            line_cap: LineCap::Round,
            ..Default::default()
        },
        xf.pre_translate(-2.0, 0.0),
        None,
    );
    // Rounded viscous end bulbs
    for (bx, by) in [(x1, y1), (x2, y2)] {
        paint.set_color_rgba8(8, 12, 16, 240);
        if let Some(c) = circle_path(bx, by, thickness * 0.68) {
            pm.fill_path(&c, &paint, FillRule::Winding, xf, None);
        }
        paint.set_color_rgba8(32, 48, 60, 250);
        if let Some(c) = circle_path(bx, by, thickness * 0.52) {
            pm.fill_path(&c, &paint, FillRule::Winding, xf, None);
        }
        paint.set_color_rgba8(150, 220, 235, 130);
        if let Some(c) = circle_path(bx - 2.0, by - 2.5, thickness * 0.18) {
            pm.fill_path(&c, &paint, FillRule::Winding, xf, None);
        }
    }
}

fn draw_selection_ring(pm: &mut PixmapMut, g: &Generator, time: f32, xf: Transform) {
    let r = 46.4 * g.swell_scale().min(1.2);
    let mut paint = Paint::default();
    paint.anti_alias = true;

    // Soft bright halo
    paint.set_color_rgba8(100, 232, 255, 70);
    if let Some(c) = circle_path(g.x, g.y, r + 4.0) {
        pm.stroke_path(
            &c,
            &paint,
            &Stroke {
                width: 6.0,
                ..Default::default()
            },
            xf,
            None,
        );
    }

    // Rotating crisp dashed selection ring
    paint.set_color_rgba8(190, 250, 255, 240);
    if let Some(c) = circle_path(g.x, g.y, r) {
        let dash = StrokeDash::new(vec![14.0, 8.0], (time * 32.0) % 22.0);
        pm.stroke_path(
            &c,
            &paint,
            &Stroke {
                width: 2.6,
                line_cap: LineCap::Round,
                dash,
                ..Default::default()
            },
            xf,
            None,
        );
    }
}

fn draw_fort_range(pm: &mut PixmapMut, g: &Generator, radius: f32, xf: Transform) {
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.set_color_rgba8(220, 246, 255, 75);
    if let Some(c) = circle_path(g.x, g.y, radius) {
        pm.stroke_path(
            &c,
            &paint,
            &Stroke {
                width: 1.5,
                dash: StrokeDash::new(vec![6.0, 8.0], 0.0),
                ..Default::default()
            },
            xf,
            None,
        );
    }
}

fn draw_aim_line(
    pm: &mut PixmapMut,
    src: &Generator,
    px: f32,
    py: f32,
    hovered: Option<usize>,
    xf: Transform,
) {
    if hovered == Some(src.id) {
        return;
    }
    let dx = px - src.x;
    let dy = py - src.y;
    let d = (dx * dx + dy * dy).sqrt();
    if d < 28.0 {
        return;
    }
    let mut pb = PathBuilder::new();
    pb.move_to(src.x + (dx / d) * 34.0, src.y + (dy / d) * 34.0);
    pb.line_to(px, py);
    let Some(line) = pb.finish() else {
        return;
    };
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.set_color_rgba8(140, 238, 255, 165);
    pm.stroke_path(
        &line,
        &paint,
        &Stroke {
            width: 3.0,
            line_cap: LineCap::Round,
            dash: StrokeDash::new(vec![10.0, 8.0], 0.0),
            ..Default::default()
        },
        xf,
        None,
    );
}

fn draw_weapon_aim(
    pm: &mut PixmapMut,
    lab: &Generator,
    w: LabWeapon,
    px: f32,
    py: f32,
    time: f32,
    xf: Transform,
) {
    let col = match w {
        LabWeapon::Freeze => [120, 245, 255],
        LabWeapon::Infect => [180, 255, 95],
        LabWeapon::Capture => [255, 220, 90],
    };
    let mut pb = PathBuilder::new();
    pb.move_to(lab.x, lab.y);
    pb.line_to(px, py);
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.set_color_rgba8(col[0], col[1], col[2], 210);
    if let Some(p) = pb.finish() {
        pm.stroke_path(
            &p,
            &paint,
            &Stroke {
                width: 2.5,
                dash: StrokeDash::new(vec![8.0, 6.0], (time * 40.0) % 14.0),
                ..Default::default()
            },
            xf,
            None,
        );
    }
    if let Some(reticle) = circle_path(px, py, 24.0 + (time * 6.0).sin() * 3.0) {
        pm.stroke_path(
            &reticle,
            &paint,
            &Stroke {
                width: 2.5,
                ..Default::default()
            },
            xf,
            None,
        );
    }
}

fn draw_packet(pm: &mut PixmapMut, p: &slime_core::Packet, xf: Transform) {
    let r = p.radius();
    let angle = p.vy.atan2(p.vx);
    let pxform = xf
        .pre_translate(p.x, p.y)
        .pre_rotate(angle.to_degrees());

    let (core, hi, shade) = p.faction.palette();
    let mut paint = Paint::default();
    paint.anti_alias = true;

    // Soft motion droplet tail behind packet
    paint.set_color_rgba8(core[0], core[1], core[2], 115);
    if let Some(tail) = circle_path(-r * 1.15, (p.phase).sin() * 1.8, r * 0.48) {
        pm.fill_path(&tail, &paint, FillRule::Winding, pxform, None);
    }

    // Streamlined teardrop slime blob
    let mut pb = PathBuilder::new();
    let stretch = 1.24 + (p.phase).sin() * 0.08;
    let rx = r * stretch;
    let ry = r * (2.0 - stretch * 0.9);
    pb.move_to(-rx * 1.15, 0.0);
    pb.cubic_to(-rx * 0.6, -ry * 1.05, rx * 0.4, -ry, rx, 0.0);
    pb.cubic_to(rx * 0.4, ry, -rx * 0.6, ry * 1.05, -rx * 1.15, 0.0);
    pb.close();

    if let Some(blob) = pb.finish() {
        paint.shader = RadialGradient::new(
            Point::from_xy(rx * 0.2, -ry * 0.3),
            0.0,
            Point::from_xy(0.0, 0.0),
            rx * 1.2,
            vec![
                GradientStop::new(0.0, Color::from_rgba8(hi[0], hi[1], hi[2], 255)),
                GradientStop::new(0.55, Color::from_rgba8(core[0], core[1], core[2], 255)),
                GradientStop::new(1.0, Color::from_rgba8(shade[0], shade[1], shade[2], 255)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap();
        pm.fill_path(&blob, &paint, FillRule::Winding, pxform, None);
        paint.shader = tiny_skia::Shader::SolidColor(Color::from_rgba8(11, 20, 29, 240));
        pm.stroke_path(
            &blob,
            &paint,
            &Stroke {
                width: 2.0,
                ..Default::default()
            },
            pxform,
            None,
        );
    }

    // Tiny glossy specular dot
    paint.shader = tiny_skia::Shader::SolidColor(Color::from_rgba8(255, 255, 255, 195));
    if let Some(sp) = circle_path(rx * 0.2, -ry * 0.35, r * 0.24) {
        pm.fill_path(&sp, &paint, FillRule::Winding, pxform, None);
    }
}

fn draw_turret_bolt(pm: &mut PixmapMut, b: &slime_core::TurretBolt, xf: Transform) {
    let (core, hi, _) = b.faction.palette();
    let mut paint = Paint::default();
    paint.anti_alias = true;

    paint.set_color_rgba8(core[0], core[1], core[2], 140);
    if let Some(glow) = circle_path(b.x, b.y, 10.5) {
        pm.fill_path(&glow, &paint, FillRule::Winding, xf, None);
    }
    paint.set_color_rgba8(hi[0], hi[1], hi[2], 255);
    if let Some(core_c) = circle_path(b.x, b.y, 5.5) {
        pm.fill_path(&core_c, &paint, FillRule::Winding, xf, None);
    }
    paint.set_color_rgba8(255, 255, 255, 240);
    if let Some(dot) = circle_path(b.x, b.y, 2.5) {
        pm.fill_path(&dot, &paint, FillRule::Winding, xf, None);
    }
}

fn draw_splash(pm: &mut PixmapMut, s: &slime_core::SplashEffect, xf: Transform) {
    let p = (s.t / s.duration).clamp(0.0, 1.0);
    let r = 16.0 + (s.max_radius - 16.0) * p;
    let alpha = ((1.0 - p) * 220.0) as u8;
    let (core, hi, _) = s.faction.palette();
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.set_color_rgba8(hi[0], hi[1], hi[2], alpha);
    if let Some(ring) = circle_path(s.x, s.y, r) {
        pm.stroke_path(
            &ring,
            &paint,
            &Stroke {
                width: 4.5 * (1.0 - p) + 1.0,
                ..Default::default()
            },
            xf,
            None,
        );
    }
    paint.set_color_rgba8(core[0], core[1], core[2], alpha);
    for i in 0..6 {
        let a = (i as f32) * (TAU / 6.0) + p * 0.4;
        let dx = a.cos() * (r * 0.92);
        let dy = a.sin() * (r * 0.92);
        if let Some(d) = circle_path(s.x + dx, s.y + dy, 4.0 * (1.0 - p) + 1.0) {
            pm.fill_path(&d, &paint, FillRule::Winding, xf, None);
        }
    }
}

fn draw_arc(
    pm: &mut PixmapMut,
    cx: f32,
    cy: f32,
    r: f32,
    start_a: f32,
    end_a: f32,
    rgb: [u8; 3],
    width: f32,
    xf: Transform,
) {
    let steps = 28;
    let mut pb = PathBuilder::new();
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = start_a + (end_a - start_a) * t;
        let x = cx + a.cos() * r;
        let y = cy + a.sin() * r;
        if i == 0 {
            pb.move_to(x, y);
        } else {
            pb.line_to(x, y);
        }
    }
    if let Some(p) = pb.finish() {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.set_color_rgba8(rgb[0], rgb[1], rgb[2], 240);
        pm.stroke_path(
            &p,
            &paint,
            &Stroke {
                width,
                line_cap: LineCap::Round,
                ..Default::default()
            },
            xf,
            None,
        );
    }
}

fn circle_path(cx: f32, cy: f32, r: f32) -> Option<Path> {
    PathBuilder::from_circle(cx, cy, r)
}

fn ellipse_path(cx: f32, cy: f32, rx: f32, ry: f32) -> Option<Path> {
    let k = 0.5522848;
    let ox = rx * k;
    let oy = ry * k;
    let mut pb = PathBuilder::new();
    pb.move_to(cx - rx, cy);
    pb.cubic_to(cx - rx, cy - oy, cx - ox, cy - ry, cx, cy - ry);
    pb.cubic_to(cx + ox, cy - ry, cx + rx, cy - oy, cx + rx, cy);
    pb.cubic_to(cx + rx, cy + oy, cx + ox, cy + ry, cx, cy + ry);
    pb.cubic_to(cx - ox, cy + ry, cx - rx, cy + oy, cx - rx, cy);
    pb.close();
    pb.finish()
}

fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.5522848;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}
