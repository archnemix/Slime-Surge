mod assets;
mod canvas2d;
mod creatures;
mod effects;
mod hud;

use std::collections::HashMap;

use fontdue::{Font, FontSettings};
use slime_core::{
    Faction, Generator, GeneratorKind, LabWeapon, SimState, StageMode, CANVAS_H,
};

use assets::{
    pick_unit_spec, BakeKey, CachedGlyph, SpriteRgba, UnitSprites, FONT_TTF, H_USIZE, SPR_BOSS_MASK,
    SPR_BOSS_SHELL, SPR_FORT_MASKS, SPR_FORT_SHELLS, SPR_LAB_MASKS, SPR_LAB_SHELLS, SPR_PEDESTAL,
    SPR_POD_MASK, SPR_POD_SHELL, SPR_SPAWNER_MASKS, SPR_SPAWNER_SHELLS, W_USIZE,
};
use canvas2d::{
    fill_circle_aa, fill_ellipse_glow, fill_ellipse_shadow, fill_rounded_rect_aa,
    generate_jelly_backdrop, make_bolt_stamp, make_bubble_stamp, make_slime_stamp, stroke_arc_aa,
    stroke_circle_aa, stroke_circle_dashed_aa, stroke_rounded_rect_aa,
};
use creatures::{
    bake_slime_barrier, blit_pedestal_tinted, composite_jelly_creature,
    composite_jelly_creature_scaled, draw_boss_pirate_crest, draw_creature_eyes, draw_hat,
};
use hud::fmt_rate;

pub use hud::render_level_thumb;

pub struct Renderer {
    pub(crate) bg_baked: Vec<u8>,
    pub(crate) bake_key: Option<BakeKey>,

    pub(crate) pedestal: SpriteRgba,
    pub(crate) pod: UnitSprites,
    pub(crate) spawners: [UnitSprites; 5],
    pub(crate) forts: [UnitSprites; 5],
    pub(crate) labs: [UnitSprites; 3],
    pub(crate) boss: UnitSprites,

    pub(crate) packet_stamps: [[SpriteRgba; 4]; 6],
    pub(crate) bolt_stamps: [SpriteRgba; 6],
    pub(crate) bubble_stamps: [SpriteRgba; 3],
    pub(crate) ambient_bubble: SpriteRgba,

    pub(crate) font: Font,
    pub(crate) glyphs: HashMap<(char, u16), CachedGlyph>,
    pub(crate) wave_scratch: Vec<f32>,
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

        let packet_stamps = [0, 1, 2, 3, 4, 5].map(|fi| {
            let fac = Faction::from_u32(fi);
            [
                make_slime_stamp(38, fac),
                make_slime_stamp(46, fac),
                make_slime_stamp(54, fac),
                make_slime_stamp(64, fac),
            ]
        });
        let bolt_stamps =
            [0, 1, 2, 3, 4, 5].map(|fi| make_bolt_stamp(24, Faction::from_u32(fi)));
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
        pick_unit_spec(
            &self.pod,
            &self.spawners,
            &self.forts,
            &self.labs,
            &self.boss,
            g,
        )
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

        if sim.mode == StageMode::InteractiveArena {
            stroke_circle_dashed_aa(
                &mut self.bg_baked,
                512.0,
                320.0,
                210.0,
                1.4,
                [255, 255, 255, 20],
                42,
                0.0,
            );
            stroke_circle_dashed_aa(
                &mut self.bg_baked,
                512.0,
                320.0,
                330.0,
                1.2,
                [255, 255, 255, 16],
                56,
                0.3,
            );
        }

        for w in &sim.walls {
            bake_slime_barrier(&mut self.bg_baked, w);
        }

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
            blit_pedestal_tinted(
                &mut self.bg_baked,
                &self.pedestal,
                ped_x,
                ped_y,
                pw,
                ph,
                sim.theme,
            );
        }
    }

    pub fn render_into(&mut self, sim: &SimState, out_rgba: &mut [u8]) {
        let expected = W_USIZE * (CANVAS_H as usize) * 4;
        assert!(out_rgba.len() >= expected);
        let dst = &mut out_rgba[..expected];

        self.ensure_baked_bg(sim);
        dst.copy_from_slice(&self.bg_baked);

        self.draw_ambient_bubbles(dst, sim);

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

        self.draw_fort_ranges_and_selection(dst, sim, is_single_zoom);

        let show_all_stat_pills = sim.mode == StageMode::GeneratorFillLab;
        let gaze_target = if sim.mode == StageMode::InteractiveArena {
            Some((sim.pointer_x, sim.pointer_y))
        } else {
            None
        };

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
            let is_focused =
                sim.hovered_id == Some(g.id) || sim.selected_ids.contains(&g.id);
            self.draw_generator(
                dst,
                g,
                g.scale * zoom_scale,
                is_single_zoom,
                show_all_stat_pills,
                sim.hat_id,
                eff_prod,
                sim.time,
                is_focused,
                boosts,
                gaze_target,
            );
        }

        self.draw_bonus_spotlight_and_orb(dst, sim);
        self.draw_combat_effects(dst, sim, is_single_zoom, zoom_scale);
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
        gaze_target: Option<(f32, f32)>,
    ) {
        let boosted_glow = boosts.0 || boosts.1 || boosts.2;
        let (sq_x, sq_y) = g.squash_xy();
        let swell = g.swell_scale() / g.scale.max(0.01);

        // Living Jelly breathing wobble, hover focus eagerness, and subtle float over pedestal
        let breath = if g.frozen {
            0.0
        } else {
            (time * 2.5 + g.phase).sin() * 0.022
        };
        let bob_y = if g.frozen || is_single_zoom {
            0.0
        } else {
            (time * 2.1 + g.phase).sin() * 1.4
        };
        let focus_swell = if is_focused { 1.032 } else { 1.0 };

        let scale_x =
            scale * sq_x * ((swell - 1.0) * 0.45 + 1.0) * (1.0 + breath) * focus_swell;
        let scale_y =
            scale * sq_y * ((swell - 1.0) * 0.45 + 1.0) * (1.0 - breath * 0.85) * focus_swell;
        let draw_y = g.y + bob_y;

        let spec = pick_unit_spec(
            &self.pod,
            &self.spawners,
            &self.forts,
            &self.labs,
            &self.boss,
            g,
        );
        let ox = (g.x - (spec.anchor_x as f32) * scale_x).round() as i32;
        let oy = (draw_y - (spec.anchor_y as f32) * scale_y).round() as i32;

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
                let by = draw_y + 10.0 * scale_y - t * 28.0 * scale_y;
                let alpha = ((1.0 - t) * 155.0) as u8;
                fill_circle_aa(
                    dst,
                    bx,
                    by,
                    (1.8 + (k % 2) as f32 * 0.8) * scale_x,
                    [255, 255, 255, alpha],
                );
            }
        }

        draw_creature_eyes(
            dst,
            g,
            draw_y,
            scale_x,
            scale_y,
            time,
            is_focused,
            gaze_target,
        );
        if g.kind == GeneratorKind::Boss
            && matches!(g.faction, Faction::Red | Faction::Black)
            && !g.frozen
        {
            draw_boss_pirate_crest(
                dst,
                g.x,
                draw_y + spec.hat_dy * scale_y,
                scale_x,
                g.faction,
            );
        }

        if hat_id > 0 && g.faction == Faction::Blue && !g.frozen {
            draw_hat(dst, g.x, draw_y + spec.hat_dy * scale_y, scale_x, hat_id);
        }

        if g.kind == GeneratorKind::Fort && g.crystal_glow > 0.01 {
            let cy = draw_y - 26.0 * scale_y;
            let a = (g.crystal_glow * 220.0) as u8;
            let c = g.faction.palette().1;
            fill_circle_aa(
                dst,
                g.x,
                cy,
                14.0 * g.crystal_glow * scale_x,
                [c[0], c[1], c[2], a / 2],
            );
            fill_circle_aa(
                dst,
                g.x,
                cy,
                6.0 * g.crystal_glow * scale_x,
                [255, 255, 255, a],
            );
        }

        if g.morph_timer > 0.0 && g.morph_total > 0.0 {
            let p = 1.0 - (g.morph_timer / g.morph_total);
            let r = (20.0 + 38.0 * p) * scale_x;
            let a = ((1.0 - p) * 240.0) as u8;
            stroke_circle_aa(dst, g.x, g.y, r, 3.2, [255, 224, 96, a]);
        }

        if let Some(w) = g.active_lab_weapon() {
            let wc = w.fume_rgb();
            let bx = g.x + 22.0 * scale_x;
            let by = draw_y - 16.0 * scale_y;
            fill_circle_aa(dst, bx, by, 7.0, [20, 28, 36, 235]);
            fill_circle_aa(dst, bx, by, 4.8, [wc[0], wc[1], wc[2], 250]);
            if let Some((_, el, tot)) = g.lab_charge {
                let frac = (el / tot).clamp(0.0, 1.0);
                stroke_arc_aa(dst, bx, by, 9.2, frac, [wc[0], wc[1], wc[2], 245]);
            }
        }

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

        let belly_y = draw_y + spec.belly_dy * scale_y;
        let num_txt = g.units.to_string();
        let num_sz = if g.kind == GeneratorKind::Boss {
            22
        } else if g.units >= 100 {
            15
        } else {
            17
        };
        self.draw_text_outlined(
            dst,
            &num_txt,
            g.x,
            belly_y + (num_sz as f32) * 0.36,
            num_sz,
            [255, 255, 255, 255],
        );

        let ped_lip_y = g.y + (spec.ped_dy as f32 + 23.0) * scale;
        if g.kind.max_level() > 0 && g.level > 0 {
            let pip_y = if show_stat_pill || is_focused {
                ped_lip_y + 11.0
            } else {
                g.y + (spec.ped_dy as f32 + 19.0) * scale
            };
            let n_pips = g.level as usize;
            let spacing = 8.0 * scale.min(1.2);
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
            } else if g.kind == GeneratorKind::Barracks
                || g.kind == GeneratorKind::Boss
                || g.kind == GeneratorKind::House
            {
                if eff_prod >= 1.6 {
                    [130, 245, 165, 255]
                } else {
                    [215, 240, 255, 245]
                }
            } else {
                [255, 224, 130, 245]
            };
            stroke_rounded_rect_aa(
                dst,
                px0,
                py0,
                pill_w,
                pill_h,
                5,
                [badge_col[0], badge_col[1], badge_col[2], 130],
            );
            self.draw_text_centered(dst, &info_str, g.x, ped_lip_y + 3.5, 10, badge_col, false);
        }

        if let Some(lbl) = g.label {
            let lbl_y = if is_single_zoom {
                g.y + 108.0
            } else {
                ped_lip_y + 29.0
            };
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
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}
