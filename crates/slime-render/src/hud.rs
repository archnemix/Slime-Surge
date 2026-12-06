use slime_core::levels::{is_demo_level, LevelAi, LevelKind, CAMPAIGN_LEVELS};
use slime_core::{
    BonusKind, Faction, GeneratorKind, LabWeapon, RadialAction, SimState, StageMode, VatTheme,
    CANVAS_H, CANVAS_W,
};

use crate::assets::{
    cached_thumb_backdrop, CachedGlyph, H_USIZE, THUMB_CACHE_H, THUMB_CACHE_W, W_USIZE,
};
use crate::canvas2d::{
    apply_level_organic_shapes, blend_px, draw_line_aa, fill_circle_aa, fill_rect_blend,
    fill_rounded_rect_aa, stroke_arc_aa, stroke_circle_aa, stroke_rounded_rect_aa,
};
use crate::Renderer;

/// Every glyph size the HUD can ask for.
///
/// A size that is *missing* here does not fall back to another size: `draw_text_*`
/// skips characters it has no cached glyph for, so the text silently does not
/// appear. That is exactly what happened to the narrator bubble's 9 px header,
/// which is why the list is a single `const` shared by the prewarm loop and the
/// font test rather than two hand-maintained copies.
pub(crate) const PREWARM_SIZES: &[u16] = &[9, 10, 11, 12, 13, 15, 17, 19, 22, 30];

/// Every glyph character the HUD can ask for: printable ASCII plus the three
/// symbols the UI actually uses (`·` U+00B7, `★` U+2605, `↑` U+2191).
pub(crate) const PREWARM_CHARS: &[char] = &[
    ' ', '!', '"', '#', '$', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.', '/', '0', '1',
    '2', '3', '4', '5', '6', '7', '8', '9', ':', ';', '<', '=', '>', '?', '@', 'A', 'B', 'C',
    'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U',
    'V', 'W', 'X', 'Y', 'Z', '[', '\\', ']', '^', '_', '`', 'a', 'b', 'c', 'd', 'e', 'f', 'g',
    'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y',
    'z', '{', '|', '}', '~', '\u{00B7}', '\u{2605}', '\u{2191}',
];

/// How much diagnostic HUD to draw.
///
/// Jelly Go's in-game HUD is **two things**: the faction share bar and the numbers
/// on the jellies. Ours had grown to nine (lesson chip, 4-field stat pill, DEF
/// pill, name label, timer, boost badges), which is both a fidelity problem and a
/// legibility problem — see `docs/audit/VISUAL_COMPARISON.md` V-1 and issue #1.
///
/// `Clean` is the shipping presentation. `Diagnostic` restores every pill and is
/// toggled at runtime (F3) so development does not lose the information.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudMode {
    Clean,
    Diagnostic,
}

impl HudMode {
    #[inline]
    pub fn diagnostic(self) -> bool {
        matches!(self, HudMode::Diagnostic)
    }
}

pub(crate) fn fmt_rate(v: f32) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{}", v.round() as i32)
    } else {
        format!("{:.1}", v)
    }
}

impl Renderer {
    pub(crate) fn prewarm_glyphs(&mut self) {
        for &sz in PREWARM_SIZES {
            for &ch in PREWARM_CHARS {
                let (metrics, bitmap) = self.font.rasterize(ch, sz as f32);
                self.glyphs.insert((ch, sz), CachedGlyph { metrics, bitmap });
            }
        }
        // `draw_generator` asks for a boss count at 21 px, but 21 is not in
        // PREWARM_SIZES -- and draw_text_left skips any glyph whose size was never
        // rasterized, so a boss garrison count renders blank rather than small. Adding
        // the size is the fix; rasterizing one extra glyph run at startup is free
        // against a 2 ms frame, and the table then covers every call site.
        for &ch in PREWARM_CHARS {
            let (metrics, bitmap) = self.font.rasterize(ch, 21.0);
            self.glyphs.insert((ch, 21), CachedGlyph { metrics, bitmap });
        }
    }

    pub(crate) fn draw_comic_cloud_tag(&self, dst: &mut [u8], cx: f32, cy: f32, msg: &str) {
        let tw = (self.measure_text(msg, 11) + 22.0).round() as i32;
        let x0 = (cx as i32 - tw / 2).clamp(8, W_USIZE as i32 - tw - 8);
        let y0 = (cy as i32 - 12).max(42);
        fill_rounded_rect_aa(dst, x0 - 1, y0 + 2, tw + 2, 24, 12, [12, 24, 38, 90]);
        fill_rounded_rect_aa(dst, x0, y0, tw, 24, 12, [252, 254, 255, 246]);
        stroke_rounded_rect_aa(dst, x0, y0, tw, 24, 12, [20, 42, 64, 235]);
        self.draw_text_centered(
            dst,
            msg,
            x0 as f32 + tw as f32 * 0.5,
            y0 as f32 + 16.0,
            11,
            [16, 48, 86, 255],
            false,
        );
    }

    pub(crate) fn draw_radial_menu(&self, dst: &mut [u8], sim: &SimState, sel_id: usize) {
        let Some(g) = sim.generators.get(sel_id) else {
            return;
        };
        let btns = sim.radial_buttons_for(sel_id);
        if btns.is_empty() {
            return;
        }
        let scale = sim.radial_anim.clamp(0.05, 1.0);
        stroke_circle_aa(dst, g.x, g.y, 56.0 * scale, 1.8, [255, 255, 255, 175]);

        for (idx, btn) in btns.iter().enumerate() {
            let is_btn_hovered = sim.hovered_radial == Some(idx);
            let hover_mul = if is_btn_hovered { 1.15 } else { 1.0 };
            let bx = g.x + (btn.x - g.x) * scale;
            let by = g.y + (btn.y - g.y) * scale;
            let r = (btn.radius + 3.5) * scale * hover_mul;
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
                    let bg = if btn.enabled {
                        [18, 40, 62, 242]
                    } else {
                        [42, 50, 60, 200]
                    };
                    (bg, [c[0], c[1], c[2], if btn.enabled { 255 } else { 125 }])
                }
                RadialAction::CancelWeapon => ([206, 38, 54, 248], [255, 202, 210, 255]),
                RadialAction::BuildBarracks => {
                    let bg = if btn.enabled {
                        [24, 86, 162, 242]
                    } else {
                        [44, 52, 62, 200]
                    };
                    (
                        bg,
                        if btn.enabled {
                            [135, 224, 255, 255]
                        } else {
                            [130, 146, 158, 140]
                        },
                    )
                }
                RadialAction::BuildFort => {
                    let bg = if btn.enabled {
                        [176, 102, 24, 242]
                    } else {
                        [44, 52, 62, 200]
                    };
                    (
                        bg,
                        if btn.enabled {
                            [255, 216, 118, 255]
                        } else {
                            [130, 146, 158, 140]
                        },
                    )
                }
                RadialAction::BuildLab => {
                    let bg = if btn.enabled {
                        [26, 134, 88, 242]
                    } else {
                        [44, 52, 62, 200]
                    };
                    (
                        bg,
                        if btn.enabled {
                            [132, 252, 185, 255]
                        } else {
                            [130, 146, 158, 140]
                        },
                    )
                }
            };
            fill_circle_aa(dst, bx, by + 1.5, r + 1.5, [12, 20, 30, 140]);
            if is_btn_hovered {
                fill_circle_aa(dst, bx, by, r + 5.0, [255, 248, 175, 58]);
                stroke_circle_aa(dst, bx, by, r + 4.0, 1.8, [255, 255, 255, 225]);
            }
            fill_circle_aa(dst, bx, by, r, bg);
            fill_circle_aa(
                dst,
                bx,
                by - r * 0.34,
                r * 0.56,
                [255, 255, 255, if is_btn_hovered { 85 } else if btn.enabled { 56 } else { 20 }],
            );
            stroke_circle_aa(dst, bx, by, r, if is_btn_hovered { 3.0 } else { 2.5 }, if is_btn_hovered { [255, 255, 255, 255] } else { rim });

            let fg = if btn.enabled {
                [255, 255, 255, 255]
            } else {
                [175, 188, 198, 220]
            };
            let cost_s = format!("-{}", btn.cost);
            if btn.action == RadialAction::CancelWeapon {
                draw_line_aa(dst, bx - 6.0, by - 9.0, bx + 6.0, by + 3.0, 2.8, [255, 255, 255, 255]);
                draw_line_aa(dst, bx + 6.0, by - 9.0, bx - 6.0, by + 3.0, 2.8, [255, 255, 255, 255]);
                self.draw_text_centered(dst, "Cancel", bx, by + 14.0, 10, [255, 240, 240, 255], false);
            } else if btn.action == RadialAction::Upgrade {
                self.draw_text_outlined(
                    dst,
                    "\u{2191}",
                    bx,
                    by - 1.0,
                    17,
                    [255, 255, 255, fg[3]],
                );
                self.draw_text_outlined(
                    dst,
                    &cost_s,
                    bx,
                    by + 14.0,
                    12,
                    [255, 248, 185, fg[3]],
                );
            } else if btn.action == RadialAction::BuildLab {
                // A Lab is the *powers* building, but its build button was a plain green
                // disc with the word "Lab" -- nothing said it unlocks spells. Draw the
                // three spell pips (cyan freeze / green infect / pink capture) on the
                // button so the payoff is visible before you spend 10 units.
                let cy = by - 6.0;
                let pips = [
                    (LabWeapon::Freeze, -7.0f32),
                    (LabWeapon::Infect, 0.0),
                    (LabWeapon::Capture, 7.0),
                ];
                for (w, ox) in pips {
                    let c = w.fume_rgb();
                    fill_circle_aa(
                        dst,
                        bx + ox,
                        cy,
                        3.1,
                        [c[0], c[1], c[2], if btn.enabled { 255 } else { 120 }],
                    );
                    fill_circle_aa(
                        dst,
                        bx + ox,
                        cy,
                        1.2,
                        [255, 255, 255, if btn.enabled { 235 } else { 90 }],
                    );
                }
                // Flask neck, so the three pips read as a potion rather than dots.
                draw_line_aa(dst, bx, cy - 3.4, bx, cy - 6.6, 2.0, [255, 255, 255, fg[3]]);
                self.draw_text_centered(dst, btn.title, bx, by + 6.0, 10, fg, false);
                self.draw_text_centered(
                    dst,
                    &cost_s,
                    bx,
                    by + 16.0,
                    10,
                    [255, 224, 110, fg[3]],
                    false,
                );
            } else if let RadialAction::ChargeWeapon(w) = btn.action {
                let wc = w.fume_rgb();
                let iy = by - 7.0;
                match w {
                    LabWeapon::Freeze => {
                        for k in 0..3 {
                            let a = (k as f32) * (std::f32::consts::PI / 3.0);
                            draw_line_aa(
                                dst,
                                bx - a.cos() * 6.5,
                                iy - a.sin() * 6.5,
                                bx + a.cos() * 6.5,
                                iy + a.sin() * 6.5,
                                1.8,
                                [wc[0], wc[1], wc[2], fg[3]],
                            );
                        }
                    }
                    LabWeapon::Infect => {
                        fill_circle_aa(dst, bx - 3.0, iy + 1.0, 2.8, [wc[0], wc[1], wc[2], fg[3]]);
                        fill_circle_aa(dst, bx + 3.0, iy + 1.0, 2.8, [wc[0], wc[1], wc[2], fg[3]]);
                        fill_circle_aa(dst, bx, iy - 3.5, 2.8, [wc[0], wc[1], wc[2], fg[3]]);
                    }
                    LabWeapon::Capture => {
                        draw_line_aa(dst, bx - 6.5, iy, bx + 6.5, iy, 2.2, [wc[0], wc[1], wc[2], fg[3]]);
                        draw_line_aa(dst, bx, iy - 6.5, bx, iy + 6.5, 2.2, [wc[0], wc[1], wc[2], fg[3]]);
                        fill_circle_aa(dst, bx, iy, 2.6, [255, 255, 255, fg[3]]);
                    }
                }
                self.draw_text_centered(dst, btn.title, bx, by + 4.5, 10, fg, false);
                self.draw_text_centered(
                    dst,
                    &cost_s,
                    bx,
                    by + 15.0,
                    10,
                    [255, 224, 110, fg[3]],
                    false,
                );
            } else {
                let sub = match btn.action {
                    RadialAction::BuildBarracks => "+0.4/s",
                    RadialAction::BuildFort => "x2 DEF",
                    RadialAction::BuildLab => "Powers",
                    _ => "",
                };
                if sub.is_empty() {
                    self.draw_text_centered(dst, btn.title, bx, by - 1.0, 11, fg, false);
                    self.draw_text_centered(
                        dst,
                        &cost_s,
                        bx,
                        by + 11.0,
                        11,
                        [255, 224, 110, fg[3]],
                        false,
                    );
                } else {
                    self.draw_text_centered(dst, btn.title, bx, by - 5.5, 10, fg, false);
                    self.draw_text_centered(
                        dst,
                        &cost_s,
                        bx,
                        by + 5.5,
                        11,
                        [255, 224, 110, fg[3]],
                        false,
                    );
                    self.draw_text_centered(
                        dst,
                        sub,
                        bx,
                        by + 15.0,
                        10,
                        [160, 252, 198, fg[3]],
                        false,
                    );
                }
            }
        }

        // Live Stat-Delta / Action Preview Card when hovering a radial menu button (_-FN.as / _-DA)
        if let Some(h_idx) = sim.hovered_radial {
            if let Some(hbtn) = btns.get(h_idx) {
                if let Some((head, detail)) = sim.preview_radial_delta(sel_id, hbtn.action) {
                    let w1 = self.measure_text(head, 11);
                    let w2 = self.measure_text(&detail, 10);
                    let pw = (w1.max(w2) + 24.0).round().max(170.0) as i32;
                    let ph = 36;
                    let prefer_below = g.y < 145.0;
                    let py0 = if prefer_below {
                        (g.y as i32 + 86).min(538)
                    } else {
                        (g.y as i32 - 122).max(40)
                    };
                    let px0 = (g.x as i32 - pw / 2).clamp(12, W_USIZE as i32 - pw - 12);
                    let border_col = match hbtn.action {
                        RadialAction::Upgrade => [255, 214, 72, 240],
                        RadialAction::CancelWeapon => [255, 110, 124, 240],
                        RadialAction::ChargeWeapon(w) => {
                            let c = w.fume_rgb();
                            [c[0], c[1], c[2], 240]
                        }
                        _ => [118, 224, 255, 240],
                    };
                    fill_rounded_rect_aa(dst, px0, py0 + 2, pw, ph, 10, [6, 12, 20, 120]);
                    fill_rounded_rect_aa(dst, px0, py0, pw, ph, 10, [14, 24, 38, 236]);
                    stroke_rounded_rect_aa(dst, px0, py0, pw, ph, 10, border_col);
                    self.draw_text_centered(
                        dst,
                        head,
                        px0 as f32 + pw as f32 * 0.5,
                        py0 as f32 + 14.0,
                        11,
                        border_col,
                        false,
                    );
                    self.draw_text_centered(
                        dst,
                        &detail,
                        px0 as f32 + pw as f32 * 0.5,
                        py0 as f32 + 28.0,
                        10,
                        [224, 244, 255, 250],
                        false,
                    );
                }
            }
        }
    }

    pub(crate) fn draw_hud(
        &self,
        dst: &mut [u8],
        sim: &SimState,
        is_single_zoom: bool,
        mode: HudMode,
    ) {
        // CLEAN (shipping): only what the original has plus what the player needs
        //   -> the faction share bar, the numbers on the jellies, and (during the
        //   first two lessons) the narrator bubble.
        // DIAGNOSTIC (F3): every pill, the inspector line, the timer, boost badges.
        if let HudMode::Clean = mode {
            self.draw_share_bar(dst, sim);
            // The narrator is gameplay, not diagnostics: a lesson hint has to be
            // visible in the shipping HUD or the tutorial is simply not there.
            if let Some(tut) = &sim.tutorial {
                if let Some(msg) = tut.message() {
                    self.draw_professor_jelly_banner(
                        dst,
                        tut.level,
                        tut.double_click_warn > 0.0,
                        msg,
                    );
                }
            }
            return;
        }
        let badge = match sim.mode {
            StageMode::InteractiveArena if is_demo_level(sim.current_level) => {
                format!("DEMO · LESSON {} · {}", sim.current_level, sim.theme.name())
            }
            StageMode::InteractiveArena => {
                format!("BATTLE · MAP {} · {}", sim.current_level, sim.theme.name())
            }
            StageMode::GeneratorFillLab if is_single_zoom => format!(
                "UNIT LAB · {} {} L{}",
                sim.tester_faction.name(),
                sim.unit_focus.unwrap().label(),
                sim.tester_level
            ),
            StageMode::GeneratorFillLab => format!("DEMO · UNIT MATRIX · {}", sim.theme.name()),
            StageMode::FactionsShowcase => "DEMO · ALL FACTIONS & BOSS".to_string(),
            _ => "SLIME SURGE".to_string(),
        };
        let bw = (self.measure_text(&badge, 11) + 20.0).round().max(154.0) as i32;
        fill_rounded_rect_aa(dst, 14, 11, bw, 24, 11, [14, 26, 40, 168]);
        stroke_rounded_rect_aa(dst, 14, 11, bw, 24, 11, [255, 255, 255, 125]);
        self.draw_text_left(dst, &badge, 24.0, 27.0, 11, [245, 252, 255, 255]);

        let inspect_id = sim.hovered_id.or_else(|| {
            if sim.selected_ids.len() == 1 {
                sim.selected_id
            } else {
                None
            }
        });
        if sim.mode == StageMode::InteractiveArena {
            if let Some(gid) = inspect_id {
                if let Some(g) = sim.generators.get(gid) {
                    let st = sim.effective_stats(g);
                    let extra = if g.faction != Faction::Blue && g.faction != Faction::Neutral {
                        if let Some(ai_desc) = sim.describe_faction_ai(g.faction) {
                            if let Some(tgt) = sim.describe_faction_target(g.faction) {
                                format!("  ·  AI: {} (Focus: {})", ai_desc, tgt.name())
                            } else {
                                format!("  ·  AI: {}", ai_desc)
                            }
                        } else {
                            String::new()
                        }
                    } else {
                        // While a Lab is brewing or loaded, the bar names the spell and
                        // what it costs. Pro games never make you remember what you
                        // queued; the HUD says it back to you, in the spell's colour.
                        match (g.lab_charge, g.lab_ready) {
                            // lab_charge is (weapon, elapsed, total); show the real
                            // percentage so the bar answers "how long left?".
                            (Some((w, t, total)), _) => {
                                let pct = if total > 0.0 {
                                    (100.0 * (t / total)).clamp(0.0, 100.0) as i32
                                } else {
                                    0
                                };
                                format!("  ·  BREWING {} {}%", w.label().to_uppercase(), pct)
                            }
                            (_, Some(w)) => {
                                format!("  ·  {} READY -{}", w.label().to_uppercase(), w.cost())
                            }
                            _ => match g.kind.next_upgrade_cost(g.level) {
                                Some(c) => format!("  ·  Upgrade -{}", c),
                                None if g.kind == GeneratorKind::House => {
                                    "  ·  Click to Morph".to_string()
                                }
                                None => "  ·  MAX TIER".to_string(),
                            },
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
                    let iw = (self.measure_text(&txt, 11) + 28.0)
                        .round()
                        .clamp(250.0, avail as f32) as i32;
                    let ix = left_lim + (avail - iw) / 2;
                    fill_rounded_rect_aa(dst, ix, 11, iw, 24, 11, [14, 26, 40, 196]);
                    // The status dot carries the *spell* colour whenever one is brewing
                    // or loaded, so the bar, the radial icon, the beam and the screen
                    // flash all agree on blue/green/pink. Otherwise it is the faction
                    // colour as before.
                    let spell = g.lab_ready.or(g.lab_charge.map(|(w, _, _)| w));
                    let fc = match spell {
                        Some(w) => w.fume_rgb(),
                        None => g.faction.palette().1,
                    };
                    stroke_rounded_rect_aa(dst, ix, 11, iw, 24, 11, [fc[0], fc[1], fc[2], 195]);
                    fill_circle_aa(dst, ix as f32 + 12.0, 23.0, 4.5, [fc[0], fc[1], fc[2], 255]);
                    self.draw_text_centered(
                        dst,
                        &txt,
                        ix as f32 + iw as f32 * 0.5 + 5.0,
                        27.0,
                        11,
                        [245, 252, 255, 255],
                        false,
                    );
                }
            }

            // No allocation: stack buffer + borrow. "MM:SS" is at most 5 bytes.
            let mut t_buf = [0u8; 8];
            let t_str: &str = clock_str(&mut t_buf, sim.time);
            fill_rounded_rect_aa(dst, 936, 11, 74, 24, 11, [14, 26, 40, 168]);
            stroke_rounded_rect_aa(dst, 936, 11, 74, 24, 11, [255, 255, 255, 125]);
            self.draw_text_centered(dst, t_str, 973.0, 27.0, 12, [255, 255, 255, 255], false);

            let active_boosts = sim.active_bonus_badges();
            for (bi, (fac, bkind, rem, dur)) in active_boosts.iter().take(2).enumerate() {
                let py = 602;
                let px = 14 + (bi as i32) * 112;
                let pw = 108;
                let ph = 23;
                let fcol = fac.palette().1;
                let bcol = bkind.rgb();
                fill_rounded_rect_aa(dst, px, py, pw, ph, 10, [14, 26, 40, 212]);
                stroke_rounded_rect_aa(
                    dst,
                    px,
                    py,
                    pw,
                    ph,
                    10,
                    [fcol[0], fcol[1], fcol[2], 205],
                );
                let cx = px as f32 + 13.0;
                let cy = py as f32 + 11.5;
                fill_circle_aa(dst, cx, cy, 8.0, [24, 38, 54, 255]);
                stroke_arc_aa(
                    dst,
                    cx,
                    cy,
                    7.6,
                    (*rem / dur.max(1.0)).clamp(0.0, 1.0),
                    [bcol[0], bcol[1], bcol[2], 255],
                );
                match bkind {
                    BonusKind::Speed => {
                        draw_line_aa(dst, cx + 1.5, cy - 4.0, cx - 2.0, cy, 1.7, [bcol[0], bcol[1], bcol[2], 255]);
                        draw_line_aa(dst, cx - 2.0, cy, cx + 2.0, cy, 1.5, [255, 255, 255, 255]);
                        draw_line_aa(dst, cx + 2.0, cy, cx - 1.5, cy + 4.0, 1.7, [bcol[0], bcol[1], bcol[2], 255]);
                    }
                    BonusKind::Defense => {
                        draw_line_aa(dst, cx - 3.2, cy - 2.5, cx + 3.2, cy - 2.5, 2.0, [bcol[0], bcol[1], bcol[2], 255]);
                        draw_line_aa(dst, cx - 2.5, cy, cx + 2.5, cy, 2.0, [bcol[0], bcol[1], bcol[2], 255]);
                        draw_line_aa(dst, cx, cy - 3.0, cx, cy + 3.5, 2.2, [255, 255, 255, 240]);
                    }
                    BonusKind::Production => {
                        draw_line_aa(dst, cx - 3.2, cy, cx + 3.2, cy, 2.0, [bcol[0], bcol[1], bcol[2], 255]);
                        draw_line_aa(dst, cx, cy - 3.2, cx, cy + 3.2, 2.0, [bcol[0], bcol[1], bcol[2], 255]);
                    }
                }
                let btxt = format!("{} {}s", bkind.label(), rem.ceil() as i32);
                self.draw_text_left(
                    dst,
                    &btxt,
                    cx + 11.0,
                    py as f32 + 15.5,
                    10,
                    [245, 252, 255, 255],
                );
            }
        }

        self.draw_share_bar(dst, sim);


        if sim.mode == StageMode::InteractiveArena {
            if sim.paused {
                fill_rounded_rect_aa(dst, 456, 40, 112, 24, 11, [16, 26, 42, 228]);
                stroke_rounded_rect_aa(dst, 456, 40, 112, 24, 11, [255, 214, 96, 235]);
                self.draw_text_centered(dst, "PAUSED", 512.0, 56.5, 12, [255, 232, 138, 255], false);
            }

            // Contextual floating mini card next to hovered building (action math when aiming, or _-FN stats!)
            if sim.hovered_radial.is_none() {
                if let Some(hid) = sim.hovered_id {
                    let show_hover_card = !(sim.selected_ids.len() == 1 && sim.selected_id == Some(hid));
                    if show_hover_card {
                        if let Some(hg) = sim.generators.get(hid) {
                            let st = sim.effective_stats(hg);
                            let aiming = !sim.selected_ids.is_empty() && !sim.selected_ids.contains(&hid) && sim.pending_weapon.is_none();
                            let (line1, line2, border_col, txt_col) = if aiming {
                                let send_total: i32 = sim
                                    .selected_ids
                                    .iter()
                                    .filter_map(|&sid| sim.generators.get(sid))
                                    .map(|sg| (sg.units / 2).max(1))
                                    .sum();
                                if hg.faction == Faction::Blue {
                                    (
                                        format!("REINFORCE +{}", send_total),
                                        format!("{} -> {}/{}", hg.units, hg.units + send_total, st.cap),
                                        [105, 232, 255, 245],
                                        [185, 246, 255, 255],
                                    )
                                } else {
                                    let eff_def = (hg.units as f32 * st.def).round() as i32;
                                    let win = send_total > eff_def;
                                    let tag = if win { "CAPTURE WIN!" } else { "HEAVY DEF!" };
                                    (
                                        format!("SEND {} -> vs {} ({})", send_total, hg.units, tag),
                                        format!("Def x{:.1}  ·  Eff {}", st.def, eff_def),
                                        if win { [112, 246, 168, 245] } else { [255, 164, 108, 245] },
                                        if win { [170, 255, 200, 255] } else { [255, 212, 170, 255] },
                                    )
                                }
                            } else {
                                let is_boosted = hg.faction != Faction::Neutral && {
                                    let b = sim.boosts[hg.faction as usize];
                                    b.prod_rem > 0.0 || b.defense_rem > 0.0 || b.speed_rem > 0.0
                                };
                                let status_s = if hg.frozen {
                                    "FROZEN"
                                } else if hg.infected {
                                    "INFECTED"
                                } else if is_boosted {
                                    "BOOSTED"
                                } else {
                                    hg.faction.name()
                                };
                                let l1 = format!("{} {} L{}", status_s, hg.kind.label(), hg.level);
                                let l2 = format!("+{}/s  ·  {}/{}  ·  x{:.1}", fmt_rate(st.prod), hg.units, st.cap, st.def);
                                let fc = if hg.frozen {
                                    [148, 232, 255, 245]
                                } else if hg.infected {
                                    [148, 246, 78, 245]
                                } else if is_boosted {
                                    [112, 252, 162, 245]
                                } else {
                                    let c = hg.faction.palette().1;
                                    [c[0], c[1], c[2], 235]
                                };
                                (l1, l2, fc, [242, 250, 255, 255])
                            };
                            let w1 = self.measure_text(&line1, 11);
                            let w2 = self.measure_text(&line2, 10);
                            let pw = (w1.max(w2) + 22.0).round().max(128.0) as i32;
                            let ph = 34;
                            let prefer_below = hg.y < 110.0;
                            let py0 = if prefer_below {
                                (hg.y + hg.hit_radius() + 18.0) as i32
                            } else {
                                (hg.y - hg.hit_radius() - 46.0).max(40.0) as i32
                            };
                            let px0 = (hg.x as i32 - pw / 2).clamp(10, W_USIZE as i32 - pw - 10);
                            fill_rounded_rect_aa(dst, px0, py0 + 2, pw, ph, 9, [6, 12, 20, 110]);
                            fill_rounded_rect_aa(dst, px0, py0, pw, ph, 9, [14, 24, 38, 232]);
                            stroke_rounded_rect_aa(dst, px0, py0, pw, ph, 9, border_col);
                            self.draw_text_centered(
                                dst,
                                &line1,
                                px0 as f32 + pw as f32 * 0.5,
                                py0 as f32 + 13.5,
                                11,
                                border_col,
                                false,
                            );
                            self.draw_text_centered(
                                dst,
                                &line2,
                                px0 as f32 + pw as f32 * 0.5,
                                py0 as f32 + 27.0,
                                10,
                                txt_col,
                                false,
                            );
                        }
                    }
                }
            }

            if let Some(tut) = &sim.tutorial {
                if let Some(msg) = tut.message() {
                    self.draw_professor_jelly_banner(dst, tut.level, tut.double_click_warn > 0.0, msg);
                }
            }
        }
    }

    /// The narrator's hint. **Deliberately not the original's tutorial band.**
    ///
    /// Jelly Go's lesson HUD is a full-width (680x66) blue rounded letterbox pinned
    /// to the bottom centre with the professor's portrait *inside* it on the right.
    /// Ours was built as a direct transposition of that, which is the single most
    /// copy-exposed screen in the build (issue #1, VISUAL_COMPARISON V-1).
    ///
    /// This is a *speech bubble* instead: a narrow (max 430 px) rounded card lifted
    /// clear of the bottom edge, with a tail pointing at a small portrait that sits
    /// **outside** the card to its left, in a warm charcoal/paper palette rather
    /// than the original's blue. Every axis the issue names -- position, proportion,
    /// colour, wording pattern -- is changed, while the information is identical.
    fn draw_professor_jelly_banner(&self, dst: &mut [u8], level: u8, is_warn: bool, msg: &str) {
        // Wrap first, then size the card to the wrapped text.
        //
        // The longest hint is 71 chars, which is 505 px at 12 px -- wider than any
        // bubble should be, and it would run straight out of a clamped card. A
        // single wrapping pass at the widest word boundary that fits is enough: no
        // hint needs three lines.
        const TEXT_MAX: f32 = 396.0;
        let (line1, line2) = wrap_two(msg, |t| self.measure_text(t, 12), TEXT_MAX);
        let tw = self
            .measure_text(&line1, 12)
            .max(if line2.is_empty() { 0.0 } else { self.measure_text(&line2, 12) });
        let cw = (tw + 34.0).round().clamp(300.0, 430.0) as i32;
        // One line: 54 px. Two lines: 70 px. Nothing more.
        let ch = if line2.is_empty() { 54 } else { 70 };
        // Anchored above the share bar, pushed toward the left-of-centre so it does
        // not sit where the original's band sits (bottom centre).
        let cx0 = 96i32;
        let cy0 = 532i32;
        let tail_h = 11i32;

        // Soft drop shadow, then the card. Charcoal paper, not the original's blue.
        fill_rounded_rect_aa(dst, cx0, cy0 + 4, cw, ch, 14, [6, 10, 16, 120]);
        fill_rounded_rect_aa(dst, cx0, cy0, cw, ch, 14, [38, 44, 56, 246]);
        fill_rounded_rect_aa(dst, cx0 + 5, cy0 + 5, cw - 10, ch - 10, 11, [52, 58, 70, 250]);
        // Gold rule *between* the speaker line and the message, not across either.
        fill_rect_blend(dst, cx0 + 13, cy0 + 24, cw - 26, 1, [214, 176, 92, 110]);
        stroke_rounded_rect_aa(dst, cx0, cy0, cw, ch, 14, [214, 176, 92, 235]);

        // Speaker line, small and left-aligned: "DR. BLOOP" / "DR. BLOOP · TIP".
        // 10 px, not 9: PREWARM_SIZES is the set the renderer can actually draw, and
        // `every_literal_text_size_is_prewarmed` enforces it.
        let (who, who_col) = if is_warn {
            ("DR. BLOOP · TIP", [255, 186, 92, 255])
        } else {
            ("DR. BLOOP", [232, 196, 118, 255])
        };
        self.draw_text_left(dst, who, cx0 as f32 + 13.0, cy0 as f32 + 18.0, 10, who_col);
        // Lesson number as a small right-aligned stamp -- no pill, no badge plate.
        if !is_warn {
            let stamp = format!("LESSON {level}");
            let sw = self.measure_text(&stamp, 10);
            self.draw_text_left(
                dst,
                &stamp,
                (cx0 + cw) as f32 - sw - 13.0,
                cy0 as f32 + 18.0,
                10,
                [148, 158, 176, 255],
            );
        }
        self.draw_text_left(
            dst,
            &line1,
            cx0 as f32 + 13.0,
            cy0 as f32 + 44.0,
            12,
            [246, 244, 238, 255],
        );
        if !line2.is_empty() {
            self.draw_text_left(
                dst,
                &line2,
                cx0 as f32 + 13.0,
                cy0 as f32 + 60.0,
                12,
                [246, 244, 238, 255],
            );
        }

        // Tail: a tapered triangle from the card's lower-left toward the portrait.
        let tx = cx0 as f32 + 34.0;
        let ty = (cy0 + ch) as f32;
        for i in 0..tail_h {
            let w = (7 - i / 2).max(1);
            fill_rect_blend(
                dst,
                tx as i32 - w / 2,
                ty as i32 + i,
                w,
                1,
                [42, 48, 60, 246],
            );
        }
        blend_px(dst, tx as i32 - 3, ty as i32 + tail_h, 214, 176, 92, 200);
        blend_px(dst, tx as i32 + 3, ty as i32 + tail_h, 214, 176, 92, 200);

        // The narrator, small and outside the card, below the tail. Same character
        // design as before (beret, spectacles, walrus moustache) -- it is our own
        // mascot, only the arrangement around it changed.
        let px = cx0 as f32 + 26.0;
        let py = (cy0 + ch + tail_h + 16) as f32;
        fill_circle_aa(dst, px + 1.0, py + 2.0, 15.0, [8, 14, 24, 120]);
        fill_circle_aa(dst, px, py, 14.0, [20, 16, 34, 255]);
        fill_circle_aa(dst, px, py, 12.6, [122, 62, 220, 255]);
        fill_circle_aa(dst, px - 4.0, py - 4.5, 4.8, [186, 138, 255, 190]);
        fill_rounded_rect_aa(dst, (px - 11.0) as i32, (py - 15.0) as i32, 22, 6, 3, [24, 28, 38, 255]);
        fill_circle_aa(dst, px + 2.0, py - 14.0, 7.5, [34, 40, 54, 255]);
        for &ox in &[-4.2f32, 4.2f32] {
            fill_circle_aa(dst, px + ox, py - 2.5, 4.0, [20, 24, 34, 255]);
            fill_circle_aa(dst, px + ox, py - 2.5, 3.0, [248, 252, 255, 255]);
            fill_circle_aa(dst, px + ox - 0.5, py - 2.4, 1.4, [18, 24, 34, 255]);
        }
        draw_line_aa(dst, px - 1.4, py - 2.6, px + 1.4, py - 2.6, 1.3, [20, 24, 34, 255]);
        for &sx in &[-1.0f32, 1.0f32] {
            fill_circle_aa(dst, px + sx * 2.8, py + 3.6, 3.4, [245, 249, 255, 255]);
            fill_circle_aa(dst, px + sx * 6.6, py + 4.7, 2.7, [245, 249, 255, 255]);
        }
    }


    pub(crate) fn draw_victory_overlay(&self, dst: &mut [u8], _sim: &SimState) {
        fill_rounded_rect_aa(dst, 282, 155, 460, 310, 20, [18, 30, 44, 235]);
        stroke_rounded_rect_aa(dst, 282, 155, 460, 310, 20, [115, 240, 185, 230]);
        self.draw_text_centered(
            dst,
            "STAGE COMPLETE!",
            512.0,
            236.0,
            30,
            [130, 255, 195, 255],
            true,
        );
        for star in 0..3 {
            let sx = 442.0 + (star as f32) * 70.0;
            fill_circle_aa(dst, sx, 336.0, 18.0, [255, 218, 66, 250]);
            fill_circle_aa(dst, sx, 336.0, 8.5, [255, 250, 205, 255]);
        }
    }

    pub(crate) fn measure_text(&self, text: &str, size: u16) -> f32 {
        let mut w = 0.0f32;
        for ch in text.chars() {
            if let Some(g) = self.glyphs.get(&(ch, size)) {
                w += g.metrics.advance_width;
            }
        }
        w
    }

    pub(crate) fn draw_text_outlined(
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
        // The halo scales with the type instead of being a fixed 1.2 px, which was 9%
        // of a 13 px numeral but only 4% of a 30 px one. Honest note: this was
        // committed as a fix for "ghosting" that turned out not to exist -- at native
        // resolution (10x crop) the digits were always clean, and the doubling was an
        // artefact of viewing a downscaled screenshot. The change is kept because
        // proportional outlines are right, not because it fixed a visible defect.
        let o = (size as f32 * 0.072).clamp(0.75, 2.0);
        let d = o * 0.75;
        for &(ox, oy) in &[
            (-o, 0.0),
            (o, 0.0),
            (0.0, -o),
            (0.0, o),
            (-d, -d),
            (d, d),
            (d, -d),
            (-d, d),
        ] {
            self.draw_text_left(dst, text, x0 + ox, baseline_y + oy, size, dark);
        }
        self.draw_text_left(dst, text, x0, baseline_y, size, rgba);
    }

    pub(crate) fn draw_text_centered(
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

    pub(crate) fn draw_text_left(
        &self,
        dst: &mut [u8],
        text: &str,
        start_x: f32,
        baseline_y: f32,
        size: u16,
        rgba: [u8; 4],
    ) {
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
                    dst[di] = ((rgba[0] as u32 * a + dst[di] as u32 * ia + 255) >> 8) as u8;
                    dst[di + 1] = ((rgba[1] as u32 * a + dst[di + 1] as u32 * ia + 255) >> 8) as u8;
                    dst[di + 2] = ((rgba[2] as u32 * a + dst[di + 2] as u32 * ia + 255) >> 8) as u8;
                }
            }
            // Keep the pen fractional and round only when rasterizing. fontdue's
            // `advance_width` is a `usize`, so the old `cursor_x += advance_width`
            // truncated the sub-pixel part of every glyph's advance and let the error
            // accumulate across a run. For this font it is harmless in practice (all
            // ten digits are exactly 1425/2048 em, so the loss is identical for every
            // glyph and nothing drifts), but it is the correct arithmetic and it stops
            // the next font from silently kerning badly.
            cursor_x += g.metrics.advance_width as f32;
        }
    }

    /// The faction share bar: how the board's total garrison is split between
    /// factions, one segment per live faction.
    ///
    /// **Restyled away from the original** (issue #1). Jelly Go's bar is a flat
    /// two-tone red-vs-blue tug-of-war strip with the two counts at either end,
    /// running the full width. Ours is centred and narrower, has a thin light
    /// **coping** inset at the top of each segment rather than a highlight band, is
    /// divided by 2 px **gutters** instead of a hard colour boundary, keeps square
    /// inner corners with rounded outer ends, and labels each segment *inside* it
    /// with a small digit run instead of two large numbers at the ends.
    ///
    /// Same readout function. Position, proportion, silhouette and colour treatment
    /// all differ, which is what the issue's acceptance test asks for: no element
    /// matching on >= 3 of {position, proportion, colour, wording}.
    pub(crate) fn draw_share_bar(&self, dst: &mut [u8], sim: &SimState) {
        if !matches!(
            sim.mode,
            StageMode::InteractiveArena | StageMode::FactionsShowcase
        ) {
            return;
        }

        let bx = 268i32;
        let by = 606i32;
        let bw = 488i32;
        let bh = 16i32;

        // Recessed track: dark well, 1 px inner shadow along the top edge, then a
        // faint rim. The bar reads as inset into the board, not laid on top of it.
        fill_rounded_rect_aa(dst, bx - 4, by - 4, bw + 8, bh + 8, 9, [10, 16, 26, 214]);
        fill_rect_blend(dst, bx - 3, by - 3, bw + 6, 1, [0, 0, 0, 90]);
        stroke_rounded_rect_aa(dst, bx - 4, by - 4, bw + 8, bh + 8, 9, [236, 244, 255, 92]);

        let order = [
            Faction::Blue,
            Faction::Green,
            Faction::Orange,
            Faction::Red,
            Faction::Black,
        ];
        let totals = sim.faction_power_totals();
        let total_sum: f32 = order
            .iter()
            .map(|&f| sim.hud_shares[f as usize])
            .sum::<f32>()
            .max(0.001);
        let active: Vec<Faction> = order
            .into_iter()
            .filter(|&f| sim.hud_shares[f as usize] > 0.002)
            .collect();
        let n = active.len();
        const GUT: i32 = 2;

        let mut cur_x = bx;
        for (idx, &fac) in active.iter().enumerate() {
            let frac = sim.hud_shares[fac as usize] / total_sum;
            let last = idx + 1 == n;
            let seg_w = if last {
                (bx + bw) - cur_x
            } else {
                (bw as f32 * frac).round() as i32
            };
            if seg_w <= 0 {
                continue;
            }
            let c = fac.palette().0;
            let hi = fac.palette().1;

            // Rounded only on the outer right end; square joins at the gutters.
            let r = if last { 7 } else { 0 };
            fill_rounded_rect_aa(dst, cur_x, by, seg_w, bh, r, [c[0], c[1], c[2], 252]);
            fill_rect_blend(
                dst,
                cur_x + 1,
                by + 1,
                (seg_w - 2).max(1),
                3,
                [hi[0], hi[1], hi[2], 175],
            );
            fill_rect_blend(dst, cur_x, by + bh - 4, seg_w, 4, [10, 14, 22, 70]);

            if seg_w >= 30 {
                let lbl = totals
                    .iter()
                    .find(|&&(f, _)| f == fac)
                    .map(|&(_, v)| v)
                    .unwrap_or(0)
                    .to_string();
                self.draw_text_centered(
                    dst,
                    &lbl,
                    cur_x as f32 + seg_w as f32 * 0.5,
                    by as f32 + 12.5,
                    10,
                    [255, 255, 255, 255],
                    true,
                );
            }
            cur_x += seg_w;
            if !last {
                fill_rect_blend(dst, cur_x, by, GUT, bh, [12, 18, 28, 235]);
                cur_x += GUT;
            }
        }
    }
}

#[inline]
fn thumb_blend(dst: &mut [u8], wu: usize, hu: usize, x: i32, y: i32, rgb: [u8; 3], a: u8) {
    if x < 0 || y < 0 || x >= wu as i32 || y >= hu as i32 || a == 0 {
        return;
    }
    let i = (y as usize * wu + x as usize) * 4;
    let au = a as u32;
    let ia = 255 - au;
    dst[i] = ((rgb[0] as u32 * au + dst[i] as u32 * ia + 255) >> 8) as u8;
    dst[i + 1] = ((rgb[1] as u32 * au + dst[i + 1] as u32 * ia + 255) >> 8) as u8;
    dst[i + 2] = ((rgb[2] as u32 * au + dst[i + 2] as u32 * ia + 255) >> 8) as u8;
}

fn thumb_fill_ellipse(
    dst: &mut [u8],
    wu: usize,
    hu: usize,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    rgb: [u8; 3],
    max_a: u8,
) {
    let x0 = (cx - rx - 1.5).floor() as i32;
    let x1 = (cx + rx + 1.5).ceil() as i32;
    let y0 = (cy - ry - 1.5).floor() as i32;
    let y1 = (cy + ry + 1.5).ceil() as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let nx = (x as f32 - cx) / rx.max(1.0);
            let ny = (y as f32 - cy) / ry.max(1.0);
            let d = (nx * nx + ny * ny).sqrt();
            if d < 1.12 {
                let cov = ((1.12 - d) * 6.5).clamp(0.0, 1.0);
                thumb_blend(dst, wu, hu, x, y, rgb, (max_a as f32 * cov) as u8);
            }
        }
    }
}

fn thumb_spiral_column(
    dst: &mut [u8],
    wu: usize,
    hu: usize,
    cx: f32,
    top_y: f32,
    top_rx: f32,
    col_h: f32,
    theme: VatTheme,
) {
    if col_h < 2.0 || top_rx < 2.0 {
        return;
    }
    let (base, stripe): ([f32; 3], [f32; 3]) = match theme {
        VatTheme::EasyEmerald => ([42.0, 96.0, 62.0], [92.0, 178.0, 114.0]),
        VatTheme::EasyAqua => ([34.0, 88.0, 128.0], [88.0, 176.0, 226.0]),
        VatTheme::MidDeepSea => ([92.0, 44.0, 98.0], [174.0, 94.0, 178.0]),
        VatTheme::HardViolet => ([102.0, 64.0, 34.0], [186.0, 126.0, 72.0]),
        VatTheme::HardCrimson => ([66.0, 42.0, 94.0], [134.0, 96.0, 186.0]),
    };
    let y0 = top_y.floor() as i32;
    let y1 = (top_y + col_h).ceil() as i32;
    for py in y0..=y1 {
        if py < 0 || py >= hu as i32 {
            continue;
        }
        let v = ((py as f32 - top_y) / col_h).clamp(0.0, 1.0);
        let half_w = top_rx * (1.0 - v * 0.42);
        let x0 = (cx - half_w - 1.0).floor() as i32;
        let x1 = (cx + half_w + 1.0).ceil() as i32;
        let v_fade = 1.0 - (v * v * 0.48);
        for px in x0..=x1 {
            if px < 0 || px >= wu as i32 {
                continue;
            }
            let dx = px as f32 - cx;
            let u = dx / half_w.max(1.0);
            let au = u.abs();
            if au > 1.06 {
                continue;
            }
            let edge_a = ((1.06 - au) * 8.0).clamp(0.0, 1.0) * v_fade;
            let cyl_shade = (0.74 - u * 0.34).clamp(0.32, 1.12);
            let spiral = (((u * 2.1 + v * 3.4) * std::f32::consts::PI).sin() * 0.5 + 0.5).powf(2.0);
            let m = spiral * 0.55;
            let rim_dark = if au > 0.86 { 0.64 } else { 1.0 };
            let r = ((base[0] * (1.0 - m) + stripe[0] * m) * cyl_shade * rim_dark).min(255.0) as u8;
            let g = ((base[1] * (1.0 - m) + stripe[1] * m) * cyl_shade * rim_dark).min(255.0) as u8;
            let b = ((base[2] * (1.0 - m) + stripe[2] * m) * cyl_shade * rim_dark).min(255.0) as u8;
            thumb_blend(dst, wu, hu, px, py, [r, g, b], (edge_a * 218.0) as u8);
        }
    }
}

/// Renders a vivid Jelly-Go miniature diorama thumbnail (real painted chapter backdrop +
/// cavern monster faces + 3D spiral pedestals + sculpted SlimeWalls + AI hats + eyes)!
pub fn render_level_thumb(level_num: u8, out_rgba: &mut [u8], w: u32, h: u32) {
    let idx = ((level_num.clamp(1, 75)) - 1) as usize;
    let lvl = &CAMPAIGN_LEVELS[idx];
    let theme = VatTheme::from_u32(lvl.chapter as u32);
    let bg_tile = cached_thumb_backdrop(theme);
    let mirror = (idx % 2) == 1;

    let wu = w as usize;
    let hu = h as usize;
    for y in 0..hu {
        let sy = (y * THUMB_CACHE_H / hu.max(1)).min(THUMB_CACHE_H - 1);
        let top_vig = if y < 6 { 0.86 + (y as f32 / 6.0) * 0.14 } else { 1.0 };
        let bot_vig = if y + 10 > hu { 0.72 + ((hu - y) as f32 / 10.0) * 0.28 } else { 1.0 };
        let vig = top_vig * bot_vig;
        for x in 0..wu {
            let mut sx_t = (x * THUMB_CACHE_W / wu.max(1)).min(THUMB_CACHE_W - 1);
            if mirror {
                sx_t = THUMB_CACHE_W - 1 - sx_t;
            }
            let si = (sy * THUMB_CACHE_W + sx_t) * 4;
            let di = (y * wu + x) * 4;
            out_rgba[di] = (bg_tile[si] as f32 * vig) as u8;
            out_rgba[di + 1] = (bg_tile[si + 1] as f32 * vig) as u8;
            out_rgba[di + 2] = (bg_tile[si + 2] as f32 * vig) as u8;
            out_rgba[di + 3] = 255;
        }
    }
    apply_level_organic_shapes(out_rgba, wu, hu, theme, level_num);

    let sx = w as f32 / CANVAS_W as f32;
    let sy = h as f32 / CANVAS_H as f32;

    // Sculpted charcoal SlimeWalls with cast drop shadow & top sheen
    for wl in lvl.walls {
        let x1 = wl.x1 * sx;
        let y1 = wl.y1 * sy;
        let x2 = wl.x2 * sx;
        let y2 = wl.y2 * sy;
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len2 = (dx * dx + dy * dy).max(1.0);
        let rad = (14.0 * sx).max(2.6);
        let pad = (rad + 4.0) as i32;
        let min_x = (x1.min(x2) as i32 - pad).max(0);
        let max_x = (x1.max(x2) as i32 + pad).min(wu as i32 - 1);
        let min_y = (y1.min(y2) as i32 - pad).max(0);
        let max_y = (y1.max(y2) as i32 + pad).min(hu as i32 - 1);
        for py in min_y..=max_y {
            for px in min_x..=max_x {
                let fx = px as f32;
                let fy = py as f32;
                let t = (((fx - x1) * dx + (fy - y1) * dy) / len2).clamp(0.0, 1.0);
                let cx = x1 + dx * t;
                let cy = y1 + dy * t;
                let d = (fx - cx).hypot(fy - cy);
                if d <= rad + 1.1 {
                    let cov = (rad + 1.1 - d).clamp(0.0, 1.0);
                    let u = d / rad;
                    let hl = (fy - cy) < -rad * 0.25 && u < 0.72;
                    let col = if u > 0.72 {
                        [14, 18, 26]
                    } else if hl {
                        [88, 104, 124]
                    } else {
                        [34, 42, 54]
                    };
                    thumb_blend(out_rgba, wu, hu, px, py, col, (cov * 255.0) as u8);
                } else if (fx - (cx + 1.0)).hypot(fy - (cy + 2.2)) < rad + 1.5 {
                    thumb_blend(out_rgba, wu, hu, px, py, [6, 10, 16], 85);
                }
            }
        }
    }

    // Miniature Jelly creature silhouettes + 3D spiral pedestals + AI strategy hats + eyes
    for b in lvl.buildings {
        let cx = b.x * sx;
        let cy = b.y * sy;
        let sc = b.scale.clamp(0.75, 1.35);
        let fac = Faction::from_level(b.faction);
        let (base, hi, _) = fac.palette();

        let (rx, ry) = match b.kind {
            LevelKind::Boss => (11.8 * sc, 10.0 * sc),
            LevelKind::Fort => (6.6 * sc, 7.1 * sc),
            LevelKind::Lab => (5.7 * sc, 7.4 * sc),
            LevelKind::Spawner => (6.1 * sc, 6.5 * sc),
            LevelKind::Pod => (5.3 * sc, 5.2 * sc),
        };

        // 3D tapering spiral reef pillar rising to support the stone pedestal (`levels_grid.jpg`)
        thumb_spiral_column(
            out_rgba,
            wu,
            hu,
            cx,
            cy + ry * 0.85,
            rx * 0.72,
            (8.2 * sc).clamp(4.5, 12.5),
            theme,
        );

        // Grounded pedestal shadow & sculpted olive/tinted stone rim
        thumb_fill_ellipse(
            out_rgba,
            wu,
            hu,
            cx,
            cy + ry * 0.90,
            rx * 1.18,
            ry * 0.44,
            [10, 16, 24],
            165,
        );
        thumb_fill_ellipse(
            out_rgba,
            wu,
            hu,
            cx,
            cy + ry * 0.76,
            rx * 1.02,
            ry * 0.34,
            [92, 114, 96],
            235,
        );
        thumb_fill_ellipse(
            out_rgba,
            wu,
            hu,
            cx,
            cy + ry * 0.70,
            rx * 0.86,
            ry * 0.24,
            [132, 162, 134],
            175,
        );

        // Boss crimson menace halo
        if b.kind == LevelKind::Boss {
            thumb_fill_ellipse(
                out_rgba,
                wu,
                hu,
                cx,
                cy,
                rx * 1.48,
                ry * 1.42,
                [240, 62, 92],
                85,
            );
        }

        // Outer silhouette rim (glowing cyan for Blue start nodes so maps read instantly!)
        let rim = if fac == Faction::Blue {
            [220, 248, 255]
        } else {
            [18, 24, 34]
        };
        thumb_fill_ellipse(out_rgba, wu, hu, cx, cy, rx + 1.3, ry + 1.3, rim, 255);
        thumb_fill_ellipse(out_rgba, wu, hu, cx, cy, rx, ry, base, 255);

        // Silhouette differentiator crown (Fort battlements / Lab flask cap)
        match b.kind {
            LevelKind::Fort => {
                thumb_fill_ellipse(out_rgba, wu, hu, cx, cy - ry * 0.75, rx * 0.62, 2.3, rim, 255);
                thumb_fill_ellipse(out_rgba, wu, hu, cx, cy - ry * 0.75, rx * 0.50, 1.7, hi, 255);
            }
            LevelKind::Lab => {
                thumb_fill_ellipse(out_rgba, wu, hu, cx, cy - ry * 0.90, rx * 0.45, 2.6, rim, 255);
                thumb_fill_ellipse(
                    out_rgba,
                    wu,
                    hu,
                    cx,
                    cy - ry * 0.90,
                    rx * 0.34,
                    1.9,
                    [128, 250, 195],
                    255,
                );
            }
            _ => {}
        }

        // Miniature AI Strategy Hats on enemy jellies (`Crown / Napoleon / Wizard / Helmet / Pirate / Horns`)
        if fac != Faction::Blue && fac != Faction::Neutral {
            let ai_kind = lvl
                .ais
                .iter()
                .find(|a| Faction::from_level(a.faction) == fac)
                .map(|a| a.ai);
            if let Some(ai) = ai_kind {
                let hy = cy - ry * 0.96;
                match ai {
                    LevelAi::Expand => {
                        thumb_fill_ellipse(out_rgba, wu, hu, cx, hy, rx * 0.65, 2.0, [255, 214, 54], 255);
                    }
                    LevelAi::Balanced => {
                        thumb_fill_ellipse(out_rgba, wu, hu, cx, hy, rx * 0.88, 2.2, [34, 42, 68], 255);
                        thumb_fill_ellipse(out_rgba, wu, hu, cx, hy - 0.4, 1.3, 1.3, [250, 206, 70], 255);
                    }
                    LevelAi::Tactical => {
                        thumb_fill_ellipse(out_rgba, wu, hu, cx, hy, rx * 0.78, 1.6, [54, 62, 180], 255);
                        thumb_fill_ellipse(out_rgba, wu, hu, cx + 0.6, hy - 2.3, rx * 0.36, 2.5, [62, 70, 195], 255);
                    }
                    LevelAi::Defensive => {
                        thumb_fill_ellipse(out_rgba, wu, hu, cx, hy + 0.2, rx * 0.75, 2.2, [82, 118, 68], 255);
                        thumb_fill_ellipse(out_rgba, wu, hu, cx, hy, 1.1, 1.1, [252, 224, 92], 255);
                    }
                    LevelAi::Siege => {
                        thumb_fill_ellipse(out_rgba, wu, hu, cx, hy - 0.5, rx * 0.85, 2.4, [38, 24, 32], 255);
                        thumb_fill_ellipse(out_rgba, wu, hu, cx, hy + 0.4, rx * 0.85, 1.0, [242, 76, 86], 255);
                    }
                    LevelAi::Rush => {
                        thumb_fill_ellipse(out_rgba, wu, hu, cx - rx * 0.55, hy - 1.2, 2.4, 2.8, [246, 222, 182], 255);
                        thumb_fill_ellipse(out_rgba, wu, hu, cx + rx * 0.55, hy - 1.2, 2.4, 2.8, [246, 222, 182], 255);
                    }
                }
            }
        }

        // Specular top-left highlight dome
        thumb_fill_ellipse(
            out_rgba,
            wu,
            hu,
            cx - rx * 0.28,
            cy - ry * 0.30,
            rx * 0.42,
            ry * 0.34,
            [
                ((hi[0] as u16 + 255) / 2) as u8,
                ((hi[1] as u16 + 255) / 2) as u8,
                ((hi[2] as u16 + 255) / 2) as u8,
            ],
            205,
        );

        // Tiny bright living eyes on faction jellies
        if fac != Faction::Neutral {
            let ey = cy - ry * 0.16;
            if matches!(b.kind, LevelKind::Fort | LevelKind::Lab) {
                thumb_fill_ellipse(out_rgba, wu, hu, cx, ey, 1.5, 1.5, [252, 254, 255], 245);
                thumb_fill_ellipse(out_rgba, wu, hu, cx, ey, 0.8, 0.8, [16, 22, 30], 255);
            } else {
                let sep = rx * 0.34;
                let er = if b.kind == LevelKind::Boss { 1.8 } else { 1.25 };
                thumb_fill_ellipse(out_rgba, wu, hu, cx - sep, ey, er, er, [252, 254, 255], 245);
                thumb_fill_ellipse(out_rgba, wu, hu, cx + sep, ey, er, er, [252, 254, 255], 245);
                thumb_fill_ellipse(
                    out_rgba,
                    wu,
                    hu,
                    cx - sep,
                    ey,
                    er * 0.52,
                    er * 0.52,
                    [16, 22, 30],
                    255,
                );
                thumb_fill_ellipse(
                    out_rgba,
                    wu,
                    hu,
                    cx + sep,
                    ey,
                    er * 0.52,
                    er * 0.52,
                    [16, 22, 30],
                    255,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Frame-text scratch buffer
// ---------------------------------------------------------------------------
//
// The HUD builds ~20 `format!` strings per frame (timer, rates, pill text,
// tooltips). Each one allocates, and steady-state allocation is the single
// easiest thing to get wrong in a 60 fps loop: it is invisible at 3 ms/frame but
// shows up as allocator churn and can produce a GC-like hitch on Windows.
//
// `FrameText` owns one `String` with a stable capacity and formats into it with
// `write!`, so a steady-state frame performs **zero** allocations as long as the
// longest string fits. It is deliberately *not* an interner: the borrow ends
// before the next call, and callers that need to hold two strings at once use
// `TextPair`.
//
// API:
//   let mut t = FrameText::new();
//   let s: &str = t.set(write!(t.buf, "{}", x));   // borrow, no clone
//   // or, when two are needed simultaneously:
//   let mut p = TextPair::new();
//   p.a("..."); p.b("...");
//
// `set` returns `&str` tied to `&self`, so it cannot be held across a second
// `set`. That is the point — it makes the "two live strings" case a compile
// error instead of a silent clone.

use std::fmt::Write as _;

pub(crate) struct FrameText {
    buf: String,
}

impl FrameText {
    pub(crate) fn new() -> Self {
        Self {
            buf: String::with_capacity(192),
        }
    }

    /// Format into the scratch buffer and return a borrow of the result.
    #[inline]
    pub(crate) fn build(&mut self, f: impl FnOnce(&mut String)) -> &str {
        self.buf.clear();
        f(&mut self.buf);
        &self.buf
    }

    /// Convenience: clear and append a `&str`, no formatting.
    #[inline]
    pub(crate) fn set_str(&mut self, s: &str) -> &str {
        self.buf.clear();
        self.buf.push_str(s);
        &self.buf
    }
}

/// Two simultaneous scratch strings (e.g. a title line and a subtitle line that
/// are drawn together).
pub(crate) struct TextPair {
    a: String,
    b: String,
}

impl TextPair {
    pub(crate) fn new() -> Self {
        Self {
            a: String::with_capacity(128),
            b: String::with_capacity(128),
        }
    }

    #[inline]
    pub(crate) fn a(&mut self, f: impl FnOnce(&mut String)) -> &str {
        self.a.clear();
        f(&mut self.a);
        &self.a
    }

    #[inline]
    pub(crate) fn b(&mut self, f: impl FnOnce(&mut String)) -> &str {
        self.b.clear();
        f(&mut self.b);
        &self.b
    }
}

/// Write a float the way the HUD has always rendered rates: integer when it is
/// within 0.05 of a whole number, one decimal otherwise. Writes into an existing
/// buffer to avoid allocating a `String` per call.
#[inline]
pub(crate) fn write_rate(out: &mut String, v: f32) {
    if (v - v.round()).abs() < 0.05 {
        let _ = write!(out, "{}", v.round() as i32);
    } else {
        let _ = write!(out, "{v:.1}");
    }
}

/// Format `secs` as `MM:SS` into a caller-owned 8-byte buffer and return a
/// borrow of the written prefix. Allocates nothing; the caller keeps the buffer
/// alive for the duration of the borrow.
///
/// Minutes saturate at 99 so the output always fits in 5 bytes.
#[inline]
pub(crate) fn clock_str(buf: &mut [u8; 8], t: f32) -> &str {
    // Clamp rather than wrap: a clock that reads 500 minutes must show the
    // ceiling, not restart at 0:00 (which is what % 100 did). 5999 s = 99:59.
    let total = if t.is_finite() && t > 0.0 { t as u32 } else { 0 }.min(99 * 60 + 59);
    let m = (total / 60) as usize;
    let s = (total % 60) as usize;
    let mut n = 0;
    if m >= 10 {
        buf[n] = b'0' + (m / 10) as u8;
        n += 1;
    }
    buf[n] = b'0' + (m % 10) as u8;
    n += 1;
    buf[n] = b':';
    n += 1;
    buf[n] = b'0' + (s / 10) as u8;
    n += 1;
    buf[n] = b'0' + (s % 10) as u8;
    n += 1;
    // ASCII only, n <= 5, so this cannot fail; fall back rather than unwrap.
    std::str::from_utf8(&buf[..n]).unwrap_or("0:00")
}

#[cfg(test)]
mod clock_tests {
    use super::{clock_str, wrap_two};

    fn fmt(t: f32) -> String {
        let mut b = [0u8; 8];
        clock_str(&mut b, t).to_string()
    }

    #[test]
    fn formats_minutes_and_seconds() {
        assert_eq!(fmt(0.0), "0:00");
        assert_eq!(fmt(6.0), "0:06");
        assert_eq!(fmt(59.4), "0:59");
        assert_eq!(fmt(60.0), "1:00");
        assert_eq!(fmt(66.0), "1:06");
        assert_eq!(fmt(599.0), "9:59");
        assert_eq!(fmt(600.0), "10:00");
        assert_eq!(fmt(3599.0), "59:59");
    }

    #[test]
    fn saturates_and_survives_bad_input() {
        assert_eq!(fmt(-5.0), "0:00");
        assert_eq!(fmt(f32::NAN), "0:00");
        assert_eq!(fmt(f32::INFINITY), "0:00");
        // Ceiling: the clock clamps at 99:59 instead of wrapping to 0:00.
        assert_eq!(fmt(99.0 * 60.0 + 59.0), "99:59");
        assert_eq!(fmt(500.0 * 60.0), "99:59");
        assert_eq!(fmt(1e9), "99:59");
    }

    #[test]
    fn wrap_two_splits_long_hints_and_keeps_short_ones() {
        // A stand-in for the real metric: 7 px per character. It only has to be
        // monotonic for the wrap decision, and it keeps the test independent of the
        // subsetted font.
        let measure = |s: &str| s.chars().count() as f32 * 7.0;

        // Short: one line, no split.
        let (a, b) = wrap_two("Click your Slime!", &measure, 396.0);
        assert_eq!(a, "Click your Slime!");
        assert!(b.is_empty());

        // The longest hint in the game is 71 chars == 497 px, over a 396 px budget.
        let longest = "Hover or select multiple jellies and upgrade when they reach full cap!";
        let (a, b) = wrap_two(longest, &measure, 396.0);
        assert!(!b.is_empty(), "a 497 px hint must wrap");
        assert!(measure(&a) <= 396.0, "line 1 must fit: {a:?}");
        assert_eq!(format!("{a} {b}"), longest, "wrapping must not lose words");

        // Exactly at the boundary: fits, so no split.
        let exact = "x".repeat(56); // 392 px
        let (a, b) = wrap_two(&exact, &measure, 396.0);
        assert!(b.is_empty());
        assert_eq!(a, exact);
    }
}

/// Greedy two-line wrap at word boundaries.
///
/// Returns `(line1, line2)`; `line2` is empty when everything fits on one line.
/// A single word longer than `max_w` is returned as-is rather than split -- no UI
/// string has one, and splitting mid-word would be worse than overflowing.
fn wrap_two(msg: &str, measure: impl Fn(&str) -> f32, max_w: f32) -> (String, String) {
    if measure(msg) <= max_w {
        return (msg.to_string(), String::new());
    }
    let words: Vec<&str> = msg.split(' ').collect();
    let mut best = 0usize;
    for i in 1..words.len() {
        let head = words[..i].join(" ");
        if measure(&head) > max_w {
            break;
        }
        best = i;
    }
    if best == 0 {
        return (msg.to_string(), String::new());
    }
    (words[..best].join(" "), words[best..].join(" "))
}
