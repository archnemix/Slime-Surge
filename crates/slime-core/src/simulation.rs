use std::f32::consts::TAU;

use crate::levels::{CampaignLevel, LevelAi, CAMPAIGN_LEVELS};
use crate::pathfinding::{
    clear_capsule_los, resolve_packet_wall_collision, steer_around_walls,
};
use crate::types::*;

pub struct SimState {
    pub mode: StageMode,
    pub theme: VatTheme,
    pub backdrop: BackdropKind,
    pub current_level: u8,
    pub upgrades_locked: bool,
    pub par_time_s: u16,
    pub three_star_score: u32,
    pub outcome: MatchOutcome,
    pub final_score: u32,
    pub final_stars: u8,
    pub hat_id: u8,
    pub time: f32,
    pub sim_speed: f32,
    pub paused: bool,
    pub generators: Vec<Generator>,
    pub packets: Vec<Packet>,
    pub bolts: Vec<TurretBolt>,
    pub splashes: Vec<SplashEffect>,
    pub lab_beams: Vec<LabBeam>,
    pub weapon_bubbles: Vec<WeaponBubble>,
    pub tags: Vec<FloatingTag>,
    pub walls: Vec<WallObstacle>,
    pub level_waypoints: Vec<(f32, f32)>,
    pub path_nodes: Vec<(f32, f32)>,
    pub path_next: Vec<Vec<Option<usize>>>,
    pub path_dist: Vec<Vec<f32>>,
    pub bonus_orb: Option<BonusOrb>,
    pub bonus_spawn_timer: f32,
    pub bonus_dispatched: bool,
    pub boosts: [FactionBoosts; 6],
    pub ais: Vec<AiAgent>,
    pub stats: MatchStats,
    pub tutorial: Option<TutorialGuide>,
    pub selected_id: Option<usize>,
    pub selected_ids: Vec<usize>,
    pub hovered_id: Option<usize>,
    pub hovered_radial: Option<usize>,
    pub pointer_x: f32,
    pub pointer_y: f32,
    pub dragging_from: Option<usize>,
    pub marquee_start: Option<(f32, f32)>,
    pub shift_held: bool,
    pub radial_anim: f32,
    pub pending_weapon: Option<(usize, LabWeapon)>,
    pub fill_override: Option<f32>,
    pub last_click_id: Option<usize>,
    pub last_click_time: f32,
    pub last_sources: Vec<usize>,
    pub last_target: Option<usize>,
    pub last_send_time: f32,
    /// Consecutive captures taken inside `COMBO_WINDOW` without the chain breaking.
    ///
    /// Purely a feel thing: it deliberately does not touch `MatchStats` or
    /// `calculate_score`, so it cannot move the score curve the bot is validated
    /// against. It only decides when a flourish plays.
    pub combo_count: u32,
    pub combo_timer: f32,
    pub next_packet_id: u32,
    pub ai_enabled: bool,
    pub hud_shares: [f32; 6],
    pub sound_events: u32,
    pub rng_state: u32,
    pub unit_focus: Option<GeneratorKind>,
    pub tester_faction: Faction,
    pub tester_level: u8,
    pub tester_weapon: LabWeapon,
    pub tester_scale: f32,
}

impl SimState {
    pub fn new(mode: StageMode, theme: VatTheme) -> Self {
        let mut s = Self {
            mode,
            theme,
            backdrop: BackdropKind::Primary,
            current_level: 1,
            upgrades_locked: false,
            par_time_s: 20,
            three_star_score: 5,
            outcome: MatchOutcome::Playing,
            final_score: 0,
            final_stars: 0,
            hat_id: 0,
            time: 0.0,
            sim_speed: 1.0,
            paused: false,
            generators: Vec::new(),
            packets: Vec::new(),
            bolts: Vec::new(),
            splashes: Vec::new(),
            lab_beams: Vec::new(),
            weapon_bubbles: Vec::new(),
            tags: Vec::new(),
            walls: Vec::new(),
            level_waypoints: Vec::new(),
            path_nodes: Vec::new(),
            path_next: Vec::new(),
            path_dist: Vec::new(),
            bonus_orb: None,
            bonus_spawn_timer: 42.0,
            bonus_dispatched: false,
            boosts: [FactionBoosts::default(); 6],
            ais: Vec::new(),
            stats: MatchStats::default(),
            tutorial: None,
            selected_id: None,
            selected_ids: Vec::new(),
            hovered_id: None,
            hovered_radial: None,
            pointer_x: LOGICAL_W * 0.5,
            pointer_y: LOGICAL_H * 0.5,
            dragging_from: None,
            marquee_start: None,
            shift_held: false,
            radial_anim: 0.0,
            pending_weapon: None,
            fill_override: None,
            last_click_id: None,
            last_click_time: -10.0,
            last_sources: Vec::new(),
            last_target: None,
            last_send_time: -10.0,
            combo_count: 0,
            combo_timer: 0.0,
            next_packet_id: 1,
            ai_enabled: true,
            hud_shares: [0.5, 0.0, 0.5, 0.0, 0.0, 0.0],
            sound_events: 0,
            rng_state: 0x1357_9BDF,
            unit_focus: None,
            tester_faction: Faction::Blue,
            tester_level: 2,
            tester_weapon: LabWeapon::Freeze,
            tester_scale: 1.45,
        };
        s.load_mode(mode);
        s
    }

    pub(crate) fn next_rand(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x as f32) / (u32::MAX as f32)
    }

    pub(crate) fn sync_selected_primary(&mut self) {
        self.selected_ids.retain(|&id| {
            id < self.generators.len()
                && self.generators[id].faction.is_playable()
                && self.generators[id].can_act()
        });
        let prev = self.selected_id;
        self.selected_id = self.selected_ids.first().copied();
        if self.selected_id.is_some() && prev != self.selected_id {
            self.radial_anim = 0.01;
        } else if self.selected_id.is_none() {
            self.radial_anim = 0.0;
        }
        if self.selected_ids.len() != 1 {
            self.hovered_radial = None;
        }
    }

    fn reset_common(&mut self) {
        self.time = 0.0;
        self.paused = false;
        self.outcome = MatchOutcome::Playing;
        self.final_score = 0;
        self.final_stars = 0;
        self.generators.clear();
        self.packets.clear();
        self.bolts.clear();
        self.splashes.clear();
        self.lab_beams.clear();
        self.weapon_bubbles.clear();
        self.tags.clear();
        self.walls.clear();
        self.level_waypoints.clear();
        self.path_nodes.clear();
        self.path_next.clear();
        self.path_dist.clear();
        self.bonus_orb = None;
        self.bonus_spawn_timer = 30.0 + self.next_rand() * 30.0;
        self.bonus_dispatched = false;
        self.boosts = [FactionBoosts::default(); 6];
        self.ais.clear();
        self.stats = MatchStats::default();
        self.tutorial = None;
        self.selected_id = None;
        self.selected_ids.clear();
        self.hovered_id = None;
        self.hovered_radial = None;
        self.dragging_from = None;
        self.marquee_start = None;
        self.radial_anim = 0.0;
        self.pending_weapon = None;
        self.fill_override = None;
        self.last_sources.clear();
        self.last_target = None;
        self.last_send_time = -10.0;
        self.sound_events = 0;
    }

    pub fn load_campaign_level(&mut self, level_num: u8) {
        let idx = ((level_num.clamp(1, 75)) - 1) as usize;
        let lvl: &CampaignLevel = &CAMPAIGN_LEVELS[idx];
        self.mode = StageMode::InteractiveArena;
        self.reset_common();
        self.current_level = lvl.num;
        self.theme = VatTheme::from_u32(lvl.chapter as u32);
        self.upgrades_locked = lvl.upgrades_locked;
        self.par_time_s = lvl.par_time_s;
        self.three_star_score = lvl.three_star_score;
        self.ai_enabled = true;
        // Exact Jelly Go bonus gate (_-Dy = !(stage._-I3 != null)): tutorial overlays only on L1..5, L8..10
        self.tutorial = if matches!(lvl.num, 1 | 2 | 3 | 4 | 5 | 8 | 9 | 10) {
            Some(TutorialGuide::new(lvl.num))
        } else {
            None
        };

        for (bi, b) in lvl.buildings.iter().enumerate() {
            let mut g = Generator::new(
                bi,
                b.x,
                b.y,
                Faction::from_level(b.faction),
                GeneratorKind::from_level(b.kind),
                b.tier,
                b.start_units as i32,
            );
            g.scale = b.scale;
            self.generators.push(g);
        }

        for w in lvl.walls {
            self.walls.push(SlimeWall {
                x1: w.x1,
                y1: w.y1,
                x2: w.x2,
                y2: w.y2,
                thickness: 12.0,
            });
        }

        self.level_waypoints.extend_from_slice(lvl.waypoints);
        self.rebuild_path_graph();

        for (i, a) in lvl.ais.iter().enumerate() {
            let fac = Faction::from_level(a.faction);
            let owned_start = self.generators.iter().filter(|g| g.faction == fac).count();
            let base_tick = match a.ai {
                LevelAi::Expand => 4.2,    // _-Ev: agile multi-wave expansion
                LevelAi::Siege => 4.4,     // _-34: coordinated multi-building rage() waves
                LevelAi::Balanced => 4.8,  // _-0d: expand + 12s regenerate on stall
                LevelAi::Tactical => 4.9,  // _-SD: Lab weapon + feed Barracks -> Lab
                LevelAi::Rush => 5.0,      // _-RH: Boss stage rush (75% skip gate, 30s surge)
                LevelAi::Defensive => 5.6, // _-Eq: build/feed Forts until >= 3
            };
            // Per-color distinct tempo personality (Orange swarm fastest, Red aggressive, Green methodical, Obsidian heavy)
            let color_mul = match fac {
                Faction::Orange => 0.88,
                Faction::Red => 0.93,
                Faction::Green => 1.05,
                Faction::Black => 1.06,
                _ => 1.0,
            };
            let tick = base_tick * color_mul;
            self.ais.push(AiAgent {
                faction: fac,
                kind: a.ai,
                timer: -(tick + (i as f32) * 0.65),
                tick_dt: tick,
                slow_cycles: 0,
                stall_ticks: 0,
                prev_owned: owned_start,
                regen_timer: 0.0,
                boss_rush_cd: 30.0,
                locked_rival: None,
            });
        }

        // Tutorial levels 1, 2, 3, 5, 8, 10 intentionally have ais=[] in Jelly Go;
        // every other level (4, 6, 7, 9, 11..75) carries its own SWF AI list.
        self.update_hud_shares(1.0);
    }

    pub fn load_mode(&mut self, mode: StageMode) {
        self.mode = mode;
        self.reset_common();

        match mode {
            StageMode::InteractiveArena => {
                self.load_campaign_level(self.current_level.clamp(1, 75));
            }
            StageMode::GeneratorFillLab => {
                self.ai_enabled = false;
                self.rebuild_unit_tester_scene();
            }
            StageMode::FactionsShowcase => {
                self.ai_enabled = false;
                self.theme = VatTheme::EasyAqua;
                let factions = [
                    (Faction::Blue, GeneratorKind::Barracks, 3, 46, 175.0, 195.0, "Blue Spawner"),
                    (Faction::Red, GeneratorKind::Fort, 3, 68, 512.0, 175.0, "Red Fort"),
                    (Faction::Green, GeneratorKind::Lab, 2, 110, 845.0, 195.0, "Green Lab"),
                    (Faction::Orange, GeneratorKind::Barracks, 2, 24, 195.0, 445.0, "Amber Spawner"),
                    (Faction::Neutral, GeneratorKind::House, 0, 6, 512.0, 460.0, "Neutral Pod"),
                    (Faction::Black, GeneratorKind::Boss, 0, 240, 825.0, 435.0, "Obsidian Boss"),
                ];
                for (i, (fac, kind, lvl, u, x, y, lbl)) in factions.into_iter().enumerate() {
                    let mut g = Generator::new(i, x, y, fac, kind, lvl, u);
                    g.label = Some(lbl);
                    if i == 2 {
                        g.lab_charge = Some((LabWeapon::Infect, 10.5, LAB_CHARGE_TIME));
                        g.lab_preview_weapon = LabWeapon::Infect;
                    }
                    self.generators.push(g);
                }
                self.packets.push(Packet {
                    id: 1,
                    faction: Faction::Blue,
                    src_id: 0,
                    dst_id: 1,
                    units: 23,
                    x: 342.0,
                    y: 185.0,
                    vx: 50.0,
                    vy: -4.0,
                    speed: 50.0,
                    launch_timer: 0.0,
                    arrive_timer: 0.0,
                    phase: 0.0,
                    anim_phase: 0.5,
                    waypoints: Vec::new(),
                });
                self.packets.push(Packet {
                    id: 2,
                    faction: Faction::Orange,
                    src_id: 3,
                    dst_id: 4,
                    units: 12,
                    x: 350.0,
                    y: 452.0,
                    vx: 50.0,
                    vy: 2.0,
                    speed: 50.0,
                    launch_timer: 0.0,
                    arrive_timer: 0.0,
                    phase: 1.5,
                    anim_phase: 2.1,
                    waypoints: Vec::new(),
                });
                self.bolts.push(TurretBolt {
                    x: 432.0,
                    y: 178.0,
                    vx: -185.0,
                    vy: 14.0,
                    faction: Faction::Red,
                    target_packet_id: 1,
                    ttl: 0.5,
                });
                self.selected_ids = vec![0];
                self.sync_selected_primary();
            }
            StageMode::MenuPreview | StageMode::VictoryPreview => {
                self.ai_enabled = false;
            }
        }
        self.update_hud_shares(1.0);
    }

    pub fn rebuild_unit_tester_scene(&mut self) {
        self.generators.clear();
        self.packets.clear();
        self.bolts.clear();
        self.splashes.clear();
        self.weapon_bubbles.clear();
        self.tags.clear();
        self.selected_id = None;
        self.selected_ids.clear();

        if let Some(focus_kind) = self.unit_focus {
            let lvl = self.tester_level.min(focus_kind.max_level());
            let cap = focus_kind.stats(lvl).cap;
            let fill = self.fill_override.unwrap_or(0.72);
            let units = (cap as f32 * fill).round() as i32;
            let mut g = Generator::new(
                0,
                LOGICAL_W * 0.5,
                LOGICAL_H * 0.52,
                self.tester_faction,
                focus_kind,
                lvl,
                units,
            );
            g.label = Some(focus_kind.label());
            g.lab_preview_weapon = self.tester_weapon;
            if focus_kind == GeneratorKind::Lab {
                g.lab_charge = Some((self.tester_weapon, 9.0, LAB_CHARGE_TIME));
            }
            self.generators.push(g);
            return;
        }

        let row1_y = 148.0;
        let mut h = Generator::new(0, 145.0, row1_y, Faction::Blue, GeneratorKind::House, 0, 7);
        h.label = Some("Pod L0");
        self.generators.push(h);

        for lvl in 0..=4u8 {
            let cap = GeneratorKind::Barracks.stats(lvl).cap;
            let pcts = [0.30f32, 0.50, 0.75, 1.0, 1.25];
            let units = (cap as f32 * pcts[lvl as usize]).round() as i32;
            let mut g = Generator::new(
                (lvl + 1) as usize,
                298.0 + (lvl as f32) * 142.0,
                row1_y,
                Faction::Blue,
                GeneratorKind::Barracks,
                lvl,
                units,
            );
            g.label = Some(match lvl {
                0 => "Spawn L0",
                1 => "Spawn L1",
                2 => "Spawn L2",
                3 => "Spawn L3",
                _ => "Spawn L4",
            });
            self.generators.push(g);
        }

        let row2_y = 326.0;
        for lvl in 0..=4u8 {
            let cap = GeneratorKind::Fort.stats(lvl).cap;
            let pcts = [0.25f32, 0.50, 0.75, 1.0, 1.20];
            let units = (cap as f32 * pcts[lvl as usize]).round() as i32;
            let mut g = Generator::new(
                (lvl + 6) as usize,
                182.0 + (lvl as f32) * 165.0,
                row2_y,
                Faction::Red,
                GeneratorKind::Fort,
                lvl,
                units,
            );
            g.label = Some(match lvl {
                0 => "Fort L0",
                1 => "Fort L1",
                2 => "Fort L2",
                3 => "Fort L3",
                _ => "Fort L4",
            });
            self.generators.push(g);
        }

        let row3_y = 505.0;
        for lvl in 0..=2u8 {
            let mut g = Generator::new(
                (lvl + 11) as usize,
                145.0 + (lvl as f32) * 140.0,
                row3_y,
                Faction::Green,
                GeneratorKind::Lab,
                lvl,
                (lvl as i32 + 1) * 35,
            );
            g.lab_preview_weapon = LabWeapon::from_u32(lvl as u32);
            g.lab_charge = Some((g.lab_preview_weapon, 8.0, LAB_CHARGE_TIME));
            g.label = Some(match lvl {
                0 => "Lab Freeze",
                1 => "Lab Infect",
                _ => "Lab Capture",
            });
            self.generators.push(g);
        }

        let mut boss = Generator::new(14, 585.0, 502.0, Faction::Black, GeneratorKind::Boss, 0, 210);
        boss.label = Some("Boss");
        self.generators.push(boss);

        let mut frozen = Generator::new(15, 765.0, 505.0, Faction::Neutral, GeneratorKind::Barracks, 2, 18);
        frozen.frozen = true;
        frozen.label = Some("Frozen");
        self.generators.push(frozen);

        let mut infected = Generator::new(16, 898.0, 505.0, Faction::Orange, GeneratorKind::House, 0, 14);
        infected.infected = true;
        infected.label = Some("Infected");
        self.generators.push(infected);

        if let Some(p) = self.fill_override {
            for g in &mut self.generators {
                let cap = g.stats().cap as f32;
                g.units = (cap * p).round() as i32;
            }
        }
    }

    pub fn set_unit_focus(&mut self, focus: Option<GeneratorKind>) {
        self.unit_focus = focus;
        if self.mode == StageMode::GeneratorFillLab {
            self.rebuild_unit_tester_scene();
        }
    }

    pub fn set_tester_faction(&mut self, fac: Faction) {
        self.tester_faction = fac;
        if self.mode == StageMode::GeneratorFillLab && self.unit_focus.is_some() {
            for g in &mut self.generators {
                g.faction = fac;
            }
        }
    }

    pub fn set_tester_level(&mut self, lvl: u8) {
        self.tester_level = lvl;
        if self.mode == StageMode::GeneratorFillLab && self.unit_focus.is_some() {
            self.rebuild_unit_tester_scene();
        }
    }

    pub fn set_tester_weapon(&mut self, weapon: LabWeapon) {
        self.tester_weapon = weapon;
        if self.mode == StageMode::GeneratorFillLab {
            for g in &mut self.generators {
                if g.kind == GeneratorKind::Lab {
                    g.lab_preview_weapon = weapon;
                    g.lab_charge = Some((weapon, 9.0, LAB_CHARGE_TIME));
                }
            }
        }
    }

    pub fn trigger_unit_anim(&mut self, anim_id: u32) {
        if self.generators.is_empty() {
            return;
        }
        let target_idx = 0usize;
        match anim_id {
            1 => {
                let gx = self.generators[target_idx].x;
                let gy = self.generators[target_idx].y;
                let fac = self.generators[target_idx].faction;
                self.generators[target_idx].bounce_t = 1.0;
                for k in 0..3 {
                    let ang = -0.35 + (k as f32) * 0.35;
                    let pid = self.next_packet_id;
                    self.next_packet_id += 1;
                    self.packets.push(Packet {
                        id: pid,
                        faction: fac,
                        src_id: target_idx,
                        dst_id: target_idx,
                        units: 8 + k * 4,
                        x: gx + ang.cos() * 24.0,
                        y: gy + ang.sin() * 24.0,
                        vx: ang.cos() * 145.0,
                        vy: ang.sin() * 145.0,
                        speed: 145.0,
                        launch_timer: 0.4,
                        arrive_timer: 0.0,
                        phase: k as f32,
                        anim_phase: k as f32 * 0.9,
                        waypoints: Vec::new(),
                    });
                }
                self.sound_events |= SFX_LAUNCH;
            }
            2 => {
                let gx = self.generators[target_idx].x;
                let gy = self.generators[target_idx].y;
                let fac = self.generators[target_idx].faction;
                self.generators[target_idx].crystal_glow = 1.0;
                self.generators[target_idx].bounce_t = 0.7;
                let enemy_fac = if fac == Faction::Red { Faction::Blue } else { Faction::Red };
                let pid = self.next_packet_id;
                self.next_packet_id += 1;
                self.packets.push(Packet {
                    id: pid,
                    faction: enemy_fac,
                    src_id: target_idx,
                    dst_id: target_idx,
                    units: 12,
                    x: gx + 195.0,
                    y: gy - 32.0,
                    vx: -48.0,
                    vy: 8.0,
                    speed: 50.0,
                    launch_timer: 0.0,
                    arrive_timer: 0.0,
                    phase: 0.0,
                    anim_phase: 0.0,
                    waypoints: Vec::new(),
                });
                self.bolts.push(TurretBolt {
                    x: gx + 34.0,
                    y: gy - 54.0,
                    vx: 200.0,
                    vy: 24.0,
                    faction: fac,
                    target_packet_id: pid,
                    ttl: 1.2,
                });
                self.sound_events |= SFX_BOLT;
            }
            3 => {
                let gx = self.generators[target_idx].x;
                let gy = self.generators[target_idx].y;
                let w = self.tester_weapon;
                self.generators[target_idx].bounce_t = 0.85;
                self.generators[target_idx].lab_preview_weapon = w;
                self.generators[target_idx].lab_ready = Some(w);
                for k in 0..12 {
                    let fk = k as f32;
                    let spread = ((fk * 1.73).sin()) * 14.0;
                    self.weapon_bubbles.push(WeaponBubble {
                        x: gx + spread,
                        y: gy - 36.0 - (k % 3) as f32 * 5.0,
                        vx: ((fk * 2.3).cos()) * 14.0,
                        vy: -(32.0 + (k % 5) as f32 * 9.0),
                        radius: 4.0 + (k % 3) as f32 * 1.8,
                        weapon: w,
                        t: 0.0,
                        duration: 1.15,
                    });
                }
                self.sound_events |= SFX_WEAPON;
            }
            4 => {
                let g = &mut self.generators[target_idx];
                if g.kind.max_level() > 0 {
                    g.level = (g.level + 1) % (g.kind.max_level() + 1);
                    self.tester_level = g.level;
                }
                g.morph_total = 0.85;
                g.morph_timer = 0.85;
                g.bounce_t = 1.0;
                self.sound_events |= SFX_UPGRADE;
            }
            5 => {
                let gx = self.generators[target_idx].x;
                let gy = self.generators[target_idx].y;
                let fac = self.generators[target_idx].faction;
                self.generators[target_idx].capture_splash = 0.6;
                self.generators[target_idx].splash_faction = Some(fac);
                self.generators[target_idx].bounce_t = 1.0;
                self.splashes.push(SplashEffect {
                    x: gx,
                    y: gy,
                    faction: fac,
                    t: 0.0,
                    duration: 0.65,
                    max_radius: 90.0,
                });
                self.sound_events |= SFX_CAPTURE;
            }
            6 => {
                let g = &mut self.generators[target_idx];
                if !g.frozen && !g.infected {
                    g.frozen = true;
                } else if g.frozen {
                    g.frozen = false;
                    g.infected = true;
                } else {
                    g.infected = false;
                }
            }
            _ => {}
        }
    }

    pub fn set_fill_override(&mut self, pct: Option<f32>) {
        self.fill_override = pct.map(|v| v.clamp(0.0, 1.5));
        if let Some(p) = self.fill_override {
            for g in &mut self.generators {
                let cap = g.stats().cap as f32;
                g.units = (cap * p).round() as i32;
            }
        }
    }

    pub fn marquee_rect(&self) -> Option<(f32, f32, f32, f32)> {
        let (sx, sy) = self.marquee_start?;
        let x0 = sx.min(self.pointer_x);
        let y0 = sy.min(self.pointer_y);
        let x1 = sx.max(self.pointer_x);
        let y1 = sy.max(self.pointer_y);
        if (x1 - x0) < 6.0 && (y1 - y0) < 6.0 {
            return None;
        }
        Some((x0, y0, x1, y1))
    }

    pub fn select_all_spawners(&mut self) {
        if self.mode != StageMode::InteractiveArena {
            return;
        }
        self.selected_ids.clear();
        for g in &self.generators {
            if g.faction.is_playable() && g.kind == GeneratorKind::Barracks && g.can_act() {
                self.selected_ids.push(g.id);
            }
        }
        if self.selected_ids.is_empty() {
            for g in &self.generators {
                if g.faction.is_playable() && g.can_act() {
                    self.selected_ids.push(g.id);
                }
            }
        }
        if !self.selected_ids.is_empty() {
            self.sound_events |= SFX_SELECT;
            if let Some(tut) = &mut self.tutorial {
                if (tut.level == 1 || tut.level == 2) && tut.step == 0 {
                    tut.step = 1;
                    tut.home_selected = true;
                }
            }
        }
        self.sync_selected_primary();
    }

    pub fn set_shift(&mut self, held: bool) {
        self.shift_held = held;
    }

    pub fn effective_stats(&self, g: &Generator) -> GeneratorStats {
        let mut s = g.stats();
        if g.faction != Faction::Neutral {
            let b = self.boosts[g.faction as usize];
            if b.speed_rem > 0.0 {
                s.speed += 50.0;
            }
            if b.defense_rem > 0.0 {
                s.def += 1.5;
            }
            if b.prod_rem > 0.0 && s.prod > 0.0 {
                s.prod += 1.0;
            }
        }
        s
    }

    fn update_hud_shares(&mut self, dt: f32) {
        let totals = self.faction_power_totals();
        let sum: i32 = totals.iter().map(|(_, s)| *s).sum();
        let mut target = [0.0f32; 6];
        if sum > 0 {
            for (fac, p) in totals {
                target[fac as usize] = p as f32 / sum as f32;
            }
        } else {
            target[0] = 1.0;
        }
        let alpha = (dt * 6.0).clamp(0.0, 1.0);
        for i in 0..6 {
            self.hud_shares[i] += (target[i] - self.hud_shares[i]) * alpha;
        }
    }

    pub fn calculate_score(&self) -> (u32, u8) {
        let survived: i32 = self
            .generators
            .iter()
            .filter(|g| g.faction == Faction::Blue)
            .map(|g| g.units)
            .sum::<i32>()
            + self
                .packets
                .iter()
                .filter(|p| p.faction == Faction::Blue)
                .map(|p| p.units)
                .sum::<i32>();
        let par = (self.par_time_s.max(1)) as f32;
        let raw_mult = par / self.time.max(1.0);
        let mult = if raw_mult < 1.0 {
            raw_mult * raw_mult
        } else {
            raw_mult
        };
        let raw = survived as f32
            + self.stats.killed as f32
            + self.stats.upgrades_cost as f32
            + (self.stats.killed_fort as f32) * 0.5
            + (self.stats.captured_neutral as f32) * 10.0;
        let score = (raw * mult).max(0.0).round() as u32;
        let t3 = self.three_star_score.max(1);
        let t2 = ((t3 as f32) * 0.7).round() as u32;
        let stars = if score >= t3 {
            3
        } else if score >= t2 {
            2
        } else {
            1
        };
        (score, stars)
    }

    /// Advance the simulation by `dt` seconds.
    ///
    /// **Call this with a fixed `dt`.** The browser shell runs a 120 Hz accumulator
    /// and passes exactly `1.0/120.0`; passing a variable frame delta makes packet
    /// motion frame-rate dependent, because packets integrate velocity
    /// (`p.x += p.vx * dt`) rather than following an interpolated spline. With a
    /// variable step, the same order traces a measurably different path at 60 Hz and
    /// at 144 Hz, and a dropped frame jumps them further. That is judder the renderer
    /// cannot remove.
    ///
    /// This is *not* the same as the original's 35 Hz model, where the position was
    /// a pure function of elapsed time (so it could be sampled at any rate). Making
    /// our packets time-parametric is the next step if we ever want render-rate
    /// interpolation; it is tracked in `docs/audit/RUST_PERFORMANCE.md`.
    pub fn step(&mut self, dt: f32) {
        if self.paused {
            return;
        }
        let dt = (dt * self.sim_speed).clamp(0.0, 0.08);
        self.time += dt;

        if let Some(tut) = &mut self.tutorial {
            if tut.double_click_warn > 0.0 {
                tut.double_click_warn = (tut.double_click_warn - dt).max(0.0);
            }
        }

        if self.selected_id.is_some() && self.radial_anim < 1.0 {
            self.radial_anim = (self.radial_anim + dt * 7.5).min(1.0);
        }

        // Tick faction boost timers
        for b in &mut self.boosts {
            if b.speed_rem > 0.0 {
                b.speed_rem = (b.speed_rem - dt).max(0.0);
            }
            if b.defense_rem > 0.0 {
                b.defense_rem = (b.defense_rem - dt).max(0.0);
            }
            if b.prod_rem > 0.0 {
                b.prod_rem = (b.prod_rem - dt).max(0.0);
            }
        }

        // Exact Jelly Go Power-Up ("Giving Powers") algorithm (_-HQ._-BZ & _-0D._-3q):
        // Fires once per non-tutorial match at 30..60s onto a Neutral building (< 0.9 * maxDefense),
        // descends at 60 px/s under bonuslight, and grants faction-wide boosts on capture!
        if self.mode == StageMode::InteractiveArena
            && self.outcome == MatchOutcome::Playing
            && self.tutorial.is_none()
            && !self.generators.is_empty()
        {
            if let Some(orb) = &mut self.bonus_orb {
                orb.pulse += dt * 4.2;
                if !orb.landed {
                    orb.y += 60.0 * dt;
                    if orb.y >= orb.target_y {
                        orb.y = orb.target_y;
                        orb.landed = true;
                    }
                }
                if orb.landed {
                    let tid = orb.target_id;
                    let kind = orb.kind;
                    let fac = self.generators[tid].faction;
                    if fac != Faction::Neutral {
                        self.activate_bonus(fac, kind, tid);
                        self.bonus_orb = None;
                    }
                }
            } else if !self.bonus_dispatched {
                self.bonus_spawn_timer -= dt;
                if self.bonus_spawn_timer <= 0.0 {
                    self.bonus_dispatched = true;
                    let _ = self.spawn_bonus_orb();
                }
            }
        }

        let mut spawned_bubbles = Vec::new();
        let mut spawned_tags = Vec::new();
        let boosts_copy = self.boosts;

        for g in &mut self.generators {
            g.phase += dt * 3.1;
            if g.morph_timer > 0.0 {
                g.morph_timer = (g.morph_timer - dt).max(0.0);
            }
            if g.capture_splash > 0.0 {
                g.capture_splash = (g.capture_splash - dt).max(0.0);
            }
            if g.bounce_t > 0.0 {
                g.bounce_t = (g.bounce_t - dt * 3.0).max(0.0);
            }
            if g.crystal_glow > 0.0 {
                g.crystal_glow = (g.crystal_glow - dt * 2.6).max(0.0);
            }

            if let Some(weapon) = g.active_lab_weapon() {
                if !g.frozen {
                    let rate = if g.lab_ready.is_some() || g.lab_charge.is_some() {
                        3.6
                    } else {
                        1.4
                    };
                    g.bubble_accum += dt * rate;
                    while g.bubble_accum >= 1.0 {
                        g.bubble_accum -= 1.0;
                        let coil_side = if ((self.time * 13.0) as i32) % 2 == 0 {
                            -7.0
                        } else {
                            7.0
                        };
                        let jitter = ((self.time * 19.3 + g.phase).sin()) * 3.5;
                        spawned_bubbles.push(WeaponBubble {
                            x: g.x + coil_side + jitter,
                            y: g.y - 34.0,
                            vx: ((self.time * 7.1 + g.phase).cos()) * 6.0,
                            vy: -(22.0 + ((g.phase * 3.0).sin().abs()) * 12.0),
                            radius: 3.0 + ((self.time * 5.0).sin().abs()) * 1.5,
                            weapon,
                            t: 0.0,
                            duration: 1.05,
                        });
                    }
                }
            }

            if let Some((weapon, mut elapsed, total)) = g.lab_charge {
                if self.mode == StageMode::InteractiveArena
                    && (g.faction == Faction::Neutral || g.frozen || g.units < weapon.cost())
                {
                    g.lab_charge = None;
                } else {
                    elapsed += dt;
                    if elapsed >= total {
                        if self.mode == StageMode::InteractiveArena {
                            g.lab_charge = None;
                            g.lab_ready = Some(weapon);
                            if g.faction == Faction::Blue {
                                if let Some(tut) = &mut self.tutorial {
                                    tut.lab_loaded_once = true;
                                    if tut.level == 8 {
                                        tut.step = 1;
                                    } else if tut.level == 9 {
                                        tut.step = 2;
                                    }
                                }
                            }
                            spawned_tags.push(FloatingTag {
                                x: g.x,
                                y: g.y - 46.0,
                                text: format!("{} Ready!", weapon.label()),
                                color: weapon.fume_rgb(),
                                t: 0.0,
                                duration: 1.1,
                            });
                        } else {
                            g.lab_charge = Some((weapon, 0.0, total));
                        }
                    } else {
                        g.lab_charge = Some((weapon, elapsed, total));
                    }
                }
            }

            if self.mode != StageMode::InteractiveArena || self.outcome != MatchOutcome::Playing {
                continue;
            }

            let mut stats = g.stats();
            if g.faction != Faction::Neutral && boosts_copy[g.faction as usize].prod_rem > 0.0 && stats.prod > 0.0 {
                stats.prod += 1.0;
            }

            if g.faction != Faction::Neutral
                && !g.frozen
                && !g.infected
                && !g.is_locked()
                && stats.prod > 0.0
                && g.units < stats.cap
            {
                g.prod_accum += dt * stats.prod;
                if g.prod_accum >= 1.0 {
                    let inc = g.prod_accum.floor() as i32;
                    g.prod_accum -= inc as f32;
                    g.units = (g.units + inc).min(stats.cap);
                    if g.faction == Faction::Blue {
                        self.stats.jellies_produced += inc as u32;
                    }
                }
            } else {
                g.prod_accum = 0.0;
            }

            if !g.is_locked() && (g.units > stats.cap || (g.infected && g.units > 0)) {
                g.decay_accum += dt;
                while g.decay_accum >= DECAY_TICK_DT {
                    g.decay_accum -= DECAY_TICK_DT;
                    if g.units > 0 {
                        g.units -= 1;
                    }
                }
            } else {
                g.decay_accum = 0.0;
            }

            if g.turret_cooldown > 0.0 {
                g.turret_cooldown = (g.turret_cooldown - dt).max(0.0);
            }
        }
        self.weapon_bubbles.extend(spawned_bubbles);
        self.tags.extend(spawned_tags);

        // Fort crystal targeting & firing (Range = 159.0, Speed = 200.0, Dmg = 2)
        // Neutral Forts defend against ALL incoming packets; colored Forts spare only their own color.
        if self.mode == StageMode::InteractiveArena && self.outcome == MatchOutcome::Playing {
            let mut new_bolts = Vec::new();
            for g in &mut self.generators {
                if g.kind != GeneratorKind::Fort || g.frozen || g.is_locked() {
                    continue;
                }
                let firerate = g.stats().firerate;
                if firerate <= 0.0 {
                    continue;
                }
                let mut best: Option<(u32, f32, f32, f32)> = None;
                for p in &self.packets {
                    if p.faction == g.faction || p.arrive_timer > 0.0 {
                        continue;
                    }
                    let dx = p.x - g.x;
                    let dy = p.y - g.y;
                    let d2 = dx * dx + dy * dy;
                    if d2 <= FORT_RANGE * FORT_RANGE && best.map_or(true, |b| d2 < b.3) {
                        best = Some((p.id, dx, dy, d2));
                    }
                }
                if let Some((pid, dx, dy, d2)) = best {
                    g.aim_angle = dy.atan2(dx);
                    if g.turret_cooldown <= 0.0 {
                        g.turret_cooldown = 1.0 / firerate;
                        g.crystal_glow = 1.0;
                        let crest_x = g.x;
                        let crest_y = g.y - 26.0;
                        let bx = g.x + dx - crest_x;
                        let by = g.y + dy - crest_y;
                        let d = (bx * bx + by * by).sqrt().max(d2.sqrt()).max(1.0);
                        new_bolts.push(TurretBolt {
                            x: crest_x,
                            y: crest_y,
                            vx: (bx / d) * FORT_BOLT_SPEED,
                            vy: (by / d) * FORT_BOLT_SPEED,
                            faction: g.faction,
                            target_packet_id: pid,
                            ttl: 1.2,
                        });
                    }
                }
            }
            if !new_bolts.is_empty() {
                self.sound_events |= SFX_BOLT;
                self.bolts.extend(new_bolts);
            }
        }

        // Update crystal bolts
        let mut i = 0;
        while i < self.bolts.len() {
            self.bolts[i].ttl -= dt;
            if self.bolts[i].ttl <= 0.0 {
                self.bolts.swap_remove(i);
                continue;
            }
            let tid = self.bolts[i].target_packet_id;
            if let Some(pkt) = self.packets.iter().find(|p| p.id == tid) {
                let dx = pkt.x - self.bolts[i].x;
                let dy = pkt.y - self.bolts[i].y;
                let d = (dx * dx + dy * dy).sqrt().max(0.001);
                self.bolts[i].vx = (dx / d) * FORT_BOLT_SPEED;
                self.bolts[i].vy = (dy / d) * FORT_BOLT_SPEED;
            }
            self.bolts[i].x += self.bolts[i].vx * dt;
            self.bolts[i].y += self.bolts[i].vy * dt;

            let bx = self.bolts[i].x;
            let by = self.bolts[i].y;
            let bfac = self.bolts[i].faction;
            let mut hit_idx = None;
            for (pi, p) in self.packets.iter().enumerate() {
                if p.faction != bfac && p.arrive_timer <= 0.0 {
                    let dx = p.x - bx;
                    let dy = p.y - by;
                    let hr = p.radius() + 8.0;
                    if dx * dx + dy * dy <= hr * hr {
                        hit_idx = Some(pi);
                        break;
                    }
                }
            }
            if let Some(pi) = hit_idx {
                let dmg = FORT_BOLT_DAMAGE.min(self.packets[pi].units);
                if bfac == Faction::Blue {
                    self.stats.killed_fort += dmg;
                }
                self.packets[pi].units -= FORT_BOLT_DAMAGE;
                self.splashes.push(SplashEffect {
                    x: bx,
                    y: by,
                    faction: bfac,
                    t: 0.0,
                    duration: 0.25,
                    max_radius: 22.0,
                });
                if self.packets[pi].units <= 0 {
                    self.packets.swap_remove(pi);
                }
                self.bolts.swap_remove(i);
                continue;
            }
            i += 1;
        }

        if self.mode == StageMode::InteractiveArena && self.outcome == MatchOutcome::Playing {
            self.step_packets(dt);
            self.merge_packets();
            if self.ai_enabled {
                self.step_ais(dt);
            }
            self.check_win_lose();
        } else if self.mode == StageMode::GeneratorFillLab {
            for p in &mut self.packets {
                p.phase += dt * 7.0;
                p.anim_phase = (p.anim_phase + dt * TAU * (60.0 / 39.0)) % TAU;
                p.x += p.vx * dt;
                p.y += p.vy * dt;
            }
            self.packets
                .retain(|p| p.x > -40.0 && p.x < LOGICAL_W + 40.0 && p.y > -40.0 && p.y < LOGICAL_H + 40.0);
        } else {
            for p in &mut self.packets {
                p.phase += dt * 7.0;
                p.anim_phase = (p.anim_phase + dt * TAU * (60.0 / 39.0)) % TAU;
            }
        }

        self.splashes.retain_mut(|s| {
            s.t += dt;
            s.t < s.duration
        });
        self.lab_beams.retain_mut(|b| {
            b.t += dt;
            b.t < b.duration
        });
        self.weapon_bubbles.retain_mut(|b| {
            b.t += dt;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.t < b.duration
        });
        self.tags.retain_mut(|tg| {
            tg.t += dt;
            tg.y -= dt * 18.0;
            tg.t < tg.duration
        });
        if self.combo_timer > 0.0 {
            self.combo_timer -= dt;
            if self.combo_timer <= 0.0 {
                self.combo_timer = 0.0;
                self.combo_count = 0;
            }
        }
        self.update_hud_shares(dt);
    }

    /// Exact Jelly Go _-BZ() selector: only Neutral buildings sorted ascending by ceil(n * def),
    /// filtered to strength < 0.9 * maxDefense (fallback all neutrals if tied), then random pick.
    pub fn spawn_bonus_orb(&mut self) -> bool {
        let mut neutrals: Vec<(usize, i32)> = self
            .generators
            .iter()
            .filter(|g| g.faction == Faction::Neutral)
            .map(|g| {
                let eff_def = self.effective_stats(g).def;
                let strength = ((g.units as f32) * eff_def).ceil() as i32;
                (g.id, strength)
            })
            .collect();
        if neutrals.is_empty() {
            return false;
        }
        neutrals.sort_by_key(|&(_, s)| s);
        let max_def = neutrals.last().map(|&(_, s)| s).unwrap_or(0);
        let cutoff = ((max_def as f32) * 0.9).ceil() as i32;
        let pool: Vec<usize> = neutrals
            .iter()
            .filter(|&&(_, s)| s < cutoff)
            .map(|&(id, _)| id)
            .collect();
        let candidates: Vec<usize> = if pool.is_empty() {
            neutrals.into_iter().map(|(id, _)| id).collect()
        } else {
            pool
        };
        let r1 = self.next_rand();
        let r2 = self.next_rand();
        let idx = ((r1 * candidates.len() as f32) as usize).min(candidates.len() - 1);
        let tid = candidates[idx];
        let kind = match (r2 * 3.0) as u32 {
            0 => BonusKind::Speed,
            1 => BonusKind::Defense,
            _ => BonusKind::Production,
        };
        self.spawn_bonus_orb_on(tid, kind);
        true
    }

    pub fn spawn_bonus_orb_on(&mut self, tid: usize, kind: BonusKind) {
        if tid >= self.generators.len() {
            return;
        }
        let g = &self.generators[tid];
        self.bonus_orb = Some(BonusOrb {
            target_id: tid,
            kind,
            x: g.x,
            y: -50.0,
            target_y: g.y - 38.0,
            landed: false,
            pulse: 0.0,
        });
        self.tags.push(FloatingTag {
            x: g.x,
            y: (g.y - 54.0).max(56.0),
            text: format!("{} Orb!", kind.label()),
            color: kind.rgb(),
            t: 0.0,
            duration: 1.8,
        });
    }

    pub fn active_bonus_badges(&self) -> Vec<(Faction, BonusKind, f32, f32)> {
        let mut out = Vec::new();
        for fi in 0..6u32 {
            let fac = Faction::from_u32(fi);
            if fac == Faction::Neutral {
                continue;
            }
            let b = self.boosts[fi as usize];
            if b.prod_rem > 0.0 {
                out.push((fac, BonusKind::Production, b.prod_rem, BonusKind::Production.duration()));
            }
            if b.defense_rem > 0.0 {
                out.push((fac, BonusKind::Defense, b.defense_rem, BonusKind::Defense.duration()));
            }
            if b.speed_rem > 0.0 {
                out.push((fac, BonusKind::Speed, b.speed_rem, BonusKind::Speed.duration()));
            }
        }
        out
    }

    fn activate_bonus(&mut self, fac: Faction, kind: BonusKind, building_id: usize) {
        let dur = kind.duration();
        let b = &mut self.boosts[fac as usize];
        match kind {
            BonusKind::Speed => b.speed_rem = dur,
            BonusKind::Defense => b.defense_rem = dur,
            BonusKind::Production => b.prod_rem = dur,
        }
        if fac == Faction::Blue {
            self.stats.bonuses_picked += 1;
        }
        self.sound_events |= SFX_BONUS;
        let g = &self.generators[building_id];
        self.splashes.push(SplashEffect {
            x: g.x,
            y: g.y,
            faction: fac,
            t: 0.0,
            duration: 0.65,
            max_radius: 74.0,
        });
        self.tags.push(FloatingTag {
            x: g.x,
            y: g.y - 52.0,
            text: format!("{} {}!", fac.name(), kind.label()),
            color: kind.rgb(),
            t: 0.0,
            duration: 1.6,
        });
    }

    fn check_win_lose(&mut self) {
        if self.outcome != MatchOutcome::Playing || self.generators.is_empty() {
            return;
        }
        let has_player_bldg = self.generators.iter().any(|g| g.faction == Faction::Blue);
        let has_player_pkt = self.packets.iter().any(|p| p.faction == Faction::Blue);
        if !has_player_bldg && !has_player_pkt {
            self.outcome = MatchOutcome::Defeat;
            self.sound_events |= SFX_DEFEAT;
            return;
        }
        let has_enemy_bldg = self
            .generators
            .iter()
            .any(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral);
        let has_enemy_pkt = self
            .packets
            .iter()
            .any(|p| p.faction != Faction::Blue && p.faction != Faction::Neutral);
        if !has_enemy_bldg && !has_enemy_pkt {
            self.outcome = MatchOutcome::Victory;
            let (score, stars) = self.calculate_score();
            self.final_score = score;
            self.final_stars = stars;
            self.sound_events |= SFX_VICTORY;
        }
    }

    pub(crate) fn step_packets(&mut self, dt: f32) {
        let mut arrivals: Vec<(usize, Faction, i32)> = Vec::new();
        for p in &mut self.packets {
            p.phase += dt * 9.0;
            p.anim_phase = (p.anim_phase + dt * TAU * (60.0 / 39.0)) % TAU;
            if p.launch_timer > 0.0 {
                p.launch_timer = (p.launch_timer - dt).max(0.0);
            }
            if p.arrive_timer > 0.0 {
                p.arrive_timer -= dt;
                continue;
            }
            let dst = &self.generators[p.dst_id];
            let dst_pt = (dst.x, dst.y);

            // Advance waypoint queue only when capsule LOS to next_pt is truly wall-clear (_-Pk)
            while p.waypoints.len() > 1 {
                let wp0 = p.waypoints[0];
                let d0 = (wp0.0 - p.x).hypot(wp0.1 - p.y);
                let next_pt = p.waypoints[1];
                let can_cut = p.launch_timer <= 0.45
                    && d0 <= 24.0
                    && clear_capsule_los(p.x, p.y, next_pt.0, next_pt.1, &self.walls, 10.2);
                if d0 <= 14.0 || can_cut {
                    p.waypoints.remove(0);
                } else {
                    break;
                }
            }

            let (tx, ty) = p.waypoints.first().copied().unwrap_or(dst_pt);
            let dx = tx - p.x;
            let dy = ty - p.y;
            let dist = (dx * dx + dy * dy).sqrt();
            if p.waypoints.len() <= 1
                && dist <= 22.0
                && clear_capsule_los(p.x, p.y, dst_pt.0, dst_pt.1, &self.walls, 9.8)
            {
                arrivals.push((p.dst_id, p.faction, p.units));
                p.arrive_timer = 0.001;
                p.units = 0;
                continue;
            }
            if dist <= 1.0 && p.waypoints.len() > 1 {
                p.waypoints.remove(0);
                continue;
            }
            // Authentic Jelly Go launch ease (slower while blooming for 0.45s, then full speed)
            let eff_speed = if p.launch_timer > 0.45 {
                p.speed * 0.55
            } else {
                p.speed
            };
            let nx = dx / dist.max(0.001);
            let ny = dy / dist.max(0.001);
            p.vx = nx * eff_speed;
            p.vy = ny * eff_speed;
            let old_x = p.x;
            let old_y = p.y;
            let next_x = old_x + p.vx * dt;
            let next_y = old_y + p.vy * dt;
            let (rx, ry, collided) = resolve_packet_wall_collision(
                old_x,
                old_y,
                next_x,
                next_y,
                9.5,
                &self.walls,
            );
            p.x = rx;
            p.y = ry;
            if collided
                && p.waypoints.len() <= 1
                && !clear_capsule_los(p.x, p.y, tx, ty, &self.walls, 9.8)
            {
                let detour = steer_around_walls(p.x, p.y, tx, ty, &self.walls);
                if (detour.0 - tx).hypot(detour.1 - ty) > 6.0
                    && (detour.0 - p.x).hypot(detour.1 - p.y) > 8.0
                {
                    p.waypoints.insert(0, detour);
                }
            }
        }
        self.packets.retain(|p| p.units > 0);

        for (dst_id, fac, units) in arrivals {
            self.apply_packet_arrival(dst_id, fac, units);
        }
    }

    pub(crate) fn merge_packets(&mut self) {
        let n = self.packets.len();
        if n < 2 {
            return;
        }
        let mut removed = vec![false; n];
        for i in 0..n {
            if removed[i] || self.packets[i].units <= 0 {
                continue;
            }
            for j in (i + 1)..n {
                if removed[j] || self.packets[j].units <= 0 {
                    continue;
                }
                if self.packets[i].faction == self.packets[j].faction
                    && self.packets[i].dst_id == self.packets[j].dst_id
                    && self.packets[i].src_id == self.packets[j].src_id
                {
                    let dx = self.packets[i].x - self.packets[j].x;
                    let dy = self.packets[i].y - self.packets[j].y;
                    if dx * dx + dy * dy <= PACKET_MERGE_DIST * PACKET_MERGE_DIST
                        && clear_capsule_los(
                            self.packets[i].x,
                            self.packets[i].y,
                            self.packets[j].x,
                            self.packets[j].y,
                            &self.walls,
                            11.5,
                        )
                    {
                        let sum = (self.packets[i].units + self.packets[j].units)
                            .min(PACKET_MAX_UNITS);
                        self.packets[i].units = sum;
                        removed[j] = true;
                    }
                }
            }
        }
        let mut idx = 0;
        self.packets.retain(|_| {
            let keep = !removed[idx];
            idx += 1;
            keep
        });
    }

    pub fn ai_kind_for(&self, fac: Faction) -> Option<LevelAi> {
        self.ais.iter().find(|a| a.faction == fac).map(|a| a.kind)
    }

    pub(crate) fn notify_ai_under_attack(&mut self, defender: Faction, attacker: Faction) {
        if defender == Faction::Neutral || defender == Faction::Blue || attacker == defender {
            return;
        }
        let faction_units = |f: Faction| -> i32 {
            self.generators
                .iter()
                .filter(|g| g.faction == f)
                .map(|g| g.units)
                .sum()
        };
        let atk_power = faction_units(attacker);
        for a in &mut self.ais {
            if a.faction == defender {
                match a.locked_rival {
                    None => a.locked_rival = Some(attacker),
                    Some(prev) => {
                        let prev_power = faction_units(prev);
                        if prev_power == 0 || atk_power > prev_power {
                            a.locked_rival = Some(attacker);
                        }
                    }
                }
            }
        }
    }

    pub fn apply_packet_arrival(&mut self, dst_id: usize, fac: Faction, units: i32) {
        let def = self.effective_stats(&self.generators[dst_id]).def;
        let (gx, gy, cur_fac, cur_units) = {
            let g = &mut self.generators[dst_id];
            g.bounce_t = g.bounce_t.max(0.55);
            if g.faction == fac {
                g.units = (g.units + units).min(PACKET_MAX_UNITS);
                g.capture_splash = 0.22;
                g.splash_faction = Some(fac);
                return;
            }
            (g.x, g.y, g.faction, g.units)
        };
        self.notify_ai_under_attack(cur_fac, fac);
        let effective_atk = (units as f32) / def;
        if fac == Faction::Blue && cur_fac != Faction::Blue {
            let lost = (effective_atk.floor() as i32).min(cur_units);
            self.stats.killed += lost.max(0);
        }
        if (cur_units == 0 && units > 0) || effective_atk > cur_units as f32 {
            let leftover = (units - ((cur_units as f32) * def).ceil() as i32).max(1);
            {
                let g = &mut self.generators[dst_id];
                g.faction = fac;
                g.units = leftover;
                g.frozen = false;
                g.infected = false;
                g.lab_charge = None;
                g.lab_ready = None;
                g.capture_splash = 0.50;
                g.splash_faction = Some(fac);
                g.bounce_t = 1.0;
            }
            if fac == Faction::Blue {
                self.stats.captured_total += 1;
                // Chain pressure: each Blue capture inside the window extends the run.
                if self.combo_timer > 0.0 {
                    self.combo_count += 1;
                } else {
                    self.combo_count = 1;
                }
                self.combo_timer = COMBO_WINDOW;
                if self.combo_count >= 2 {
                    self.tags.push(FloatingTag {
                        x: gx,
                        y: gy - 74.0,
                        text: format!("x{} CHAIN!", self.combo_count),
                        color: [255, 214, 92],
                        t: 0.0,
                        duration: 1.1,
                    });
                }
                if cur_fac == Faction::Neutral {
                    self.stats.captured_neutral += 1;
                    if let Some(tut) = &mut self.tutorial {
                        if tut.level == 2 && tut.step < 2 {
                            tut.step = 2;
                        }
                    }
                }
            }
            if !fac.is_playable() {
                self.selected_ids.retain(|&id| id != dst_id);
                self.sync_selected_primary();
            }
            self.sound_events |= SFX_CAPTURE;
            self.splashes.push(SplashEffect {
                x: gx,
                y: gy,
                faction: fac,
                t: 0.0,
                duration: 0.45,
                max_radius: 54.0,
            });
            self.tags.push(FloatingTag {
                x: gx,
                y: gy - 42.0,
                text: "Captured!".to_string(),
                color: fac.palette().1,
                t: 0.0,
                duration: 0.9,
            });
        } else {
            {
                let g = &mut self.generators[dst_id];
                g.units = (g.units - (effective_atk.floor() as i32)).max(0);
                g.capture_splash = 0.18;
                g.splash_faction = Some(fac);
            }
            self.sound_events |= SFX_FIGHT;
            self.splashes.push(SplashEffect {
                x: gx,
                y: gy,
                faction: fac,
                t: 0.0,
                duration: 0.25,
                max_radius: 32.0,
            });
        }
    }

    pub fn send_units(&mut self, src_id: usize, dst_id: usize, ratio: f32) -> bool {
        if src_id == dst_id || src_id >= self.generators.len() || dst_id >= self.generators.len() {
            return false;
        }
        let speed = self.effective_stats(&self.generators[src_id]).speed;
        let (fac, units, sx, sy, can_send, lab_busy) = {
            let g = &self.generators[src_id];
            let busy = g.kind == GeneratorKind::Lab
                && (g.lab_charge.is_some() || g.lab_ready.is_some());
            (
                g.faction,
                g.units,
                g.x,
                g.y,
                !g.is_locked() && !g.frozen && g.faction != Faction::Neutral && !busy,
                busy,
            )
        };
        if lab_busy {
            if fac == Faction::Blue {
                self.tags.push(FloatingTag {
                    x: sx,
                    y: sy - 46.0,
                    text: "Cancel Lab chemical first!".to_string(),
                    color: [0xFF, 0x9E, 0x5E],
                    t: 0.0,
                    duration: 1.0,
                });
                self.sound_events |= SFX_CANCEL;
            }
            return false;
        }
        if !can_send || units <= 0 || !self.can_reach(src_id, dst_id) {
            return false;
        }
        let send_n = if ratio >= 0.99 {
            units
        } else {
            ((units as f32) * ratio).round() as i32
        };
        if send_n <= 0 {
            return false;
        }
        let waypoints = self.compute_packet_path(src_id, dst_id);
        if waypoints.is_empty() {
            return false;
        }
        self.generators[src_id].units -= send_n;
        self.generators[src_id].bounce_t = 0.8;
        // Send release: the jelly visibly squeezes the slime out. A negative
        // max_radius marks an inward collapse in the renderer, so this needs no new
        // effect type and no new field.
        self.splashes.push(SplashEffect {
            x: sx,
            y: sy,
            faction: fac,
            t: 0.0,
            duration: 0.32,
            max_radius: -34.0,
        });
        let first_pt = waypoints[0];
        let dx = first_pt.0 - sx;
        let dy = first_pt.1 - sy;
        let d = (dx * dx + dy * dy).sqrt().max(1.0);
        let (spawn_x, spawn_y, _) = resolve_packet_wall_collision(
            sx,
            sy,
            sx + (dx / d) * 16.0,
            sy + (dy / d) * 16.0,
            9.5,
            &self.walls,
        );
        let pid = self.next_packet_id;
        self.next_packet_id += 1;
        // Exact Jelly Go speed: strictly `source.speed` (+ bonus speed), never multiplied by count!
        self.packets.push(Packet {
            id: pid,
            faction: fac,
            src_id,
            dst_id,
            units: send_n,
            x: spawn_x,
            y: spawn_y,
            vx: (dx / d) * speed,
            vy: (dy / d) * speed,
            speed,
            launch_timer: 0.9,
            arrive_timer: 0.0,
            phase: (pid as f32) * 0.7,
            anim_phase: (pid as f32) * 0.4,
            waypoints,
        });
        if fac == Faction::Blue {
            self.sound_events |= SFX_LAUNCH;
            if let Some(tut) = &mut self.tutorial {
                if tut.level == 1 && tut.step == 1 {
                    tut.step = 2;
                }
                if ratio >= 0.99 && (tut.level == 1 || tut.level == 2) {
                    let home_units: i32 = self
                        .generators
                        .iter()
                        .filter(|g| g.faction == Faction::Blue)
                        .map(|g| g.units)
                        .sum();
                    if home_units < 5 && self.generators.iter().filter(|g| g.faction == Faction::Blue).count() <= 1 {
                        tut.double_click_warn = 3.0;
                    }
                }
            }
        }
        true
    }

    pub fn send_from_sources(&mut self, sources: &[usize], dst_id: usize, ratio: f32) -> usize {
        let mut count = 0;
        let snapshot = sources.to_vec();
        for src_id in snapshot {
            if self.send_units(src_id, dst_id, ratio) {
                count += 1;
            }
        }
        count
    }

    pub fn apply_lab_weapon(&mut self, lab_id: usize, weapon: LabWeapon, target_id: usize) -> bool {
        if lab_id >= self.generators.len() || target_id >= self.generators.len() {
            return false;
        }
        let (fac, units) = {
            let l = &self.generators[lab_id];
            (l.faction, l.units)
        };
        let cost = weapon.cost();
        if fac == Faction::Neutral || units < cost {
            return false;
        }
        // In Jelly Go (_-HQ.as), Boss buildings are immune to Lab weapons!
        if self.generators[target_id].kind == GeneratorKind::Boss {
            let tx = self.generators[target_id].x;
            let ty = self.generators[target_id].y;
            if fac == Faction::Blue {
                self.tags.push(FloatingTag {
                    x: tx,
                    y: ty - 48.0,
                    text: "Boss Immune!".to_string(),
                    color: [0xFF, 0xA8, 0x4C],
                    t: 0.0,
                    duration: 1.0,
                });
            }
            return false;
        }
        self.generators[lab_id].units -= cost;
        self.generators[lab_id].lab_ready = None;
        self.generators[lab_id].bounce_t = 0.9;
        let lx = self.generators[lab_id].x;
        let ly = self.generators[lab_id].y - 14.0 * self.generators[lab_id].scale;
        let tx = self.generators[target_id].x;
        let ty = self.generators[target_id].y;
        self.lab_beams.push(LabBeam {
            x1: lx,
            y1: ly,
            x2: tx,
            y2: ty,
            weapon,
            t: 0.0,
            duration: 0.55,
        });
        self.sound_events |= if weapon == LabWeapon::Freeze {
            SFX_WEAPON | SFX_FREEZE
        } else {
            SFX_WEAPON
        };
        match weapon {
            LabWeapon::Freeze => {
                let t = &mut self.generators[target_id];
                t.faction = Faction::Neutral;
                t.frozen = true;
                t.infected = false;
                t.lab_charge = None;
                t.lab_ready = None;
                t.bounce_t = 0.8;
                if fac == Faction::Blue {
                    self.stats.lab_freezes += 1;
                    if let Some(tut) = &mut self.tutorial {
                        if tut.level == 8 {
                            tut.step = 2;
                        }
                    }
                }
                self.selected_ids.retain(|&id| id != target_id);
                self.sync_selected_primary();
                self.splashes.push(SplashEffect {
                    x: tx,
                    y: ty,
                    faction: Faction::Blue,
                    t: 0.0,
                    duration: 0.55,
                    max_radius: 60.0,
                });
                self.tags.push(FloatingTag {
                    x: tx,
                    y: ty - 44.0,
                    text: "Frozen!".to_string(),
                    color: weapon.fume_rgb(),
                    t: 0.0,
                    duration: 1.0,
                });
            }
            LabWeapon::Infect => {
                let t = &mut self.generators[target_id];
                t.infected = true;
                t.frozen = false;
                t.bounce_t = 0.8;
                if fac == Faction::Blue {
                    self.stats.lab_infects += 1;
                    if let Some(tut) = &mut self.tutorial {
                        if tut.level == 9 {
                            tut.step = 3;
                        }
                    }
                }
                self.splashes.push(SplashEffect {
                    x: tx,
                    y: ty,
                    faction: Faction::Green,
                    t: 0.0,
                    duration: 0.55,
                    max_radius: 60.0,
                });
                self.tags.push(FloatingTag {
                    x: tx,
                    y: ty - 44.0,
                    text: "Infected!".to_string(),
                    color: weapon.fume_rgb(),
                    t: 0.0,
                    duration: 1.0,
                });
            }
            LabWeapon::Capture => {
                let prev = self.generators[target_id].faction;
                let t = &mut self.generators[target_id];
                t.faction = fac;
                t.frozen = false;
                t.infected = false;
                t.capture_splash = 0.5;
                t.splash_faction = Some(fac);
                t.bounce_t = 1.0;
                if fac == Faction::Blue {
                    self.stats.lab_captures += 1;
                    self.stats.captured_total += 1;
                    if prev == Faction::Neutral {
                        self.stats.captured_neutral += 1;
                    }
                }
                self.splashes.push(SplashEffect {
                    x: tx,
                    y: ty,
                    faction: fac,
                    t: 0.0,
                    duration: 0.6,
                    max_radius: 66.0,
                });
                self.tags.push(FloatingTag {
                    x: tx,
                    y: ty - 44.0,
                    text: "Captured!".to_string(),
                    color: weapon.fume_rgb(),
                    t: 0.0,
                    duration: 1.0,
                });
            }
        }
        true
    }

    pub fn radial_buttons_for(&self, id: usize) -> Vec<RadialButton> {
        let Some(g) = self.generators.get(id) else {
            return Vec::new();
        };
        if !g.faction.is_playable() || !g.can_act() {
            return Vec::new();
        }
        let mut out = Vec::new();
        // 56 px for single-button rings; the House needs more so its three buttons
        // clear each other (see the angle note below).
        let ring_r = if g.kind == GeneratorKind::House {
            70.0
        } else {
            56.0
        } * g.scale.max(0.85);
        match g.kind {
            GeneratorKind::House => {
                if self.upgrades_locked {
                    return out;
                }
                // Three buttons on an arc. The old angles (-2.18/-1.57/-0.96) put the
                // centres 33.6 px apart on a 56 px ring while each button is 38 px
                // wide, so they literally overlapped -- the "Spawn"/"Fort"/"Lab" labels
                // and their costs collided in the screenshot. Widen the arc and push the
                // ring out so neighbouring buttons clear each other with a margin.
                let specs: [(RadialAction, f32, i32, &str); 3] = [
                    (RadialAction::BuildBarracks, -2.62, 5, "Spawn"),
                    (RadialAction::BuildFort, -1.57, 10, "Fort"),
                    (RadialAction::BuildLab, -0.52, 10, "Lab"),
                ];
                for (act, ang, cost, title) in specs {
                    out.push(RadialButton {
                        action: act,
                        x: g.x + ang.cos() * ring_r,
                        y: g.y + ang.sin() * ring_r,
                        radius: 19.0,
                        cost,
                        enabled: g.units >= cost,
                        title,
                    });
                }
            }
            GeneratorKind::Barracks | GeneratorKind::Fort => {
                if self.upgrades_locked {
                    return out;
                }
                if let Some(cost) = g.kind.next_upgrade_cost(g.level) {
                    out.push(RadialButton {
                        action: RadialAction::Upgrade,
                        x: g.x,
                        y: g.y - ring_r,
                        radius: 20.0,
                        cost,
                        enabled: g.units >= cost,
                        title: "Upgrade",
                    });
                }
            }
            GeneratorKind::Lab => {
                let mut items: Vec<(RadialAction, i32, &'static str, bool)> = Vec::new();
                let lab_busy = g.lab_charge.is_some() || g.lab_ready.is_some();
                if !self.upgrades_locked && !lab_busy {
                    if let Some(cost) = g.kind.next_upgrade_cost(g.level) {
                        items.push((RadialAction::Upgrade, cost, "Upgrade", g.units >= cost));
                    }
                }
                if lab_busy {
                    if let Some(w) = g.lab_ready {
                        items.push((
                            RadialAction::ChargeWeapon(w),
                            w.cost(),
                            "Fire!",
                            g.units >= w.cost(),
                        ));
                    }
                    items.push((RadialAction::CancelWeapon, 0, "Cancel", true));
                } else {
                    for w in [LabWeapon::Freeze, LabWeapon::Infect, LabWeapon::Capture] {
                        if g.level >= w.min_lab_level() {
                            items.push((
                                RadialAction::ChargeWeapon(w),
                                w.cost(),
                                w.label(),
                                g.units >= w.cost(),
                            ));
                        }
                    }
                }
                let n = items.len() as f32;
                if n > 0.0 {
                    let span = if n == 1.0 { 0.0 } else { 0.68 * (n - 1.0) };
                    let lab_ring_r = if lab_busy { ring_r + 32.0 } else { ring_r + 12.0 };
                    for (idx, (act, cost, title, enabled)) in items.into_iter().enumerate() {
                        let ang = -std::f32::consts::FRAC_PI_2
                            - span * 0.5
                            + if n > 1.0 { (idx as f32) * (span / (n - 1.0)) } else { 0.0 };
                        out.push(RadialButton {
                            action: act,
                            x: g.x + ang.cos() * lab_ring_r,
                            y: g.y + ang.sin() * lab_ring_r,
                            radius: 19.0,
                            cost,
                            enabled,
                            title,
                        });
                    }
                }
            }
            GeneratorKind::Boss => {}
        }
        out
    }

    pub fn execute_radial_action(&mut self, id: usize, action: RadialAction) -> bool {
        if id >= self.generators.len() {
            return false;
        }
        let (kind, level, units, can_act) = {
            let g = &self.generators[id];
            (g.kind, g.level, g.units, g.faction.is_playable() && g.can_act())
        };
        if !can_act {
            return false;
        }
        match action {
            RadialAction::BuildBarracks if !self.upgrades_locked && kind == GeneratorKind::House && units >= 5 => {
                let g = &mut self.generators[id];
                g.units -= 5;
                g.kind = GeneratorKind::Barracks;
                g.level = 0;
                g.morph_total = 0.8;
                g.morph_timer = 0.8;
                g.bounce_t = 1.0;
                self.stats.created_barracks += 1;
                self.stats.upgrades_cost += 5;
                self.sound_events |= SFX_UPGRADE;
                if let Some(tut) = &mut self.tutorial {
                    if tut.level == 10 {
                        tut.step = 1;
                    }
                }
                true
            }
            RadialAction::BuildFort if !self.upgrades_locked && kind == GeneratorKind::House && units >= 10 => {
                let g = &mut self.generators[id];
                g.units -= 10;
                g.kind = GeneratorKind::Fort;
                g.level = 0;
                g.morph_total = 0.8;
                g.morph_timer = 0.8;
                g.bounce_t = 1.0;
                self.stats.created_forts += 1;
                self.stats.upgrades_cost += 10;
                self.sound_events |= SFX_UPGRADE;
                if let Some(tut) = &mut self.tutorial {
                    if tut.level == 10 {
                        tut.step = 1;
                    }
                }
                true
            }
            RadialAction::BuildLab if !self.upgrades_locked && kind == GeneratorKind::House && units >= 10 => {
                let g = &mut self.generators[id];
                g.units -= 10;
                g.kind = GeneratorKind::Lab;
                g.level = 0;
                g.morph_total = 0.8;
                g.morph_timer = 0.8;
                g.bounce_t = 1.0;
                self.stats.created_labs += 1;
                self.stats.upgrades_cost += 10;
                self.sound_events |= SFX_UPGRADE;
                if let Some(tut) = &mut self.tutorial {
                    if tut.level == 10 {
                        tut.step = 1;
                    }
                }
                true
            }
            RadialAction::Upgrade if !self.upgrades_locked => {
                let lab_busy = {
                    let g = &self.generators[id];
                    g.kind == GeneratorKind::Lab
                        && (g.lab_charge.is_some() || g.lab_ready.is_some())
                };
                if lab_busy {
                    return false;
                }
                if let Some(cost) = kind.next_upgrade_cost(level) {
                    if units >= cost {
                        let g = &mut self.generators[id];
                        g.units -= cost;
                        g.level += 1;
                        g.morph_total = 0.8;
                        g.morph_timer = 0.8;
                        g.bounce_t = 1.0;
                        self.stats.upgrades_cost += cost;
                        self.sound_events |= SFX_UPGRADE;
                        if let Some(tut) = &mut self.tutorial {
                            tut.upgrade_count += 1;
                            if tut.level == 3 {
                                tut.step = 2;
                            } else if tut.level == 4 {
                                tut.step = 1;
                            } else if tut.level == 9 && tut.step == 0 {
                                tut.step = 1;
                            }
                        }
                        return true;
                    }
                }
                false
            }
            RadialAction::ChargeWeapon(w) if kind == GeneratorKind::Lab => {
                let g = &mut self.generators[id];
                if g.level >= w.min_lab_level() && g.units >= w.cost() {
                    g.lab_preview_weapon = w;
                    if g.lab_ready == Some(w) {
                        self.pending_weapon = Some((id, w));
                        self.sound_events |= SFX_SELECT;
                        return true;
                    }
                    if g.lab_charge.is_none() && g.lab_ready.is_none() {
                        g.lab_charge = Some((w, 0.0, LAB_CHARGE_TIME));
                        self.sound_events |= SFX_UPGRADE;
                        if let Some(tut) = &mut self.tutorial {
                            if tut.level == 8 && tut.step == 0 {
                                tut.step = 1;
                            }
                        }
                        return true;
                    }
                }
                false
            }
            RadialAction::CancelWeapon if kind == GeneratorKind::Lab => {
                let (had, gx, gy) = {
                    let g = &mut self.generators[id];
                    let h = g.lab_charge.is_some() || g.lab_ready.is_some();
                    g.lab_charge = None;
                    g.lab_ready = None;
                    if h {
                        g.bounce_t = 0.65;
                    }
                    (h, g.x, g.y)
                };
                if let Some((pid, _)) = self.pending_weapon {
                    if pid == id {
                        self.pending_weapon = None;
                    }
                }
                if had {
                    if let Some(tut) = &mut self.tutorial {
                        if tut.level == 8 && tut.step == 1 {
                            tut.step = 0;
                        }
                    }
                    self.tags.push(FloatingTag {
                        x: gx,
                        y: gy - 42.0,
                        text: "Cancelled".to_string(),
                        color: [0xFF, 0xB8, 0x70],
                        t: 0.0,
                        duration: 0.85,
                    });
                    self.sound_events |= SFX_CANCEL;
                }
                had
            }
            _ => false,
        }
    }

    pub fn stage_hit_generator(&self, lx: f32, ly: f32) -> Option<usize> {
        self.generators.iter().rev().find_map(|g| {
            let r = g.hit_radius();
            if (lx - g.x).powi(2) + (ly - g.y).powi(2) <= r * r {
                Some(g.id)
            } else {
                None
            }
        })
    }

    pub fn cursor_mode(&self) -> u32 {
        if self.mode != StageMode::InteractiveArena || self.outcome != MatchOutcome::Playing {
            return 0;
        }
        if self.pending_weapon.is_some() {
            return 2; // crosshair
        }
        if self.dragging_from.is_some() || self.marquee_start.is_some() {
            return 3; // grabbing
        }
        if self.hovered_radial.is_some() {
            return 1; // pointer
        }
        if let Some(hid) = self.hovered_id {
            let g = &self.generators[hid];
            if (g.faction.is_playable() && g.can_act())
                || (!self.selected_ids.is_empty() && !self.selected_ids.contains(&hid))
            {
                return 1;
            }
        }
        0
    }

    pub fn preview_radial_delta(&self, id: usize, action: RadialAction) -> Option<(&'static str, String)> {
        let g = self.generators.get(id)?;
        let cur = self.effective_stats(g);
        match action {
            RadialAction::Upgrade => {
                let cost = g.kind.next_upgrade_cost(g.level)?;
                let nxt = g.kind.stats(g.level + 1);
                let mut prod_nxt = nxt.prod;
                let mut def_nxt = nxt.def;
                if g.faction != Faction::Neutral {
                    let b = self.boosts[g.faction as usize];
                    if b.prod_rem > 0.0 && prod_nxt > 0.0 {
                        prod_nxt += 1.0;
                    }
                    if b.defense_rem > 0.0 {
                        def_nxt += 1.5;
                    }
                }
                let txt = format!(
                    "Prod +{:.1}->+{:.1}/s  ·  Cap {}->{}  ·  Def x{:.1}->x{:.1}",
                    cur.prod, prod_nxt, cur.cap, nxt.cap, cur.def, def_nxt
                );
                let head = if g.units >= cost { "UPGRADE READY" } else { "NEED MORE JELLIES" };
                Some((head, txt))
            }
            RadialAction::BuildBarracks => Some((
                "MORPH -> SPAWNER (-5)",
                "Prod +0.4/s  ·  Cap 10  ·  Fast jelly growth".to_string(),
            )),
            RadialAction::BuildFort => Some((
                "MORPH -> FORT (-10)",
                "Def x2.0  ·  Shoots enemy waves in range".to_string(),
            )),
            RadialAction::BuildLab => Some((
                "MORPH -> LAB (-10)",
                "Brews Freeze / Infect / Capture superweapons".to_string(),
            )),
            RadialAction::ChargeWeapon(w) => {
                let desc = match w {
                    LabWeapon::Freeze => format!("Turns target Neutral & halts firing ({} cost)", w.cost()),
                    LabWeapon::Infect => format!("Corrodes target units over time ({} cost)", w.cost()),
                    LabWeapon::Capture => format!("Instantly converts target building! ({} cost)", w.cost()),
                };
                let head = if g.lab_ready == Some(w) {
                    "CLICK TO AIM & FIRE"
                } else if g.units >= w.cost() {
                    "CLICK TO BREW"
                } else {
                    "NEED MORE JELLIES"
                };
                Some((head, desc))
            }
            RadialAction::CancelWeapon => Some((
                "CANCEL CHEMICAL",
                "Aborts preparation & unlocks sending jellies".to_string(),
            )),
        }
    }

    pub fn pointer_move(&mut self, canvas_x: f32, canvas_y: f32) {
        let lx = canvas_x - STAGE_OFFSET_X;
        let ly = canvas_y - STAGE_OFFSET_Y;
        self.pointer_x = lx;
        self.pointer_y = ly;
        self.hovered_radial = None;
        if self.mode == StageMode::InteractiveArena && self.selected_ids.len() == 1 && self.pending_weapon.is_none() {
            let sel = self.selected_ids[0];
            for (idx, btn) in self.radial_buttons_for(sel).into_iter().enumerate() {
                let d2 = (lx - btn.x).powi(2) + (ly - btn.y).powi(2);
                if d2 <= (btn.radius + 5.0).powi(2) {
                    self.hovered_radial = Some(idx);
                    break;
                }
            }
        }
        self.hovered_id = self.stage_hit_generator(lx, ly);
    }

    pub fn pointer_down(&mut self, canvas_x: f32, canvas_y: f32) {
        let lx = canvas_x - STAGE_OFFSET_X;
        let ly = canvas_y - STAGE_OFFSET_Y;
        self.pointer_x = lx;
        self.pointer_y = ly;

        if self.mode == StageMode::GeneratorFillLab && self.unit_focus.is_some() {
            if self.stage_hit_generator(lx, ly).is_some() {
                self.trigger_unit_anim(1);
            }
            return;
        }

        if self.mode != StageMode::InteractiveArena || self.outcome != MatchOutcome::Playing {
            return;
        }

        if let Some((lab_id, weapon)) = self.pending_weapon {
            if let Some(tid) = self.stage_hit_generator(lx, ly) {
                if self.apply_lab_weapon(lab_id, weapon, tid) {
                    self.pending_weapon = None;
                    return;
                }
            }
            self.pending_weapon = None;
        }

        if self.selected_ids.len() == 1 {
            let sel = self.selected_ids[0];
            for btn in self.radial_buttons_for(sel) {
                let d2 = (lx - btn.x).powi(2) + (ly - btn.y).powi(2);
                if d2 <= (btn.radius + 5.0).powi(2) {
                    if btn.enabled || matches!(btn.action, RadialAction::ChargeWeapon(_)) {
                        self.execute_radial_action(sel, btn.action);
                    }
                    return;
                }
            }
        }

        if let Some(hit_id) = self.stage_hit_generator(lx, ly) {
            let (hit_ready, hit_playable, hit_can_act) = {
                let hit_gen = &self.generators[hit_id];
                (
                    hit_gen.lab_ready,
                    hit_gen.faction.is_playable(),
                    hit_gen.can_act(),
                )
            };

            if self.last_target == Some(hit_id)
                && (self.time - self.last_send_time) < DOUBLE_CLICK_WINDOW
                && !self.last_sources.is_empty()
                && !self.shift_held
            {
                let sources = self.last_sources.clone();
                if self.send_from_sources(&sources, hit_id, 1.0) > 0 {
                    self.last_send_time = -10.0;
                    self.selected_ids.clear();
                    self.sync_selected_primary();
                    return;
                }
            }

            if self.shift_held && hit_playable && hit_can_act {
                if let Some(pos) = self.selected_ids.iter().position(|&id| id == hit_id) {
                    self.selected_ids.remove(pos);
                } else {
                    self.selected_ids.push(hit_id);
                }
                self.sound_events |= SFX_SELECT;
                self.sync_selected_primary();
                return;
            }

            if self.selected_ids == [hit_id] {
                if let Some(w) = hit_ready {
                    self.pending_weapon = Some((hit_id, w));
                    self.sound_events |= SFX_SELECT;
                    return;
                }
            }

            if !self.selected_ids.is_empty()
                && !self.selected_ids.iter().all(|&id| id == hit_id)
            {
                let sources = self.selected_ids.clone();
                if self.send_from_sources(&sources, hit_id, 0.5) > 0 {
                    self.last_sources = sources;
                    self.last_target = Some(hit_id);
                    self.last_send_time = self.time;
                    self.last_click_id = Some(hit_id);
                    self.last_click_time = self.time;
                    self.selected_ids.clear();
                    self.sync_selected_primary();
                    return;
                }
                if sources.len() == 1
                    && self.generators[sources[0]].kind == GeneratorKind::Lab
                    && (self.generators[sources[0]].lab_charge.is_some()
                        || self.generators[sources[0]].lab_ready.is_some())
                    && !hit_playable
                {
                    return;
                }
            }

            if hit_playable && hit_can_act {
                self.selected_ids = vec![hit_id];
                self.dragging_from = Some(hit_id);
                self.sound_events |= SFX_SELECT;
                if let Some(tut) = &mut self.tutorial {
                    tut.home_selected = true;
                    if (tut.level == 1 || tut.level == 2) && tut.step == 0 {
                        tut.step = 1;
                    } else if tut.level == 3 && tut.step == 0 {
                        tut.step = 1;
                    }
                }
                self.sync_selected_primary();
            } else {
                self.selected_ids.clear();
                self.sync_selected_primary();
            }
            self.last_click_id = Some(hit_id);
            self.last_click_time = self.time;
        } else {
            if !self.shift_held {
                self.selected_ids.clear();
                self.sync_selected_primary();
            }
            self.marquee_start = Some((lx, ly));
        }
    }

    pub fn pointer_up(&mut self, canvas_x: f32, canvas_y: f32) {
        let lx = canvas_x - STAGE_OFFSET_X;
        let ly = canvas_y - STAGE_OFFSET_Y;
        self.pointer_x = lx;
        self.pointer_y = ly;

        if let Some((x0, y0, x1, y1)) = self.marquee_rect() {
            if !self.shift_held {
                self.selected_ids.clear();
            }
            for g in &self.generators {
                if g.faction.is_playable()
                    && g.can_act()
                    && g.x >= x0 - MARQUEE_RADIUS
                    && g.x <= x1 + MARQUEE_RADIUS
                    && g.y >= y0 - MARQUEE_RADIUS
                    && g.y <= y1 + MARQUEE_RADIUS
                    && !self.selected_ids.contains(&g.id)
                {
                    self.selected_ids.push(g.id);
                }
            }
            if !self.selected_ids.is_empty() {
                self.sound_events |= SFX_SELECT;
                if let Some(tut) = &mut self.tutorial {
                    if (tut.level == 1 || tut.level == 2) && tut.step == 0 {
                        tut.step = 1;
                    }
                }
            }
            self.sync_selected_primary();
        }
        self.marquee_start = None;

        if let Some(src) = self.dragging_from.take() {
            if let Some(dst) = self.stage_hit_generator(lx, ly) {
                if dst != src {
                    if self.send_units(src, dst, 0.5) {
                        self.last_sources = vec![src];
                        self.last_target = Some(dst);
                        self.last_send_time = self.time;
                    }
                    self.selected_ids.clear();
                    self.sync_selected_primary();
                }
            }
        }
    }

    /// Colour and strength of the full-screen spell flash, if a spell is mid-cast.
    ///
    /// The report's most prominent spell feedback is *全屏色调变化* -- the whole screen
    /// shifts hue toward the spell's colour (freeze blue, infect green, capture purple).
    /// Ours only had a beam and a ring on the target, so casting felt local instead of
    /// dramatic.
    ///
    /// Derived from `lab_beams` rather than a separate timer field: the beam already
    /// carries weapon, colour and its own clock, and duplicating that into another
    /// field would be two sources of truth to keep in sync. The tint rides the first
    /// third of the beam and then fades out, so it reads as an impact, not a filter.
    pub fn spell_flash(&self) -> Option<([u8; 3], u8)> {
        let beam = self
            .lab_beams
            .iter()
            .max_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal))?;
        let p = (beam.t / beam.duration).clamp(0.0, 1.0);
        // Full strength on the cast frame itself, hold briefly, then decay out by ~70%
        // of the beam.
        //
        // The first version ramped *in* over 8% of the beam and returned None at p == 0,
        // so the flash was invisible on the exact frame the player pressed the button --
        // the one frame they are looking at. The test caught it.
        const HOLD: f32 = 0.12;
        const FADE_END: f32 = 0.70;
        let strength = if p <= HOLD {
            1.0
        } else {
            1.0 - ((p - HOLD) / (FADE_END - HOLD)).clamp(0.0, 1.0)
        };
        if strength <= 0.0 {
            return None;
        }
        let c = beam.weapon.fume_rgb();
        // 68 max, tuned by measurement rather than by eye. At 96 the board read as
        // washed teal and the green faction bar looked cyan, which is a false readout --
        // the bar is information, not decoration. Sampled contrast at 96 still held
        // (digits 110, bar 235, unchanged from the un-flashed shot), so this is not
        // about legibility, it is about not misreporting colour.
        Some((c, (strength * 68.0) as u8))
    }

    pub fn faction_power_totals(&self) -> Vec<(Faction, i32)> {
        let order = [
            Faction::Blue,
            Faction::Red,
            Faction::Green,
            Faction::Orange,
            Faction::Black,
        ];
        let mut out = Vec::new();
        for f in order {
            let mut sum = 0;
            for g in &self.generators {
                if g.faction == f {
                    sum += g.units.max(1);
                }
            }
            for p in &self.packets {
                if p.faction == f {
                    sum += p.units;
                }
            }
            if sum > 0 {
                out.push((f, sum));
            }
        }
        out
    }

    pub fn ambient_bubble_pos(&self, idx: usize) -> (f32, f32, f32) {
        let fi = idx as f32;
        let x = ((fi * 173.3 + (self.time * 8.0 + fi).sin() * 12.0) % (CANVAS_W as f32 - 120.0))
            + 60.0;
        let speed = 12.0 + (idx % 5) as f32 * 4.0;
        let y = (CANVAS_H as f32) - ((self.time * speed + fi * 97.0) % (CANVAS_H as f32));
        let r = 3.0 + (idx % 4) as f32 * 1.4;
        (x, y, r)
    }
}

