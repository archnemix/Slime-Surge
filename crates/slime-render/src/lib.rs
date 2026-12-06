mod assets;
mod canvas2d;
mod creatures;
mod effects;
mod hud;

use std::collections::HashMap;

use fontdue::{Font, FontSettings};
use slime_core::levels::LevelAi;
use slime_core::{
    Faction, Generator, GeneratorKind, LabWeapon, SimState, StageMode, CANVAS_H,
};

use assets::{
    pick_unit_spec, BakeKey, CachedGlyph, SpriteRgba, UnitSprites, FONT_TTF, H_USIZE, SPR_BOSS_MASK,
    SPR_BOSS_SHELL, SPR_FORT_MASKS, SPR_FORT_SHELLS, SPR_LAB_MASKS, SPR_LAB_SHELLS, SPR_PEDESTAL,
    SPR_POD_MASK, SPR_POD_SHELL, SPR_SPAWNER_MASKS, SPR_SPAWNER_SHELLS, W_USIZE,
};
use canvas2d::{
    draw_line_aa, draw_spiral_pedestal_column, fill_circle_aa, fill_ellipse_glow,
    fill_ellipse_shadow, fill_rounded_rect_aa, generate_jelly_backdrop, make_bolt_stamp,
    make_bubble_stamp, make_slime_stamp, stroke_circle_aa, stroke_circle_dashed_aa,
    stroke_rounded_rect_aa,
};
use creatures::{
    bake_slime_barrier, blit_pedestal_tinted, composite_jelly_creature,
    composite_jelly_creature_scaled, draw_ai_hat, draw_boss_pirate_crest, draw_creature_eyes,
    draw_hat,
};
use hud::fmt_rate;

pub use hud::{render_level_thumb, HudMode};

#[inline]
pub(crate) fn unit_world_scale(g: &Generator) -> f32 {
    match g.kind {
        GeneratorKind::Boss => 1.06,
        _ => 0.77,
    }
}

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
    /// Clean (shipping) vs Diagnostic (F3) HUD. See `hud::HudMode`.
    pub hud_mode: hud::HudMode,
    pub(crate) wave_scratch: Vec<f32>,
}

impl Renderer {
    pub fn new() -> Self {
        let pedestal = SpriteRgba::from_png(SPR_PEDESTAL);

        let pod = UnitSprites::from_pair(SPR_POD_SHELL, SPR_POD_MASK, 0.64, 6, 0.56, 0.84);
        let spawners = [0, 1, 2, 3, 4].map(|i| {
            let p_scale = 0.84 + (i as f32) * 0.08;
            UnitSprites::from_pair(
                SPR_SPAWNER_SHELLS[i],
                SPR_SPAWNER_MASKS[i],
                0.66,
                7,
                0.56,
                p_scale)
        });
        let forts = [0, 1, 2, 3, 4].map(|i| {
            let p_scale = 0.88 + (i as f32) * 0.06;
            UnitSprites::from_pair(
                SPR_FORT_SHELLS[i],
                SPR_FORT_MASKS[i],
                0.68,
                8,
                0.60,
                p_scale)
        });
        let labs = [0, 1, 2].map(|i| {
            let p_scale = 0.86 + (i as f32) * 0.10;
            UnitSprites::from_pair(
                SPR_LAB_SHELLS[i],
                SPR_LAB_MASKS[i],
                0.72,
                7,
                0.64,
                p_scale)
        });
        let boss = UnitSprites::from_pair(SPR_BOSS_SHELL, SPR_BOSS_MASK, 0.72, 10, 0.64, 1.56);

        let packet_stamps = [0, 1, 2, 3, 4, 5].map(|fi| {
            let fac = Faction::from_u32(fi);
            [
                make_slime_stamp(28, fac),
                make_slime_stamp(34, fac),
                make_slime_stamp(40, fac),
                make_slime_stamp(48, fac),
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
            hud_mode: hud::HudMode::Clean,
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
            level_num: if sim.mode == StageMode::InteractiveArena {
                sim.current_level
            } else {
                0
            },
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

        let lvl_for_bg = if sim.mode == StageMode::InteractiveArena {
            sim.current_level
        } else {
            0
        };
        generate_jelly_backdrop(&mut self.bg_baked, sim.theme, lvl_for_bg, sim.backdrop as u8);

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
        let zoom_scale: f32 = if is_single_zoom { 1.85 } else { 1.0 };

        for g in &sim.generators {
            let cx = g.x.round() as i32;
            let cy = g.y.round() as i32;
            let spec = self.unit_spec(g);
            let s = g.scale * unit_world_scale(g) * zoom_scale;
            let pw = (self.pedestal.w as f32 * s * spec.ped_scale).round() as i32;
            let ph = (self.pedestal.h as f32 * s * spec.ped_scale * 0.78).round() as i32;
            let ped_x = cx - pw / 2;
            let ped_y = cy + ((spec.ped_dy as f32) * s).round() as i32;
            let col_h = (25.0 * s).clamp(14.0, 44.0);
            let col_top_y = ped_y as f32 + (ph as f32) * 0.66;
            fill_ellipse_shadow(
                &mut self.bg_baked,
                g.x,
                col_top_y + col_h + 1.0,
                (pw as f32) * 0.42,
                (ph as f32) * 0.32,
                80,
            );
            draw_spiral_pedestal_column(
                &mut self.bg_baked,
                g.x,
                col_top_y,
                (pw as f32) * 0.32,
                col_h,
                sim.theme,
            );
            match g.kind {
                GeneratorKind::Boss => {
                    fill_ellipse_glow(
                        &mut self.bg_baked,
                        g.x,
                        (ped_y as f32) + (ph as f32) * 0.45,
                        (pw as f32) * 0.62,
                        (ph as f32) * 0.42,
                        [235, 72, 118, 56],
                    );
                }
                GeneratorKind::Lab => {
                    fill_ellipse_glow(
                        &mut self.bg_baked,
                        g.x,
                        (ped_y as f32) + (ph as f32) * 0.42,
                        (pw as f32) * 0.56,
                        (ph as f32) * 0.32,
                        [96, 232, 210, 34],
                    );
                }
                GeneratorKind::Fort => {
                    fill_ellipse_glow(
                        &mut self.bg_baked,
                        g.x,
                        (ped_y as f32) + (ph as f32) * 0.42,
                        (pw as f32) * 0.58,
                        (ph as f32) * 0.32,
                        [180, 215, 245, 28],
                    );
                }
                _ => {}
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
        let zoom_scale = if is_single_zoom { 1.85 } else { 1.0 };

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
            let is_hovered = sim.hovered_id == Some(g.id);
            let is_selected = sim.selected_ids.contains(&g.id);
            let is_focused = is_hovered || is_selected;
            let upgrade_ready = !sim.upgrades_locked
                && g.faction == Faction::Blue
                && g.can_act()
                && g.lab_charge.is_none()
                && g.lab_ready.is_none()
                && !is_selected
                && (match g.kind.next_upgrade_cost(g.level) {
                    Some(c) => g.units >= c,
                    None => g.kind == GeneratorKind::House && g.units >= 10,
                });
            let ai_hat = if g.faction == Faction::Blue || g.faction == Faction::Neutral {
                None
            } else if sim.mode == StageMode::FactionsShowcase {
                Some(match g.faction {
                    Faction::Red => LevelAi::Defensive,
                    Faction::Green => LevelAi::Tactical,
                    Faction::Orange => LevelAi::Balanced,
                    Faction::Black => LevelAi::Rush,
                    _ => LevelAi::Expand,
                })
            } else {
                sim.ai_kind_for(g.faction)
            };
            self.draw_generator(
                dst,
                g,
                g.scale * unit_world_scale(g) * zoom_scale,
                is_single_zoom,
                show_all_stat_pills,
                sim.hat_id,
                ai_hat,
                eff_prod,
                sim.time,
                is_focused,
                is_hovered && !is_selected,
                upgrade_ready,
                boosts,
                gaze_target,
            );
        }

        self.draw_bonus_spotlight_and_orb(dst, sim);
        self.draw_combat_effects(dst, sim, is_single_zoom, zoom_scale);
        self.draw_hud(dst, sim, is_single_zoom, self.hud_mode);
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
        ai_hat: Option<LevelAi>,
        eff_prod: f32,
        time: f32,
        is_focused: bool,
        hover_only: bool,
        upgrade_ready: bool,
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
        let focus_swell = if hover_only {
            1.06
        } else if is_focused {
            1.035
        } else {
            1.0
        };

        if g.capture_splash > 0.02 {
            let sp_fac = g.splash_faction.unwrap_or(g.faction);
            let sc = sp_fac.palette().1;
            let prog = 1.0 - g.capture_splash.clamp(0.0, 1.0);
            let sr = g.hit_radius() * (0.95 + prog * 0.65);
            let sa = (g.capture_splash.clamp(0.0, 1.0) * 165.0) as u8;
            stroke_circle_aa(dst, g.x, g.y, sr, 4.0, [sc[0], sc[1], sc[2], sa]);
            fill_circle_aa(dst, g.x, g.y, sr * 0.86, [sc[0], sc[1], sc[2], sa / 4]);
        }

        if hover_only {
            let hc = g.faction.palette().1;
            let hr = g.hit_radius() + 5.0 + (time * 6.0).sin() * 1.5;
            fill_circle_aa(dst, g.x, g.y, hr, [hc[0], hc[1], hc[2], 38]);
            stroke_circle_aa(dst, g.x, g.y, hr, 2.2, [255, 255, 255, 200]);
        }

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
        if g.faction != Faction::Blue && g.faction != Faction::Neutral && !g.frozen {
            if let Some(ai) = ai_hat {
                let hs = if g.kind == GeneratorKind::Lab {
                    scale_x * 0.78
                } else if g.kind == GeneratorKind::Boss {
                    scale_x * 1.15
                } else {
                    scale_x
                };
                let hy_off = if g.kind == GeneratorKind::Boss {
                    10.0 * scale_y
                } else {
                    3.5 * scale_y
                };
                draw_ai_hat(dst, g.x, draw_y + spec.hat_dy * scale_y + hy_off, hs, ai, g.faction);
            } else if g.kind == GeneratorKind::Boss
                && matches!(g.faction, Faction::Red | Faction::Black)
            {
                draw_boss_pirate_crest(
                    dst,
                    g.x,
                    draw_y + spec.hat_dy * scale_y,
                    scale_x,
                    g.faction,
                );
            }
        }

        if hat_id > 0 && g.faction == Faction::Blue && !g.frozen {
            let hs = if g.kind == GeneratorKind::Lab {
                scale_x * 0.80
            } else {
                scale_x
            };
            draw_hat(dst, g.x, draw_y + spec.hat_dy * scale_y + 3.0 * scale_y, hs, hat_id);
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

        if let Some((w, el, tot)) = g.lab_charge {
            let wc = w.fume_rgb();
            let frac = (el / tot).clamp(0.02, 1.0);
            let rem_s = (tot - el).max(0.0).ceil() as i32;

            // Beaker swirling reagent aura + rising charge indicator bar directly above the Lab!
            let bx = g.x + 16.0 * scale_x;
            let by = draw_y - 16.0 * scale_y;
            fill_circle_aa(dst, bx, by, 6.2, [18, 26, 36, 235]);
            fill_circle_aa(dst, bx, by, 4.2, [wc[0], wc[1], wc[2], 252]);

            let bar_w = 58i32;
            let bar_h = 10i32;
            let bx0 = (g.x as i32 - bar_w / 2).clamp(8, W_USIZE as i32 - bar_w - 8);
            let by0 = (draw_y - 46.0 * scale_y) as i32;
            fill_rounded_rect_aa(dst, bx0, by0, bar_w, bar_h, 5, [12, 22, 34, 235]);
            let fill_w = ((bar_w as f32 - 4.0) * frac).round().max(4.0) as i32;
            fill_rounded_rect_aa(
                dst,
                bx0 + 2,
                by0 + 2,
                fill_w,
                bar_h - 4,
                3,
                [wc[0], wc[1], wc[2], 250],
            );
            fill_rounded_rect_aa(
                dst,
                bx0 + 2,
                by0 + 2,
                fill_w,
                2,
                1,
                [255, 255, 255, 130],
            );
            stroke_rounded_rect_aa(dst, bx0, by0, bar_w, bar_h, 5, [wc[0], wc[1], wc[2], 240]);

            let brew_lbl = format!("{} {}s", w.label().to_uppercase(), rem_s);
            let lw = (self.measure_text(&brew_lbl, 10) + 10.0).round() as i32;
            let lx0 = (g.x as i32 - lw / 2).clamp(6, W_USIZE as i32 - lw - 6);
            fill_rounded_rect_aa(dst, lx0, by0 - 15, lw, 13, 5, [14, 24, 38, 225]);
            self.draw_text_centered(
                dst,
                &brew_lbl,
                g.x,
                by0 as f32 - 5.0,
                10,
                [wc[0], wc[1], wc[2], 255],
                false,
            );
        } else if let Some(w) = g.lab_ready {
            let wc = w.fume_rgb();
            let pulse = (time * 6.0).sin() * 0.5 + 0.5;
            let by = draw_y - 36.0 * scale_y;
            fill_circle_aa(
                dst,
                g.x,
                by,
                10.0 + pulse * 4.0,
                [wc[0], wc[1], wc[2], (90.0 + pulse * 80.0) as u8],
            );
            fill_circle_aa(dst, g.x, by, 5.0, [255, 255, 255, 250]);
            draw_line_aa(dst, g.x - 10.0, by, g.x + 10.0, by, 2.0, [255, 255, 255, 235]);
            draw_line_aa(dst, g.x, by - 10.0, g.x, by + 10.0, 2.0, [255, 255, 255, 235]);

            let ready_lbl = format!("READY: {}", w.label().to_uppercase());
            let rw = (self.measure_text(&ready_lbl, 10) + 12.0).round() as i32;
            let rx0 = (g.x as i32 - rw / 2).clamp(6, W_USIZE as i32 - rw - 6);
            let ry0 = (by as i32 - 22).max(38);
            fill_rounded_rect_aa(dst, rx0, ry0, rw, 14, 6, [18, 30, 44, 240]);
            stroke_rounded_rect_aa(dst, rx0, ry0, rw, 14, 6, [wc[0], wc[1], wc[2], 255]);
            self.draw_text_centered(
                dst,
                &ready_lbl,
                g.x,
                ry0 as f32 + 10.5,
                10,
                [255, 255, 255, 255],
                false,
            );
        } else if let Some(w) = g.active_lab_weapon() {
            let wc = w.fume_rgb();
            let bx = g.x + 16.0 * scale_x;
            let by = draw_y - 16.0 * scale_y;
            fill_circle_aa(dst, bx, by, 5.5, [20, 28, 36, 225]);
            fill_circle_aa(dst, bx, by, 3.6, [wc[0], wc[1], wc[2], 235]);
        }

        if g.frozen {
            let fr = 24.0 * scale_x;
            stroke_circle_aa(dst, g.x, g.y, fr, 2.4, [160, 240, 255, 235]);
            for k in 0..6 {
                let ang = (k as f32) * (std::f32::consts::PI / 3.0) + 0.25;
                draw_line_aa(
                    dst,
                    g.x + ang.cos() * (fr - 5.0),
                    g.y + ang.sin() * (fr - 5.0),
                    g.x + ang.cos() * (fr + 5.0),
                    g.y + ang.sin() * (fr + 5.0),
                    1.8,
                    [220, 252, 255, 220],
                );
            }
        } else if g.infected {
            let ir = 24.0 * scale_x;
            stroke_circle_aa(dst, g.x, g.y, ir, 2.2, [130, 242, 46, 225]);
            for k in 0..4 {
                let ang = time * 2.4 + (k as f32) * std::f32::consts::FRAC_PI_2;
                fill_circle_aa(
                    dst,
                    g.x + ang.cos() * ir,
                    g.y + ang.sin() * ir,
                    2.6,
                    [168, 255, 76, 235],
                );
            }
        } else if boosted_glow {
            let buff_col = if boosts.0 {
                [88, 235, 122, 195]
            } else if boosts.1 {
                [255, 204, 66, 195]
            } else {
                [60, 212, 255, 195]
            };
            let br = (g.hit_radius() - 1.0) * scale_x + (time * 5.0).sin() * 1.5;
            stroke_circle_dashed_aa(dst, g.x, g.y, br, 2.0, buff_col, 14, -time * 1.5);
        }

        let num_txt = g.units.to_string();
        let num_sz = if g.kind == GeneratorKind::Boss {
            21
        } else if g.units >= 100 {
            13
        } else {
            15
        };
        // Gold, like the original -- it is the one UI trait that reads as "Jelly Go"
        // at a glance and the report calls it out by name (§6: Komika Display + gold
        // numerals). Faction-tinted hue instead of flat gold would break the board's
        // colour language (V04), so this is a warm gold for everyone; enemies get a
        // slightly hotter tone so an enemy's count still reads as a threat.
        let num_rgb = if g.faction == Faction::Neutral {
            [252, 246, 226]
        } else if g.faction == Faction::Blue {
            [255, 222, 118]
        } else {
            [255, 196, 96]
        };
        // Place the count at the sprite's own centre, computed from the anchor rather
        // than from a hand-tuned `belly_dy`.
        //
        // `belly_dy` is a per-kind magic number (2.0 pod/boss, 5.0 fort/lab) that was
        // tuned for a *label above* the pod. Reusing it for an in-belly readout put
        // the digits on the jelly's forehead for short sprites and on the pedestal for
        // tall ones. The sprite geometry is already exact in `spec`:
        //   top of sprite    = draw_y - anchor_y * scale_y
        //   sprite centre    = top + shell.h * scale_y * 0.5
        // so the text baseline that centres the digits on the body is
        //   centre + num_sz * 0.36   (0.36 = half the cap height at this font)
        // No per-kind tuning, and it stays correct if a sprite is re-exported.
        let sprite_top = draw_y - spec.anchor_y as f32 * scale_y;
        let body_cy = sprite_top + spec.shell.h as f32 * scale_y * 0.52;
        let cy = body_cy + num_sz as f32 * 0.36;
        // NOTE: an earlier version put a soft bloom disc behind the digits. It read as a
        // flat plate rather than a glow, and it cost one large `fill_circle_aa` per
        // building per frame -- enough to move the instruction gate +2.1%
        // (6,485,190,382 -> 6,622,740,695) and frame time 2.1 -> 3.4 ms. The gold tone
        // plus the existing outline is what carries the Jelly Go read, so the glow is
        // gone rather than emulated more cheaply.
        self.draw_text_outlined(dst, &num_txt, g.x, cy, num_sz, [num_rgb[0], num_rgb[1], num_rgb[2], 255]);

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

        // Authentic Jelly Go idle Upgrade/Morph Ready badge perched on bottom-left rim
        if upgrade_ready && !is_single_zoom {
            let is_morph = g.kind == GeneratorKind::House;
            let bob = (time * 5.2 + g.phase).sin() * 2.2;
            let bx = g.x - 21.0 * scale_x;
            let by = draw_y + 13.0 * scale_y + bob;
            let (bg, rim) = if is_morph {
                ([24, 146, 210, 245], [160, 244, 255, 255])
            } else {
                ([156, 48, 224, 248], [248, 205, 255, 255])
            };
            fill_circle_aa(dst, bx, by + 1.0, 9.2, [14, 20, 32, 165]);
            fill_circle_aa(dst, bx, by, 8.2, bg);
            stroke_circle_aa(dst, bx, by, 8.2, 1.8, rim);
            if is_morph {
                fill_circle_aa(dst, bx - 2.6, by, 1.7, [255, 255, 255, 250]);
                fill_circle_aa(dst, bx + 2.6, by, 1.7, [255, 255, 255, 250]);
                fill_circle_aa(dst, bx, by - 2.6, 1.7, [255, 255, 255, 250]);
            } else {
                draw_line_aa(dst, bx, by - 4.2, bx, by + 4.0, 2.3, [255, 255, 255, 255]);
                draw_line_aa(dst, bx, by - 4.5, bx - 3.8, by - 0.5, 2.2, [255, 255, 255, 255]);
                draw_line_aa(dst, bx, by - 4.5, bx + 3.8, by - 0.5, 2.2, [255, 255, 255, 255]);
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

#[cfg(test)]
mod blend_tests {
    //! Regression tests for the src-over blend (BASELINE D13 / RUST_PERFORMANCE P0-2).
    //!
    //! The old form `(c*a + d*(255-a)) >> 8` divides by 256, so a fully opaque
    //! draw returned `c - c/256` and darkened every painted pixel by one level.
    //! These tests fail on that implementation and pass on the rounding form.

    use crate::assets::{H_USIZE, W_USIZE};
    use crate::canvas2d::blend_px;

    fn canvas() -> Vec<u8> {
        vec![0u8; W_USIZE * H_USIZE * 4]
    }

    #[test]
    fn opaque_blend_is_exact() {
        // 255 and 128 are the two values the old shift got wrong (254 and 127).
        for &c in &[0u8, 1, 128, 200, 254, 255] {
            let mut dst = canvas();
            blend_px(&mut dst, 4, 4, c, c, c, 255);
            let i = (4 * W_USIZE + 4) * 4;
            assert_eq!(
                (dst[i], dst[i + 1], dst[i + 2]),
                (c, c, c),
                "opaque blend of {c} must reproduce {c} exactly"
            );
        }
    }

    #[test]
    fn transparent_blend_is_a_noop() {
        let mut dst = canvas();
        let i = (7 * W_USIZE + 7) * 4;
        dst[i] = 10;
        dst[i + 1] = 20;
        dst[i + 2] = 30;
        blend_px(&mut dst, 7, 7, 250, 250, 250, 0);
        assert_eq!((dst[i], dst[i + 1], dst[i + 2]), (10, 20, 30));
    }

    #[test]
    fn half_blend_is_the_midpoint() {
        let mut dst = canvas();
        blend_px(&mut dst, 2, 2, 0, 0, 0, 128);
        let i = (2 * W_USIZE + 2) * 4;
        // 0*128 + 0*(255-128) = 0 over black; check the other direction
        assert_eq!(dst[i], 0);
        let mut dst2 = canvas();
        for b in dst2.iter_mut() {
            *b = 255;
        }
        blend_px(&mut dst2, 2, 2, 0, 0, 0, 128);
        let got = dst2[i];
        assert!(
            (126..=128).contains(&got),
            "half-cover black over white should be ~127, got {got}"
        );
    }

    #[test]
    fn out_of_bounds_is_ignored() {
        let mut dst = canvas();
        blend_px(&mut dst, -1, 0, 255, 255, 255, 255);
        blend_px(&mut dst, W_USIZE as i32, 0, 255, 255, 255, 255);
        blend_px(&mut dst, 0, H_USIZE as i32, 255, 255, 255, 255);
        assert!(dst.iter().all(|&b| b == 0));
    }
}

#[cfg(test)]
mod font_tests {
    //! The UI font is subsetted to keep the binary small (see `assets::FONT_TTF`).
    //! That is only safe if every glyph the renderer prewarms still exists: a
    //! missing glyph renders as tofu (a blank box) which is a *visual* bug that no
    //! other test would catch. This walks the parsed font's cmap directly.

    use crate::assets::FONT_TTF;
    use crate::hud::{PREWARM_CHARS, PREWARM_SIZES};

    /// Minimal TrueType cmap parser: finds the `cmap` table and reports which
    /// BMP codepoints map to a non-zero glyph. Deliberately tiny and dependency
    /// free -- adding a font crate just for a test would undo the size win.
    fn cmap_covers(font: &[u8], cp: u32) -> bool {
        if cp > 0xFFFF {
            return false;
        }
        let u16at = |o: usize| u16::from_be_bytes([font[o], font[o + 1]]) as usize;
        let u32at =
            |o: usize| u32::from_be_bytes([font[o], font[o + 1], font[o + 2], font[o + 3]]) as usize;
        let num_tables = u16at(4);
        let mut cmap_off = 0;
        for i in 0..num_tables {
            let rec = 12 + i * 16;
            if &font[rec..rec + 4] == b"cmap" {
                cmap_off = u32at(rec + 8);
                break;
            }
        }
        if cmap_off == 0 {
            return false;
        }
        let n_sub = u16at(cmap_off + 2);
        for i in 0..n_sub {
            let sub = cmap_off + 4 + i * 8;
            let off = cmap_off + u32at(sub + 4);
            let format = u16at(off);
            // Format 4: segment mapping, the usual BMP table.
            if format == 4 {
                let seg_x2 = u16at(off + 6);
                let ends = off + 14;
                let starts = ends + seg_x2 + 2;
                let deltas = starts + seg_x2;
                let ranges = deltas + seg_x2;
                for s in 0..(seg_x2 / 2) {
                    let end = u16at(ends + s * 2) as u32;
                    let start = u16at(starts + s * 2) as u32;
                    if cp < start || cp > end {
                        continue;
                    }
                    let delta = u16at(deltas + s * 2) as u32;
                    let range_off = u16at(ranges + s * 2) as usize;
                    if range_off == 0 {
                        return ((cp + delta) & 0xFFFF) != 0;
                    }
                    let gi = ranges + s * 2
                        + range_off
                        + ((cp - start) as usize) * 2;
                    if gi + 1 >= font.len() {
                        return false;
                    }
                    let glyph = u16at(gi) as u32;
                    return glyph != 0 && ((glyph + delta) & 0xFFFF) != 0;
                }
            }
        }
        false
    }

    #[test]
    fn font_glyph_coverage() {
        // These are THE constants the renderer prewarms -- not a copy. An earlier
        // version of this test kept its own list, which drifted from the renderer
        // and made the test vacuous.
        let missing: Vec<char> = PREWARM_CHARS
            .iter()
            .copied()
            .filter(|&c| !cmap_covers(FONT_TTF, c as u32))
            .collect();
        assert!(
            missing.is_empty(),
            "subsetted font is missing {} prewarmed glyph(s): {:?}\n\
             Re-run `bash tools/subset_font.sh` with a wider --unicodes range.",
            missing.len(),
            missing
        );
    }

    /// Every literal size passed to a `draw_text_*` call must be prewarmed.
    ///
    /// This is the test that was missing when the 9 px narrator header rendered as
    /// nothing. A size absent from `PREWARM_SIZES` is not a fallback -- `draw_text_*`
    /// skips every character it has no cached glyph for, so the text is silently
    /// invisible. This scans the crate's own source -- at compile time via
    /// `include_str!` -- for literal size arguments, handling multi-line calls and
    /// nested parens, so `draw_text_left(.., 24, ..)` anywhere fails here rather
    /// than shipping blank.
    #[test]
    fn every_literal_text_size_is_prewarmed() {
        const SRC: &[(&str, &str)] = &[
            ("hud.rs", include_str!("hud.rs")),
            ("lib.rs", include_str!("lib.rs")),
            ("creatures.rs", include_str!("creatures.rs")),
            ("effects.rs", include_str!("effects.rs")),
        ];

        /// Split `s` on commas that are not inside (), [] or {}.
        fn split_args(s: &str) -> Vec<&str> {
            let mut out = Vec::new();
            let (mut depth, mut start) = (0i32, 0usize);
            for (i, c) in s.char_indices() {
                match c {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    ',' if depth == 0 => {
                        out.push(&s[start..i]);
                        start = i + 1;
                    }
                    _ => {}
                }
            }
            out.push(&s[start..]);
            out
        }

        let mut offenders: Vec<String> = Vec::new();
        for (name, src) in SRC {
            for fname in ["draw_text_left", "draw_text_centered", "draw_text_outlined"] {
                let mut from = 0usize;
                while let Some(rel) = src[from..].find(&format!("{fname}(")) {
                    let open = from + rel + fname.len();
                    // Walk to the matching close paren.
                    let mut depth = 0i32;
                    let mut close = None;
                    for (i, c) in src[open..].char_indices() {
                        match c {
                            '(' => depth += 1,
                            ')' => {
                                depth -= 1;
                                if depth == 0 {
                                    close = Some(open + i);
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                    let Some(close) = close else { break };
                    let args = &src[open + 1..close];
                    // Args: dst, text, x, y, SIZE, rgba, ...  -> index 4
                    if let Some(sz) = split_args(args).get(4) {
                        if let Ok(v) = sz.trim().parse::<u16>() {
                            if !PREWARM_SIZES.contains(&v) {
                                offenders.push(format!("{name}: {v} in `{fname}(...)`"));
                            }
                        }
                    }
                    from = close;
                }
            }
        }
        offenders.sort();
        offenders.dedup();
        assert!(
            offenders.is_empty(),
            "text is drawn at sizes that are never prewarmed, so it renders as \
             nothing:\n{offenders:#?}\nAdd them to `hud::PREWARM_SIZES`."
        );
    }

    /// The HUD module's key entry points must still exist.
    ///
    /// Not a tautology: an over-broad text splice once deleted ~450 lines of
    /// unrelated HUD code (`render_level_thumb`, `FrameText`, `TextPair`, the
    /// thumbnail primitives) while the diff *looked* like a small restyle. A
    /// compile-only reference like this turns that class of edit into a build
    /// failure at the exact symbol, instead of a mystery E0432 three functions
    /// later.
    #[test]
    fn hud_entry_points_still_exist() {
        let _thumb: fn(u8, &mut [u8], u32, u32) = crate::hud::render_level_thumb;
        let _sizes: usize = PREWARM_SIZES.len();
        let _chars: usize = PREWARM_CHARS.len();
        let _rate: fn(f32) -> String = crate::hud::fmt_rate;
    }

    /// `render_into` must not get dramatically slower when called repeatedly on the
    /// same simulation. See `docs/audit/RUST_PERFORMANCE.md` "Open finding": the
    /// benchmark reported ~4 ms/frame for the first 60 frames of a matrix scene and
    /// ~240 ms/frame for the next 60, with identical element counts. That is either a
    /// renderer pathology or a benchmark artefact, and a 60x step is easy to catch.
    ///
    /// (Lives in `font_tests` because that is where the file's other integration-ish
    /// tests are; it has nothing to do with fonts.)
    ///
    /// This is a ratio, not a duration: it does not fail on slow CI hardware, only on
    /// a run that gets much slower *as it goes*. The tolerance is deliberately loose
    /// (4x) because this test must not be flaky; the effect it is looking for is 60x.
    #[test]
    fn repeat_renders_do_not_degrade() {
        use slime_core::{SimState, StageMode, VatTheme};

        let mut r = crate::Renderer::new();
        let mut sim = SimState::new(StageMode::GeneratorFillLab, VatTheme::HardCrimson);
        let mut buf = vec![0u8; crate::assets::W_USIZE * crate::assets::H_USIZE * 4];

        // Warm-up (first render bakes the backdrop and costs the most).
        r.render_into(&sim, &mut buf);

        let run = |r: &mut crate::Renderer, sim: &mut SimState, buf: &mut Vec<u8>| {
            let t = std::time::Instant::now();
            for _ in 0..30 {
                sim.step(1.0 / 60.0);
                r.render_into(sim, buf);
            }
            t.elapsed().as_secs_f64()
        };

        let first = run(&mut r, &mut sim, &mut buf);
        let second = run(&mut r, &mut sim, &mut buf);
        let ratio = second / first.max(1e-6);
        assert!(
            ratio < 4.0,
            "rendering the same scene got {ratio:.1}x slower on the second run \
             ({first:.4}s then {second:.4}s) with gens={}. If this fires, bisect by \
             disabling phases in render_into -- see RUST_PERFORMANCE.md.",
            sim.generators.len()
        );
    }

    #[test]
    fn font_is_actually_subsetted() {
        // Guards against someone dropping the full font back in, which would
        // silently add ~650 KB to the wasm payload.
        assert!(
            FONT_TTF.len() < 120_000,
            "font is {} bytes; the subset should be ~53 KB. Did the full \
             DejaVu get committed again? Run tools/subset_font.sh",
            FONT_TTF.len()
        );
    }
}
