use std::f32::consts::PI;

use slime_core::{BonusKind, Faction, GeneratorKind, SimState, StageMode, FORT_RANGE};

use crate::assets::{H_USIZE, W_USIZE};
use crate::canvas2d::{
    blend_px, blit_sprite_alpha, blit_sprite_raw, blit_sprite_scaled_alpha, blit_sprite_scaled_raw,
    draw_arrow_head_aa, draw_jelly_dot_line_aa, draw_line_aa, fill_circle_aa, fill_rect_blend,
    fill_rounded_rect_aa, stroke_circle_aa, stroke_circle_dashed_aa, stroke_rect_aa,
    stroke_rounded_rect_aa,
};
use crate::Renderer;

pub(crate) fn draw_lab_laser_beam(
    dst: &mut [u8],
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    col: [u8; 3],
    fade: f32,
) {
    let a_outer = (fade * 125.0) as u8;
    let a_mid = (fade * 230.0) as u8;
    let a_core = (fade * 255.0) as u8;
    draw_line_aa(
        dst,
        x1,
        y1,
        x2,
        y2,
        10.5 * fade.max(0.3),
        [col[0], col[1], col[2], a_outer],
    );
    draw_line_aa(
        dst,
        x1,
        y1,
        x2,
        y2,
        5.2 * fade.max(0.3),
        [col[0], col[1], col[2], a_mid],
    );
    draw_line_aa(dst, x1, y1, x2, y2, 2.2, [255, 255, 255, a_core]);
    for k in 0..6 {
        let ang = (k as f32) * (PI / 3.0);
        let len = (24.0 + (k % 2) as f32 * 8.0) * fade.max(0.4);
        draw_line_aa(
            dst,
            x2,
            y2,
            x2 + ang.cos() * len,
            y2 + ang.sin() * len,
            2.6,
            [255, 255, 255, a_mid],
        );
    }
    fill_circle_aa(
        dst,
        x2,
        y2,
        16.0 * fade.max(0.35),
        [col[0], col[1], col[2], a_outer],
    );
    fill_circle_aa(dst, x2, y2, 7.0 * fade.max(0.35), [255, 255, 255, a_core]);
}

impl Renderer {
    pub(crate) fn draw_ambient_bubbles(&self, dst: &mut [u8], sim: &SimState) {
        for idx in 0..16 {
            let (bx, by, br) = sim.ambient_bubble_pos(idx);
            let sw = ((br * 2.4).round() as i32).clamp(8, 22);
            let a = (28 + (idx % 4) * 14) as u8;
            blit_sprite_scaled_alpha(
                dst,
                &self.ambient_bubble,
                bx as i32 - sw / 2,
                by as i32 - sw / 2,
                sw,
                sw,
                a,
            );
        }
    }

    pub(crate) fn draw_fort_ranges_and_selection(
        &self,
        dst: &mut [u8],
        sim: &SimState,
        is_single_zoom: bool,
    ) {
        for g in &sim.generators {
            if g.kind == GeneratorKind::Fort
                && (sim.selected_ids.contains(&g.id)
                    || sim.hovered_id == Some(g.id)
                    || (sim.mode == StageMode::GeneratorFillLab && !is_single_zoom))
            {
                let rng = if sim.mode == StageMode::GeneratorFillLab {
                    54.0
                } else {
                    FORT_RANGE
                };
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

        let show_aim = sim.mode == StageMode::InteractiveArena
            && sim.pending_weapon.is_none()
            && sim.hovered_radial.is_none()
            && (sim.dragging_from.is_some()
                || sim
                    .hovered_id
                    .is_some_and(|hid| !sim.selected_ids.contains(&hid)));

        for &sel in &sim.selected_ids {
            if let Some(g) = sim.generators.get(sel) {
                let r = (g.hit_radius() + 6.0) + (sim.time * 4.2).sin() * 2.2;
                stroke_circle_aa(dst, g.x, g.y, r, 3.0, [255, 255, 255, 240]);
                stroke_circle_aa(dst, g.x, g.y, r + 2.5, 2.0, [52, 178, 255, 230]);

                if show_aim {
                    if let Some(hid) = sim.hovered_id.filter(|&hid| hid != sel) {
                        let dst_g = &sim.generators[hid];
                        let aim_col = match dst_g.faction {
                            Faction::Blue => [105, 232, 255, 242],
                            Faction::Neutral => [255, 224, 118, 242],
                            _ => [255, 132, 132, 242],
                        };
                        let pts = sim.compute_packet_path(sel, hid);
                        let mut prev = (g.x, g.y);
                        let mut prev_seg = (g.x, g.y);
                        for pt in pts {
                            draw_jelly_dot_line_aa(
                                dst,
                                prev.0,
                                prev.1,
                                pt.0,
                                pt.1,
                                aim_col,
                                14.0,
                                sim.time * 34.0,
                            );
                            prev_seg = prev;
                            prev = pt;
                        }
                        let last = prev;
                        let target_r = dst_g.hit_radius() + 6.0 + (sim.time * 5.5).sin() * 2.0;
                        let dx = last.0 - prev_seg.0;
                        let dy = last.1 - prev_seg.1;
                        let dlen = (dx * dx + dy * dy).sqrt().max(1.0);
                        let tip_x = last.0 - (dx / dlen) * (target_r + 2.0);
                        let tip_y = last.1 - (dy / dlen) * (target_r + 2.0);
                        draw_arrow_head_aa(dst, prev_seg.0, prev_seg.1, tip_x, tip_y, 12.0, aim_col);
                        stroke_circle_aa(dst, last.0, last.1, target_r, 2.6, aim_col);
                    } else if sim.dragging_from.is_some() {
                        let aim_col = [235, 248, 255, 215];
                        draw_jelly_dot_line_aa(
                            dst,
                            g.x,
                            g.y,
                            sim.pointer_x,
                            sim.pointer_y,
                            aim_col,
                            14.0,
                            sim.time * 28.0,
                        );
                        draw_arrow_head_aa(
                            dst,
                            g.x,
                            g.y,
                            sim.pointer_x,
                            sim.pointer_y,
                            11.0,
                            aim_col,
                        );
                    }
                }
            }
        }
        if let Some((lab_id, weapon)) = sim.pending_weapon {
            if let Some(g) = sim.generators.get(lab_id) {
                let c = weapon.fume_rgb();
                draw_jelly_dot_line_aa(
                    dst,
                    g.x,
                    g.y,
                    sim.pointer_x,
                    sim.pointer_y,
                    [c[0], c[1], c[2], 245],
                    12.0,
                    sim.time * 36.0,
                );
                draw_arrow_head_aa(
                    dst,
                    g.x,
                    g.y,
                    sim.pointer_x,
                    sim.pointer_y,
                    11.0,
                    [c[0], c[1], c[2], 250],
                );
                stroke_circle_aa(
                    dst,
                    sim.pointer_x,
                    sim.pointer_y,
                    17.0 + (sim.time * 6.0).sin() * 2.5,
                    2.8,
                    [c[0], c[1], c[2], 250],
                );
            }
        }

        if let Some(tut) = &sim.tutorial {
            match (tut.level, tut.step) {
                (1, 0) => {
                    if let Some(b) = sim.generators.iter().find(|g| g.faction == Faction::Blue) {
                        let pr = b.hit_radius() + 12.0 + (sim.time * 5.0).sin() * 4.5;
                        stroke_circle_aa(dst, b.x, b.y, pr, 3.0, [255, 255, 255, 235]);
                        self.draw_comic_cloud_tag(dst, b.x, b.y - 54.0, "Click your Slime!");
                    }
                }
                (1, 1) => {
                    if let Some(r) = sim.generators.iter().find(|g| g.faction == Faction::Red) {
                        let pr = r.hit_radius() + 12.0 + (sim.time * 5.0).sin() * 4.5;
                        stroke_circle_aa(dst, r.x, r.y, pr, 3.0, [255, 118, 128, 240]);
                        self.draw_comic_cloud_tag(dst, r.x, r.y - 60.0, "Click to attack!");
                    }
                }
                (2, 0) => {
                    if let Some(n) = sim
                        .generators
                        .iter()
                        .find(|g| g.faction == Faction::Neutral)
                    {
                        let pr = n.hit_radius() + 11.0 + (sim.time * 4.5).sin() * 4.0;
                        stroke_circle_aa(dst, n.x, n.y, pr, 2.8, [160, 245, 255, 225]);
                        self.draw_comic_cloud_tag(dst, n.x, n.y - 54.0, "Capture Neutral!");
                    }
                }
                (3, 0) => {
                    if let Some(b) = sim
                        .generators
                        .iter()
                        .find(|g| g.faction == Faction::Blue && g.level < 4)
                    {
                        let pr = b.hit_radius() + 11.0 + (sim.time * 5.0).sin() * 4.0;
                        stroke_circle_aa(dst, b.x, b.y, pr, 2.8, [255, 236, 98, 235]);
                        self.draw_comic_cloud_tag(dst, b.x, b.y - 54.0, "Upgrade me!");
                    }
                }
                (5, _) => {
                    if let Some(f) = sim
                        .generators
                        .iter()
                        .find(|g| g.kind == GeneratorKind::Fort && g.faction == Faction::Neutral)
                    {
                        let pr = f.hit_radius() + 11.0 + (sim.time * 4.5).sin() * 4.0;
                        stroke_circle_aa(dst, f.x, f.y, pr, 2.8, [160, 245, 255, 225]);
                        self.draw_comic_cloud_tag(dst, f.x, f.y - 56.0, "Fort Turret!");
                    }
                }
                (8, _) => {
                    if let Some(l) = sim
                        .generators
                        .iter()
                        .find(|g| g.kind == GeneratorKind::Lab && g.faction == Faction::Blue)
                    {
                        if l.lab_charge.is_none() && l.lab_ready.is_none() {
                            self.draw_comic_cloud_tag(dst, l.x, l.y - 56.0, "Brew Freeze!");
                        }
                    }
                }
                (10, _) => {
                    if let Some(h) = sim
                        .generators
                        .iter()
                        .find(|g| g.faction == Faction::Blue && g.kind == GeneratorKind::House)
                    {
                        self.draw_comic_cloud_tag(dst, h.x, h.y - 56.0, "Morph Pod!");
                    }
                }
                _ => {}
            }
        }
    }

    pub(crate) fn draw_bonus_spotlight_and_orb(&self, dst: &mut [u8], sim: &SimState) {
        let Some(orb) = &sim.bonus_orb else {
            return;
        };
        let c = orb.kind.rgb();
        let beam_y_bot = (orb.target_y + 42.0).min(crate::assets::H_USIZE as f32 - 1.0) as i32;
        for py in 0..=beam_y_bot {
            let ty = (py as f32 / beam_y_bot.max(1) as f32).clamp(0.0, 1.0);
            let half_w = 18.0 + ty * 20.0;
            let x0 = ((orb.x - half_w) as i32).max(0);
            let x1 = ((orb.x + half_w) as i32).min(W_USIZE as i32 - 1);
            let v_fade = (0.35 + ty * 0.65) * (0.85 + 0.15 * orb.pulse.sin());
            for px in x0..=x1 {
                let u = ((px as f32 - orb.x).abs() / half_w).clamp(0.0, 1.0);
                let a = ((1.0 - u * u) * 34.0 * v_fade) as u8;
                blend_px(
                    dst,
                    px,
                    py,
                    c[0] / 2 + 127,
                    c[1] / 2 + 127,
                    c[2] / 2 + 127,
                    a,
                );
            }
        }
        if let Some(tg) = sim.generators.get(orb.target_id) {
            let pulse_r = tg.hit_radius() + 10.0 + orb.pulse.sin() * 3.5;
            stroke_circle_dashed_aa(
                dst,
                tg.x,
                tg.y,
                pulse_r,
                2.5,
                [c[0], c[1], c[2], 215],
                16,
                sim.time * 1.8,
            );
        }
        let orb_y = orb.y + orb.pulse.sin() * 3.5;

        // 3 orbiting diamond sparkles around the Giving Power relic
        for k in 0..3 {
            let ang = sim.time * 2.3 + (k as f32) * (std::f32::consts::TAU / 3.0);
            let sx = orb.x + ang.cos() * 25.0;
            let sy = orb_y + ang.sin() * 14.0;
            fill_circle_aa(dst, sx, sy, 3.6, [c[0], c[1], c[2], 145]);
            fill_circle_aa(dst, sx, sy, 1.9, [255, 255, 255, 245]);
        }

        // Expressive sculpted Relic Medallion (NOT a plain circle!)
        match orb.kind {
            BonusKind::Speed => {
                // 8-point Golden Starburst Crest + Supersonic Winged Lightning Bolt
                for k in 0..8 {
                    let ang = (k as f32) * (std::f32::consts::PI / 4.0) + sim.time * 0.7;
                    let tip = if k % 2 == 0 { 22.0 } else { 15.0 };
                    draw_line_aa(
                        dst,
                        orb.x,
                        orb_y,
                        orb.x + ang.cos() * tip,
                        orb_y + ang.sin() * tip,
                        6.2,
                        [24, 34, 48, 225],
                    );
                    draw_line_aa(
                        dst,
                        orb.x,
                        orb_y,
                        orb.x + ang.cos() * (tip - 2.0),
                        orb_y + ang.sin() * (tip - 2.0),
                        4.2,
                        [c[0], c[1], c[2], 255],
                    );
                }
                fill_circle_aa(dst, orb.x, orb_y, 13.0, [20, 42, 68, 248]);
                stroke_circle_aa(dst, orb.x, orb_y, 13.0, 2.0, [255, 248, 170, 255]);
                // Twin-chevron golden lightning bolt
                draw_line_aa(dst, orb.x + 3.5, orb_y - 9.0, orb.x - 4.0, orb_y - 0.5, 3.4, [255, 232, 74, 255]);
                draw_line_aa(dst, orb.x - 4.0, orb_y - 0.5, orb.x + 3.5, orb_y - 0.5, 3.2, [255, 255, 195, 255]);
                draw_line_aa(dst, orb.x + 3.5, orb_y - 0.5, orb.x - 3.5, orb_y + 9.0, 3.4, [255, 214, 52, 255]);
            }
            BonusKind::Defense => {
                // Faceted Aegis Crystal Shield Emblem (broad armored shoulders tapering to a point!)
                fill_circle_aa(dst, orb.x, orb_y, 24.0, [c[0], c[1], c[2], 64]);
                for row in -14..=16i32 {
                    let t = ((row + 14) as f32 / 30.0).clamp(0.0, 1.0);
                    let half_w = if t < 0.42 {
                        15.0 - (0.42 - t) * 4.0
                    } else {
                        15.0 * (1.0 - ((t - 0.42) / 0.58).powf(1.28))
                    };
                    let hw = half_w.max(1.2);
                    let py = orb_y + row as f32;
                    draw_line_aa(dst, orb.x - hw - 1.5, py, orb.x + hw + 1.5, py, 2.0, [18, 28, 42, 245]);
                    let fill_col = if t < 0.14 || hw < 3.0 {
                        [255, 216, 86, 255]
                    } else {
                        [c[0], c[1], c[2], 255]
                    };
                    draw_line_aa(dst, orb.x - hw + 1.0, py, orb.x + hw - 1.0, py, 1.6, fill_col);
                }
                // Diagonal armored metallic sheen + glowing core diamond
                draw_line_aa(dst, orb.x - 9.0, orb_y - 9.0, orb.x + 7.0, orb_y + 4.0, 4.0, [255, 255, 255, 95]);
                draw_line_aa(dst, orb.x, orb_y - 6.0, orb.x, orb_y + 6.0, 4.2, [255, 248, 190, 250]);
                draw_line_aa(dst, orb.x - 5.0, orb_y, orb.x + 5.0, orb_y, 3.4, [255, 248, 190, 250]);
            }
            BonusKind::Production => {
                // Bubbling Bio-Catalyst Elixir Flask + Glowing +1 Vitality Cross
                fill_circle_aa(dst, orb.x, orb_y + 2.0, 24.0, [c[0], c[1], c[2], 66]);
                // Flask neck & flared cork rim
                fill_rounded_rect_aa(dst, orb.x as i32 - 6, orb_y as i32 - 17, 12, 11, 3, [20, 32, 42, 245]);
                fill_rounded_rect_aa(dst, orb.x as i32 - 4, orb_y as i32 - 15, 8, 9, 2, [196, 248, 224, 245]);
                fill_rounded_rect_aa(dst, orb.x as i32 - 8, orb_y as i32 - 19, 16, 4, 2, [255, 216, 98, 255]);
                // Round glass flask body + emerald elixir fill
                fill_circle_aa(dst, orb.x, orb_y + 3.0, 15.0, [18, 28, 38, 245]);
                fill_circle_aa(dst, orb.x, orb_y + 3.0, 13.0, [c[0], c[1], c[2], 255]);
                fill_circle_aa(dst, orb.x - 4.0, orb_y - 1.0, 4.2, [220, 255, 232, 175]);
                // Crisp glowing '+' catalyst sign inside the flask
                draw_line_aa(dst, orb.x - 5.5, orb_y + 3.0, orb.x + 5.5, orb_y + 3.0, 3.2, [255, 255, 255, 255]);
                draw_line_aa(dst, orb.x, orb_y - 2.5, orb.x, orb_y + 8.5, 3.2, [255, 255, 255, 255]);
            }
        }

        let cap_lbl = match orb.kind {
            BonusKind::Speed => "CAPTURE: +50 SPD",
            BonusKind::Defense => "CAPTURE: +1.5 DEF",
            BonusKind::Production => "CAPTURE: +1/s PROD",
        };
        let cw = (self.measure_text(cap_lbl, 10) + 12.0).round() as i32;
        let cx0 = (orb.x as i32 - cw / 2).clamp(6, W_USIZE as i32 - cw - 6);
        let cy0 = (orb_y as i32 - 36).max(42);
        fill_rounded_rect_aa(dst, cx0, cy0, cw, 16, 6, [14, 22, 32, 220]);
        stroke_rounded_rect_aa(dst, cx0, cy0, cw, 16, 6, [c[0], c[1], c[2], 235]);
        self.draw_text_centered(
            dst,
            cap_lbl,
            cx0 as f32 + cw as f32 * 0.5,
            cy0 as f32 + 11.5,
            10,
            [255, 255, 255, 255],
            false,
        );
    }

    pub(crate) fn draw_combat_effects(
        &self,
        dst: &mut [u8],
        sim: &SimState,
        is_single_zoom: bool,
        zoom_scale: f32,
    ) {
        for b in &sim.weapon_bubbles {
            let p = (b.t / b.duration).clamp(0.0, 1.0);
            let alpha = ((1.0 - p) * 220.0) as u8;
            let (bx, by) = if is_single_zoom && !sim.generators.is_empty() {
                let g0 = &sim.generators[0];
                (
                    g0.x + (b.x - g0.x) * zoom_scale,
                    g0.y + (b.y - g0.y) * zoom_scale,
                )
            } else {
                (b.x, b.y)
            };
            let stamp = &self.bubble_stamps[b.weapon as usize];
            blit_sprite_alpha(dst, stamp, bx as i32 - 7, by as i32 - 7, alpha);
        }

        for p in &sim.packets {
            let sq = p.squash_factor();
            let rad = p.radius() * (if is_single_zoom { 1.35 } else { 1.0 });
            let stamp_idx = if rad < 14.0 {
                0
            } else if rad < 16.5 {
                1
            } else if rad < 19.0 {
                2
            } else {
                3
            };
            let stamp = &self.packet_stamps[p.faction as usize][stamp_idx];

            let vlen = (p.vx * p.vx + p.vy * p.vy).sqrt();
            if vlen > 2.0 {
                let tx = -(p.vx / vlen);
                let ty = -(p.vy / vlen);
                let fc = p.faction.palette().1;
                fill_circle_aa(
                    dst,
                    p.x + tx * (rad * 0.55),
                    p.y + ty * (rad * 0.55),
                    rad * 0.58,
                    [fc[0], fc[1], fc[2], 95],
                );
                fill_circle_aa(
                    dst,
                    p.x + tx * (rad * 0.98),
                    p.y + ty * (rad * 0.98),
                    rad * 0.36,
                    [fc[0], fc[1], fc[2], 58],
                );
                fill_circle_aa(
                    dst,
                    p.x + tx * (rad * 1.42),
                    p.y + ty * (rad * 1.42),
                    rad * 0.20,
                    [fc[0], fc[1], fc[2], 32],
                );
            }
            fill_circle_aa(dst, p.x, p.y + 4.5, rad * 0.85, [10, 18, 28, 55]);

            let target_d = rad * 2.0;
            let sw = (target_d * sq).round() as i32;
            let sh = (target_d / sq).round() as i32;
            blit_sprite_scaled_raw(
                dst,
                stamp,
                p.x as i32 - sw / 2,
                p.y as i32 - sh / 2,
                sw,
                sh,
            );

            // Subtle lively highlight glint near packet rim
            fill_circle_aa(
                dst,
                p.x - rad * 0.32,
                p.y - rad * 0.34,
                (rad * 0.16).max(2.0),
                [255, 255, 255, 110],
            );

            let txt = p.units.to_string();
            let fsz = if p.units >= 100 {
                11
            } else if rad >= 16.5 {
                13
            } else {
                12
            };
            self.draw_text_outlined(
                dst,
                &txt,
                p.x,
                p.y + (fsz as f32) * 0.35,
                fsz,
                [255, 255, 255, 255],
            );
        }

        for bolt in &sim.bolts {
            let stamp = &self.bolt_stamps[bolt.faction as usize];
            blit_sprite_raw(
                dst,
                stamp,
                bolt.x as i32 - (stamp.w as i32) / 2,
                bolt.y as i32 - (stamp.h as i32) / 2,
            );
        }
        for beam in &sim.lab_beams {
            let p = (beam.t / beam.duration).clamp(0.0, 1.0);
            let fade = 1.0 - p * p;
            let c = beam.weapon.fume_rgb();
            draw_lab_laser_beam(dst, beam.x1, beam.y1, beam.x2, beam.y2, c, fade);
        }
        for sp in &sim.splashes {
            let p = (sp.t / sp.duration).clamp(0.0, 1.0);

            // Send release: encoded as a negative max_radius so the effect enum does
            // not have to grow. It is an *inward* collapse -- the jelly visibly
            // squeezes the slime out -- where a capture is an outward bloom.
            if sp.max_radius < 0.0 {
                let c = sp.faction.palette().1;
                let base = -sp.max_radius;
                let r = 6.0 + base * (1.0 - p) * (1.0 - p);
                let a = ((1.0 - p) * 190.0) as u8;
                stroke_circle_aa(dst, sp.x, sp.y, r, 2.6 * (1.0 - p), [c[0], c[1], c[2], a]);
                // Three droplets leaning toward the target. The direction comes from
                // the packet this release spawned (its velocity is already the launch
                // direction), which is why no extra field is needed on the effect.
                let dir = sim
                    .packets
                    .iter()
                    .find(|pk| {
                        pk.faction == sp.faction && (pk.x - sp.x).hypot(pk.y - sp.y) < 90.0
                    })
                    .map(|pk| (pk.vx, pk.vy));
                if let Some((dx, dy)) = dir {
                    let d = (dx * dx + dy * dy).sqrt().max(1.0);
                    for k in 0..3 {
                        let t = (p * 1.4 + k as f32 * 0.18).min(1.0);
                        let travel = base * 0.5 * t;
                        let rr = (3.2 * (1.0 - t)).max(0.9);
                        fill_circle_aa(
                            dst,
                            sp.x + (dx / d) * travel,
                            sp.y + (dy / d) * travel,
                            rr,
                            [c[0], c[1], c[2], ((1.0 - t) * 210.0) as u8],
                        );
                    }
                }
                continue;
            }
            // Overshoot then settle. A linear `r = 10 + R*p` ring reads as a progress
            // bar; a capture should read as something *happening*. `ease_out_back`
            // pushes past the target radius and eases back, which is the cheapest way
            // to make the same three draw calls feel like an impact.
            //
            // Impact splashes (max_radius >= 50) get the full overshoot; chip damage
            // stays linear so a long fight does not turn into confetti.
            let impact = sp.max_radius >= 50.0;
            let e = if impact {
                let c1 = 1.70158f32;
                let c3 = c1 + 1.0;
                let x = p - 1.0;
                1.0 + c3 * x * x * x + c1 * x * x
            } else {
                p
            };
            let r = 10.0 + sp.max_radius * e;
            // Alpha uses the un-overshot p so the ring still fades out, not in.
            let a = ((1.0 - p) * 205.0) as u8;
            let c = sp.faction.palette().1;
            stroke_circle_aa(
                dst,
                sp.x,
                sp.y,
                r,
                // Impact rings are fatter at birth and thin as they bloom.
                if impact {
                    2.4 + 3.6 * (1.0 - p)
                } else {
                    3.0 * (1.0 - p * 0.5)
                },
                [c[0], c[1], c[2], a],
            );
            if impact {
                // Second, wider and fainter ring on a slight delay: the double-ring
                // is what sells "pop" at 60 fps without adding particles.
                let lag = (p - 0.14).max(0.0) / 0.86;
                if lag > 0.0 {
                    let r2 = 8.0 + sp.max_radius * 1.16 * lag;
                    let a2 = ((1.0 - lag) * 110.0) as u8;
                    stroke_circle_aa(dst, sp.x, sp.y, r2, 2.0, [c[0], c[1], c[2], a2]);
                }
                // Warm core flash, only in the first third of the effect.
                if p < 0.34 {
                    let fa = ((1.0 - p / 0.34) * 120.0) as u8;
                    fill_circle_aa(dst, sp.x, sp.y, 18.0 * (1.0 - p), [255, 246, 210, fa]);
                }
            }
            // Radial flying slime droplets for lively organic splat feedback
            for k in 0..6 {
                let ang = (k as f32) * (PI / 3.0) + (sp.x * 0.03);
                let dr = r * 0.92;
                let drop_r = (3.4 * (1.0 - p * 0.7)).max(1.2);
                fill_circle_aa(
                    dst,
                    sp.x + ang.cos() * dr,
                    sp.y + ang.sin() * dr,
                    drop_r,
                    [c[0], c[1], c[2], a],
                );
            }
        }

        // Full-screen spell flash. Drawn *after* the board so it affects everything in
        // play, and before the HUD so the readouts sit on top of the tint rather than
        // under it -- a player deciding where to cast must still be able to read every
        // building's count while the screen is lit.
        if let Some((col, a)) = sim.spell_flash() {
            fill_rect_blend(
                dst,
                0,
                0,
                W_USIZE as i32,
                H_USIZE as i32,
                [col[0], col[1], col[2], a],
            );
            // Vignette so the tint feels like light falling on the board rather than a
            // flat colour filter laid over it. Cheap: four edge bands, no per-pixel pass.
            let v = (a as u32 * 3 / 5) as u8;
            let band = 74;
            let (vw, vh) = (W_USIZE as i32, H_USIZE as i32);
            fill_rect_blend(dst, 0, 0, vw, band, [col[0], col[1], col[2], v]);
            fill_rect_blend(dst, 0, vh - band, vw, band, [col[0], col[1], col[2], v]);
            fill_rect_blend(dst, 0, 0, band, vh, [col[0], col[1], col[2], v]);
            fill_rect_blend(dst, vw - band, 0, band, vh, [col[0], col[1], col[2], v]);
        }

        if sim.mode == StageMode::InteractiveArena && sim.selected_ids.len() == 1 {
            if let Some(sel) = sim.selected_id {
                self.draw_radial_menu(dst, sim, sel);
            }
        }

        if let Some((x0, y0, x1, y1)) = sim.marquee_rect() {
            fill_rect_blend(
                dst,
                x0 as i32,
                y0 as i32,
                (x1 - x0) as i32,
                (y1 - y0) as i32,
                [60, 185, 255, 42],
            );
            stroke_rect_aa(
                dst,
                x0 as i32,
                y0 as i32,
                (x1 - x0) as i32,
                (y1 - y0) as i32,
                [120, 224, 255, 230],
            );
        }

        for tg in &sim.tags {
            let p = (tg.t / tg.duration).clamp(0.0, 1.0);
            let a = ((1.0 - p) * 255.0) as u8;
            self.draw_text_outlined(
                dst,
                &tg.text,
                tg.x,
                tg.y,
                15,
                [tg.color[0], tg.color[1], tg.color[2], a],
            );
        }
    }
}
