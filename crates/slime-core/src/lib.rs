use std::f32::consts::TAU;

pub const LOGICAL_W: f32 = 800.0;
pub const LOGICAL_H: f32 = 600.0;
pub const CANVAS_W: u32 = 1024;
pub const CANVAS_H: u32 = 640;
pub const STAGE_OFFSET_X: f32 = 112.0;
pub const STAGE_OFFSET_Y: f32 = 20.0;

pub const PACKET_MERGE_DIST: f32 = 22.0;
pub const PACKET_MAX_UNITS: i32 = 999;
pub const FORT_RANGE: f32 = 159.0;
pub const FORT_BOLT_SPEED: f32 = 200.0;
pub const FORT_BOLT_DAMAGE: i32 = 2;
pub const LAB_CHARGE_TIME: f32 = 15.0;
pub const DECAY_TICK_DT: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Faction {
    Blue,
    Neutral,
    Red,
    Green,
    Orange,
    Black,
}

impl Faction {
    pub fn name(self) -> &'static str {
        match self {
            Faction::Blue => "Blue",
            Faction::Neutral => "Neutral",
            Faction::Red => "Red",
            Faction::Green => "Green",
            Faction::Orange => "Orange",
            Faction::Black => "Black",
        }
    }

    pub fn is_playable(self) -> bool {
        self == Faction::Blue
    }

    pub fn is_neutral(self) -> bool {
        self == Faction::Neutral
    }

    /// (core_rgb, highlight_rgb, shade_rgb)
    pub fn palette(self) -> ([u8; 3], [u8; 3], [u8; 3]) {
        match self {
            Faction::Blue => ([0x00, 0x84, 0xFF], [0x66, 0xCC, 0xFF], [0x00, 0x48, 0x9E]),
            Faction::Neutral => ([0x74, 0x80, 0x8D], [0xAC, 0xB8, 0xC4], [0x45, 0x4E, 0x58]),
            Faction::Red => ([0xD9, 0x1E, 0x2A], [0xFF, 0x72, 0x78], [0x82, 0x0A, 0x13]),
            Faction::Green => ([0x14, 0xAA, 0x38], [0x6F, 0xEA, 0x82], [0x0A, 0x5E, 0x1E]),
            Faction::Orange => ([0xFF, 0x8A, 0x00], [0xFF, 0xC6, 0x55], [0xA8, 0x4D, 0x00]),
            Faction::Black => ([0x2F, 0x35, 0x4C], [0x6D, 0x7A, 0xA8], [0x12, 0x15, 0x20]),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeneratorKind {
    House,
    Barracks,
    Fort,
    Lab,
    Boss,
}

impl GeneratorKind {
    pub fn label(self) -> &'static str {
        match self {
            GeneratorKind::House => "Pod",
            GeneratorKind::Barracks => "Spawner",
            GeneratorKind::Fort => "Bastion",
            GeneratorKind::Lab => "Catalyst",
            GeneratorKind::Boss => "Overlord",
        }
    }

    pub fn max_level(self) -> u8 {
        match self {
            GeneratorKind::House => 0,
            GeneratorKind::Barracks => 4,
            GeneratorKind::Fort => 4,
            GeneratorKind::Lab => 2,
            GeneratorKind::Boss => 0,
        }
    }

    pub fn stats(self, level: u8) -> GeneratorStats {
        match self {
            GeneratorKind::House => GeneratorStats {
                cap: 10,
                prod: 0.3,
                speed: 50.0,
                def: 1.0,
                firerate: 0.0,
                build_or_upgrade_cost: 0,
            },
            GeneratorKind::Barracks => {
                const CAPS: [i32; 5] = [10, 20, 30, 40, 50];
                const PRODS: [f32; 5] = [0.4, 0.8, 1.2, 1.6, 2.0];
                const COSTS: [i32; 5] = [5, 5, 10, 20, 30];
                let idx = (level as usize).min(4);
                GeneratorStats {
                    cap: CAPS[idx],
                    prod: PRODS[idx],
                    speed: 50.0,
                    def: 1.0,
                    firerate: 0.0,
                    build_or_upgrade_cost: COSTS[idx],
                }
            }
            GeneratorKind::Fort => {
                const CAPS: [i32; 5] = [20, 40, 60, 80, 100];
                const DEFS: [f32; 5] = [2.0, 2.5, 3.0, 3.5, 4.0];
                const RATES: [f32; 5] = [0.5, 0.8, 1.2, 1.6, 2.0];
                const COSTS: [i32; 5] = [10, 10, 15, 20, 25];
                let idx = (level as usize).min(4);
                GeneratorStats {
                    cap: CAPS[idx],
                    prod: 0.0,
                    speed: 30.0,
                    def: DEFS[idx],
                    firerate: RATES[idx],
                    build_or_upgrade_cost: COSTS[idx],
                }
            }
            GeneratorKind::Lab => {
                const CAPS: [i32; 3] = [50, 100, 150];
                const SPEEDS: [f32; 3] = [75.0, 110.0, 150.0];
                const COSTS: [i32; 3] = [10, 15, 20];
                let idx = (level as usize).min(2);
                GeneratorStats {
                    cap: CAPS[idx],
                    prod: 0.0,
                    speed: SPEEDS[idx],
                    def: 1.0,
                    firerate: 0.0,
                    build_or_upgrade_cost: COSTS[idx],
                }
            }
            GeneratorKind::Boss => GeneratorStats {
                cap: 300,
                prod: 10.0,
                speed: 30.0,
                def: 2.0,
                firerate: 0.0,
                build_or_upgrade_cost: 0,
            },
        }
    }

    pub fn next_upgrade_cost(self, level: u8) -> Option<i32> {
        if level >= self.max_level() {
            return None;
        }
        Some(self.stats(level + 1).build_or_upgrade_cost)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GeneratorStats {
    pub cap: i32,
    pub prod: f32,
    pub speed: f32,
    pub def: f32,
    pub firerate: f32,
    pub build_or_upgrade_cost: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabWeapon {
    Freeze,
    Infect,
    Capture,
}

impl LabWeapon {
    pub fn cost(self) -> i32 {
        match self {
            LabWeapon::Freeze => 25,
            LabWeapon::Infect => 30,
            LabWeapon::Capture => 50,
        }
    }

    pub fn min_lab_level(self) -> u8 {
        match self {
            LabWeapon::Freeze => 0,
            LabWeapon::Infect => 1,
            LabWeapon::Capture => 2,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LabWeapon::Freeze => "Freeze",
            LabWeapon::Infect => "Infect",
            LabWeapon::Capture => "Surge",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VatTheme {
    BioSlate = 0,
    EmeraldMutagen = 1,
    AmberCatalyst = 2,
    VioletPlasma = 3,
    CrimsonSurge = 4,
}

impl VatTheme {
    pub fn from_u32(v: u32) -> Self {
        match v % 5 {
            0 => VatTheme::BioSlate,
            1 => VatTheme::EmeraldMutagen,
            2 => VatTheme::AmberCatalyst,
            3 => VatTheme::VioletPlasma,
            _ => VatTheme::CrimsonSurge,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            VatTheme::BioSlate => "Bio-Slate Vat",
            VatTheme::EmeraldMutagen => "Emerald Mutagen",
            VatTheme::AmberCatalyst => "Amber Catalyst",
            VatTheme::VioletPlasma => "Violet Plasma",
            VatTheme::CrimsonSurge => "Crimson Surge",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageMode {
    InteractiveArena = 0,
    GeneratorFillLab = 1,
    FactionsShowcase = 2,
    MenuPreview = 3,
    VictoryPreview = 4,
}

impl StageMode {
    pub fn from_u32(v: u32) -> Self {
        match v {
            0 => StageMode::InteractiveArena,
            1 => StageMode::GeneratorFillLab,
            2 => StageMode::FactionsShowcase,
            3 => StageMode::MenuPreview,
            4 => StageMode::VictoryPreview,
            _ => StageMode::InteractiveArena,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Generator {
    pub id: usize,
    pub x: f32,
    pub y: f32,
    pub faction: Faction,
    pub kind: GeneratorKind,
    pub level: u8,
    pub units: i32,
    pub prod_accum: f32,
    pub decay_accum: f32,
    pub morph_timer: f32,
    pub morph_total: f32,
    pub capture_splash: f32,
    pub splash_faction: Option<Faction>,
    pub frozen: bool,
    pub infected: bool,
    pub turret_cooldown: f32,
    pub aim_angle: f32,
    pub lab_charge: Option<(LabWeapon, f32, f32)>,
    pub lab_ready: Option<LabWeapon>,
    pub phase: f32,
    pub label: Option<&'static str>,
}

impl Generator {
    pub fn new(
        id: usize,
        x: f32,
        y: f32,
        faction: Faction,
        kind: GeneratorKind,
        level: u8,
        units: i32,
    ) -> Self {
        Self {
            id,
            x,
            y,
            faction,
            kind,
            level,
            units,
            prod_accum: 0.0,
            decay_accum: 0.0,
            morph_timer: 0.0,
            morph_total: 0.0,
            capture_splash: 0.0,
            splash_faction: None,
            frozen: false,
            infected: false,
            turret_cooldown: 0.0,
            aim_angle: -std::f32::consts::FRAC_PI_2,
            lab_charge: None,
            lab_ready: None,
            phase: (id as f32) * 1.17,
            label: None,
        }
    }

    pub fn stats(&self) -> GeneratorStats {
        self.kind.stats(self.level)
    }

    pub fn fill_ratio(&self) -> f32 {
        let cap = self.stats().cap.max(1) as f32;
        (self.units as f32 / cap).clamp(0.15, 1.0)
    }

    pub fn swell_scale(&self) -> f32 {
        let cap = self.stats().cap.max(1) as f32;
        let base = if self.kind == GeneratorKind::Boss {
            1.35
        } else {
            1.0
        };
        if self.units > self.stats().cap {
            let over = ((self.units as f32 - cap) / cap * 0.1).min(0.3);
            base * (1.0 + over)
        } else {
            base
        }
    }

    pub fn is_locked(&self) -> bool {
        self.morph_timer > 0.0
    }

    pub fn can_act(&self) -> bool {
        !self.is_locked() && !self.frozen && self.faction != Faction::Neutral
    }

    pub fn hit_radius(&self) -> f32 {
        36.0 * self.swell_scale()
    }
}

#[derive(Clone, Debug)]
pub struct Packet {
    pub id: u32,
    pub faction: Faction,
    pub src_id: usize,
    pub dst_id: usize,
    pub units: i32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub speed: f32,
    pub launch_timer: f32,
    pub arrive_timer: f32,
    pub phase: f32,
}

impl Packet {
    pub fn radius(&self) -> f32 {
        let u = (self.units as f32).clamp(1.0, 200.0);
        9.5 + (u.sqrt() * 0.75)
    }
}

#[derive(Clone, Debug)]
pub struct TurretBolt {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub faction: Faction,
    pub target_packet_id: u32,
    pub ttl: f32,
}

#[derive(Clone, Debug)]
pub struct SplashEffect {
    pub x: f32,
    pub y: f32,
    pub faction: Faction,
    pub t: f32,
    pub duration: f32,
    pub max_radius: f32,
}

#[derive(Clone, Debug)]
pub struct FloatingTag {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: [u8; 3],
    pub t: f32,
    pub duration: f32,
}

#[derive(Clone, Debug)]
pub struct SlimeWall {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub thickness: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadialAction {
    BuildBarracks,
    BuildFort,
    BuildLab,
    Upgrade,
    ChargeWeapon(LabWeapon),
}

#[derive(Clone, Debug)]
pub struct RadialButton {
    pub action: RadialAction,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub cost: i32,
    pub enabled: bool,
    pub title: &'static str,
}

pub struct SimState {
    pub mode: StageMode,
    pub theme: VatTheme,
    pub time: f32,
    pub generators: Vec<Generator>,
    pub packets: Vec<Packet>,
    pub bolts: Vec<TurretBolt>,
    pub splashes: Vec<SplashEffect>,
    pub tags: Vec<FloatingTag>,
    pub walls: Vec<WallObstacle>,
    pub selected_id: Option<usize>,
    pub hovered_id: Option<usize>,
    pub pointer_x: f32,
    pub pointer_y: f32,
    pub dragging_from: Option<usize>,
    pub pending_weapon: Option<(usize, LabWeapon)>,
    pub fill_override: Option<f32>,
    pub last_click_id: Option<usize>,
    pub last_click_time: f32,
    pub next_packet_id: u32,
    pub ai_timer: f32,
    pub ai_enabled: bool,
    pub freeze_all_demo: bool,
    pub infect_all_demo: bool,
}

pub type WallObstacle = SlimeWall;

impl SimState {
    pub fn new(mode: StageMode, theme: VatTheme) -> Self {
        let mut s = Self {
            mode,
            theme,
            time: 0.0,
            generators: Vec::new(),
            packets: Vec::new(),
            bolts: Vec::new(),
            splashes: Vec::new(),
            tags: Vec::new(),
            walls: Vec::new(),
            selected_id: None,
            hovered_id: None,
            pointer_x: LOGICAL_W * 0.5,
            pointer_y: LOGICAL_H * 0.5,
            dragging_from: None,
            pending_weapon: None,
            fill_override: None,
            last_click_id: None,
            last_click_time: -10.0,
            next_packet_id: 1,
            ai_timer: 0.0,
            ai_enabled: true,
            freeze_all_demo: false,
            infect_all_demo: false,
        };
        s.load_mode(mode);
        s
    }

    pub fn load_mode(&mut self, mode: StageMode) {
        self.mode = mode;
        self.time = 0.0;
        self.generators.clear();
        self.packets.clear();
        self.bolts.clear();
        self.splashes.clear();
        self.tags.clear();
        self.walls.clear();
        self.selected_id = None;
        self.dragging_from = None;
        self.pending_weapon = None;
        self.fill_override = None;
        self.ai_timer = 0.0;
        self.freeze_all_demo = false;
        self.infect_all_demo = false;

        match mode {
            StageMode::InteractiveArena => {
                self.ai_enabled = true;
                // Left Blue cluster (every generator type ready to play & test!)
                self.generators.push(Generator::new(
                    0, 128.0, 148.0, Faction::Blue, GeneratorKind::Barracks, 1, 18,
                ));
                self.generators.push(Generator::new(
                    1, 122.0, 315.0, Faction::Blue, GeneratorKind::House, 0, 10,
                ));
                self.generators.push(Generator::new(
                    2, 165.0, 470.0, Faction::Blue, GeneratorKind::Fort, 1, 32,
                ));
                self.generators.push(Generator::new(
                    3, 278.0, 210.0, Faction::Blue, GeneratorKind::Lab, 2, 75,
                ));

                // Center Neutral tactical pods
                self.generators.push(Generator::new(
                    4, 400.0, 130.0, Faction::Neutral, GeneratorKind::House, 0, 6,
                ));
                self.generators.push(Generator::new(
                    5, 405.0, 470.0, Faction::Neutral, GeneratorKind::Barracks, 1, 12,
                ));
                self.generators.push(Generator::new(
                    6, 400.0, 300.0, Faction::Neutral, GeneratorKind::Fort, 0, 8,
                ));

                // Right Red & Green rivals
                self.generators.push(Generator::new(
                    7, 645.0, 150.0, Faction::Red, GeneratorKind::Barracks, 2, 22,
                ));
                self.generators.push(Generator::new(
                    8, 565.0, 310.0, Faction::Red, GeneratorKind::Fort, 1, 24,
                ));
                self.generators.push(Generator::new(
                    9, 650.0, 462.0, Faction::Red, GeneratorKind::House, 0, 9,
                ));

                // Glossy viscous slime barrier walls creating clean tactical lanes
                self.walls.push(SlimeWall {
                    x1: 318.0,
                    y1: 258.0,
                    x2: 318.0,
                    y2: 378.0,
                    thickness: 14.0,
                });
                self.walls.push(SlimeWall {
                    x1: 482.0,
                    y1: 215.0,
                    x2: 482.0,
                    y2: 345.0,
                    thickness: 14.0,
                });
            }
            StageMode::GeneratorFillLab => {
                self.ai_enabled = false;
                // Row 1: House + Barracks L0..L4
                let row1_y = 135.0;
                let mut h = Generator::new(
                    0, 105.0, row1_y, Faction::Blue, GeneratorKind::House, 0, 7,
                );
                h.label = Some("Pod L0");
                self.generators.push(h);

                for lvl in 0..=4u8 {
                    let cap = GeneratorKind::Barracks.stats(lvl).cap;
                    let pcts = [0.30f32, 0.50, 0.75, 1.0, 1.25];
                    let units = (cap as f32 * pcts[lvl as usize]).round() as i32;
                    let mut g = Generator::new(
                        (lvl + 1) as usize,
                        230.0 + (lvl as f32) * 116.0,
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

                // Row 2: Fort L0..L4
                let row2_y = 305.0;
                for lvl in 0..=4u8 {
                    let cap = GeneratorKind::Fort.stats(lvl).cap;
                    let pcts = [0.25f32, 0.50, 0.75, 1.0, 1.20];
                    let units = (cap as f32 * pcts[lvl as usize]).round() as i32;
                    let mut g = Generator::new(
                        (lvl + 6) as usize,
                        130.0 + (lvl as f32) * 135.0,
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

                // Row 3: Lab L0..L2 + Boss + Frozen/Infected demo samples
                let row3_y = 478.0;
                for lvl in 0..=2u8 {
                    let mut g = Generator::new(
                        (lvl + 11) as usize,
                        95.0 + (lvl as f32) * 118.0,
                        row3_y,
                        Faction::Green,
                        GeneratorKind::Lab,
                        lvl,
                        (lvl as i32 + 1) * 35,
                    );
                    if lvl == 2 {
                        g.lab_charge = Some((LabWeapon::Capture, 9.5, LAB_CHARGE_TIME));
                    }
                    g.label = Some(match lvl {
                        0 => "Lab L0",
                        1 => "Lab L1",
                        _ => "Lab L2",
                    });
                    self.generators.push(g);
                }

                let mut boss = Generator::new(
                    14, 470.0, 474.0, Faction::Black, GeneratorKind::Boss, 0, 210,
                );
                boss.label = Some("Overlord");
                self.generators.push(boss);

                let mut frozen = Generator::new(
                    15, 610.0, 478.0, Faction::Neutral, GeneratorKind::Barracks, 2, 18,
                );
                frozen.frozen = true;
                frozen.label = Some("Frozen");
                self.generators.push(frozen);

                let mut infected = Generator::new(
                    16, 718.0, 478.0, Faction::Orange, GeneratorKind::House, 0, 14,
                );
                infected.infected = true;
                infected.label = Some("Infected");
                self.generators.push(infected);
            }
            StageMode::FactionsShowcase => {
                self.ai_enabled = false;
                let factions = [
                    (Faction::Blue, GeneratorKind::Barracks, 3, 46, 130.0, 175.0, "Blue Overcap"),
                    (Faction::Red, GeneratorKind::Fort, 3, 68, 400.0, 145.0, "Red Bastion"),
                    (Faction::Green, GeneratorKind::Lab, 2, 110, 670.0, 175.0, "Green Lab"),
                    (Faction::Orange, GeneratorKind::Barracks, 2, 24, 155.0, 425.0, "Orange Surge"),
                    (Faction::Neutral, GeneratorKind::House, 0, 6, 400.0, 445.0, "Neutral Pod"),
                    (Faction::Black, GeneratorKind::Boss, 0, 320, 650.0, 415.0, "Black Overlord"),
                ];
                for (i, (fac, kind, lvl, u, x, y, lbl)) in factions.into_iter().enumerate() {
                    let mut g = Generator::new(i, x, y, fac, kind, lvl, u);
                    g.label = Some(lbl);
                    if i == 2 {
                        g.lab_charge = Some((LabWeapon::Infect, 10.5, LAB_CHARGE_TIME));
                    }
                    self.generators.push(g);
                }
                // Live packets + Fort turret bolt + Capture splash in scene
                self.packets.push(Packet {
                    id: 1,
                    faction: Faction::Blue,
                    src_id: 0,
                    dst_id: 1,
                    units: 23,
                    x: 265.0,
                    y: 162.0,
                    vx: 68.0,
                    vy: -8.0,
                    speed: 68.0,
                    launch_timer: 0.0,
                    arrive_timer: 0.0,
                    phase: 0.0,
                });
                self.packets.push(Packet {
                    id: 2,
                    faction: Faction::Orange,
                    src_id: 3,
                    dst_id: 4,
                    units: 12,
                    x: 276.0,
                    y: 435.0,
                    vx: 55.0,
                    vy: 5.0,
                    speed: 55.0,
                    launch_timer: 0.0,
                    arrive_timer: 0.0,
                    phase: 1.5,
                });
                self.bolts.push(TurretBolt {
                    x: 332.0,
                    y: 155.0,
                    vx: -185.0,
                    vy: 20.0,
                    faction: Faction::Red,
                    target_packet_id: 1,
                    ttl: 0.5,
                });
                self.splashes.push(SplashEffect {
                    x: 400.0,
                    y: 445.0,
                    faction: Faction::Blue,
                    t: 0.14,
                    duration: 0.45,
                    max_radius: 58.0,
                });
                self.selected_id = Some(0);
            }
            StageMode::MenuPreview | StageMode::VictoryPreview => {
                self.ai_enabled = false;
            }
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

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;

        // If FillLab has no manual override, gently oscillate fill ratios? No — keep explicit when slider untouched unless animated gently!
        for g in &mut self.generators {
            g.phase += dt * 3.0;
            if g.morph_timer > 0.0 {
                g.morph_timer = (g.morph_timer - dt).max(0.0);
            }
            if g.capture_splash > 0.0 {
                g.capture_splash = (g.capture_splash - dt).max(0.0);
            }

            // Lab weapon charging
            if let Some((weapon, mut elapsed, total)) = g.lab_charge {
                if g.faction == Faction::Neutral || g.frozen || g.units < weapon.cost() {
                    g.lab_charge = None;
                } else {
                    elapsed += dt;
                    if elapsed >= total {
                        g.lab_charge = None;
                        g.lab_ready = Some(weapon);
                        self.tags.push(FloatingTag {
                            x: g.x,
                            y: g.y - 48.0,
                            text: format!("{} Ready!", weapon.label()),
                            color: [0x66, 0xEC, 0xFF],
                            t: 0.0,
                            duration: 1.2,
                        });
                    } else {
                        g.lab_charge = Some((weapon, elapsed, total));
                    }
                }
            }

            if self.mode != StageMode::InteractiveArena {
                continue;
            }

            // Production (smooth continuous accumulation up to cap)
            let stats = g.stats();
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
                }
            } else {
                g.prod_accum = 0.0;
            }

            // Decay (1.5s ticks when over-cap or infected)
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

            // Fort turret cooldown
            if g.turret_cooldown > 0.0 {
                g.turret_cooldown = (g.turret_cooldown - dt).max(0.0);
            }
        }

        // Fort targeting & missile firing (active in InteractiveArena)
        if self.mode == StageMode::InteractiveArena {
            let mut new_bolts = Vec::new();
            for g in &mut self.generators {
                if g.kind != GeneratorKind::Fort
                    || g.faction == Faction::Neutral
                    || g.frozen
                    || g.is_locked()
                {
                    continue;
                }
                let firerate = g.stats().firerate;
                if firerate <= 0.0 {
                    continue;
                }
                // Find closest hostile active packet within FORT_RANGE
                let mut best: Option<(u32, f32, f32, f32)> = None;
                for p in &self.packets {
                    if p.faction == g.faction || p.arrive_timer > 0.0 {
                        continue;
                    }
                    let dx = p.x - g.x;
                    let dy = p.y - g.y;
                    let d2 = dx * dx + dy * dy;
                    if d2 <= FORT_RANGE * FORT_RANGE {
                        if best.map_or(true, |b| d2 < b.3) {
                            best = Some((p.id, dx, dy, d2));
                        }
                    }
                }
                if let Some((pid, dx, dy, d2)) = best {
                    g.aim_angle = dy.atan2(dx);
                    if g.turret_cooldown <= 0.0 {
                        g.turret_cooldown = 1.0 / firerate;
                        let d = d2.sqrt().max(1.0);
                        new_bolts.push(TurretBolt {
                            x: g.x + (dx / d) * 20.0,
                            y: g.y + (dy / d) * 20.0,
                            vx: (dx / d) * FORT_BOLT_SPEED,
                            vy: (dy / d) * FORT_BOLT_SPEED,
                            faction: g.faction,
                            target_packet_id: pid,
                            ttl: 1.1,
                        });
                    }
                }
            }
            self.bolts.extend(new_bolts);
        }

        // Update turret bolts
        let mut i = 0;
        while i < self.bolts.len() {
            self.bolts[i].ttl -= dt;
            if self.bolts[i].ttl <= 0.0 {
                self.bolts.swap_remove(i);
                continue;
            }
            // Home gently toward target packet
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

            // Check hit
            let bx = self.bolts[i].x;
            let by = self.bolts[i].y;
            let bfac = self.bolts[i].faction;
            let mut hit_idx = None;
            for (pi, p) in self.packets.iter().enumerate() {
                if p.faction != bfac && p.arrive_timer <= 0.0 {
                    let dx = p.x - bx;
                    let dy = p.y - by;
                    let hr = p.radius() + 7.0;
                    if dx * dx + dy * dy <= hr * hr {
                        hit_idx = Some(pi);
                        break;
                    }
                }
            }
            if let Some(pi) = hit_idx {
                self.packets[pi].units -= FORT_BOLT_DAMAGE;
                self.splashes.push(SplashEffect {
                    x: bx,
                    y: by,
                    faction: bfac,
                    t: 0.0,
                    duration: 0.25,
                    max_radius: 20.0,
                });
                if self.packets[pi].units <= 0 {
                    self.packets.swap_remove(pi);
                }
                self.bolts.swap_remove(i);
                continue;
            }
            i += 1;
        }

        // Update flying packets (active in InteractiveArena)
        if self.mode == StageMode::InteractiveArena {
            self.step_packets(dt);
            self.merge_packets();
            if self.ai_enabled {
                self.step_ai(dt);
            }
        } else {
            for p in &mut self.packets {
                p.phase += dt * 7.0;
            }
        }

        // Update splash effects & floating tags
        self.splashes.retain_mut(|s| {
            s.t += dt;
            s.t < s.duration
        });
        self.tags.retain_mut(|tg| {
            tg.t += dt;
            tg.y -= dt * 18.0;
            tg.t < tg.duration
        });
    }

    fn step_packets(&mut self, dt: f32) {
        let mut arrivals: Vec<(usize, Faction, i32)> = Vec::new();
        for p in &mut self.packets {
            p.phase += dt * 9.0;
            if p.launch_timer > 0.0 {
                p.launch_timer = (p.launch_timer - dt).max(0.0);
            }
            if p.arrive_timer > 0.0 {
                p.arrive_timer -= dt;
                continue;
            }
            let dst = &self.generators[p.dst_id];
            let (tx, ty) = steer_around_walls(p.x, p.y, dst.x, dst.y, &self.walls);
            let dx = tx - p.x;
            let dy = ty - p.y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= 22.0 {
                arrivals.push((p.dst_id, p.faction, p.units));
                p.arrive_timer = 0.001; // mark consumed cleanly
                p.units = 0;
                continue;
            }
            let nx = dx / dist;
            let ny = dy / dist;
            p.vx = nx * p.speed;
            p.vy = ny * p.speed;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
        }
        self.packets.retain(|p| p.units > 0);

        for (dst_id, fac, units) in arrivals {
            self.apply_packet_arrival(dst_id, fac, units);
        }
    }

    fn merge_packets(&mut self) {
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
                    if dx * dx + dy * dy <= PACKET_MERGE_DIST * PACKET_MERGE_DIST {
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

    pub fn apply_packet_arrival(&mut self, dst_id: usize, fac: Faction, units: i32) {
        let g = &mut self.generators[dst_id];
        if g.faction == fac {
            g.units = (g.units + units).min(PACKET_MAX_UNITS);
            g.capture_splash = 0.20;
            g.splash_faction = Some(fac);
            return;
        }
        let def = g.stats().def;
        let effective_atk = (units as f32) / def;
        if (g.units == 0 && units > 0) || effective_atk > g.units as f32 {
            let leftover = (units - ((g.units as f32) * def).ceil() as i32).max(1);
            g.faction = fac;
            g.units = leftover;
            g.frozen = false;
            g.infected = false;
            g.lab_charge = None;
            g.lab_ready = None;
            g.capture_splash = 0.45;
            g.splash_faction = Some(fac);
            if self.selected_id == Some(dst_id) && !fac.is_playable() {
                self.selected_id = None;
            }
            self.splashes.push(SplashEffect {
                x: g.x,
                y: g.y,
                faction: fac,
                t: 0.0,
                duration: 0.48,
                max_radius: 56.0,
            });
            self.tags.push(FloatingTag {
                x: g.x,
                y: g.y - 44.0,
                text: "CAPTURED!".to_string(),
                color: fac.palette().1,
                t: 0.0,
                duration: 1.0,
            });
        } else {
            g.units = (g.units - (effective_atk.floor() as i32)).max(0);
            g.capture_splash = 0.18;
            g.splash_faction = Some(fac);
            self.splashes.push(SplashEffect {
                x: g.x,
                y: g.y,
                faction: fac,
                t: 0.0,
                duration: 0.25,
                max_radius: 34.0,
            });
        }
    }

    pub fn send_units(&mut self, src_id: usize, dst_id: usize, ratio: f32) -> bool {
        if src_id == dst_id || src_id >= self.generators.len() || dst_id >= self.generators.len() {
            return false;
        }
        let (fac, units, sx, sy, base_spd, can_send) = {
            let g = &self.generators[src_id];
            (
                g.faction,
                g.units,
                g.x,
                g.y,
                g.stats().speed,
                !g.is_locked() && !g.frozen && g.faction != Faction::Neutral,
            )
        };
        if !can_send || units <= 0 {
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
        self.generators[src_id].units -= send_n;
        let dx = self.generators[dst_id].x - sx;
        let dy = self.generators[dst_id].y - sy;
        let d = (dx * dx + dy * dy).sqrt().max(1.0);
        let speed = base_spd * ((send_n as f32 / 100.0) + 1.0).min(1.5);
        let pid = self.next_packet_id;
        self.next_packet_id += 1;
        self.packets.push(Packet {
            id: pid,
            faction: fac,
            src_id,
            dst_id,
            units: send_n,
            x: sx + (dx / d) * 22.0,
            y: sy + (dy / d) * 22.0,
            vx: (dx / d) * speed,
            vy: (dy / d) * speed,
            speed,
            launch_timer: 0.9,
            arrive_timer: 0.0,
            phase: (pid as f32) * 0.7,
        });
        true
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
        self.generators[lab_id].units -= cost;
        self.generators[lab_id].lab_ready = None;
        let tx = self.generators[target_id].x;
        let ty = self.generators[target_id].y;
        match weapon {
            LabWeapon::Freeze => {
                let t = &mut self.generators[target_id];
                t.faction = Faction::Neutral;
                t.frozen = true;
                t.infected = false;
                t.lab_charge = None;
                t.lab_ready = None;
                if self.selected_id == Some(target_id) {
                    self.selected_id = None;
                }
                self.splashes.push(SplashEffect {
                    x: tx,
                    y: ty,
                    faction: Faction::Blue,
                    t: 0.0,
                    duration: 0.55,
                    max_radius: 62.0,
                });
                self.tags.push(FloatingTag {
                    x: tx,
                    y: ty - 45.0,
                    text: "FROZEN!".to_string(),
                    color: [0x99, 0xEC, 0xFF],
                    t: 0.0,
                    duration: 1.1,
                });
            }
            LabWeapon::Infect => {
                let t = &mut self.generators[target_id];
                t.infected = true;
                t.frozen = false;
                self.splashes.push(SplashEffect {
                    x: tx,
                    y: ty,
                    faction: Faction::Green,
                    t: 0.0,
                    duration: 0.55,
                    max_radius: 62.0,
                });
                self.tags.push(FloatingTag {
                    x: tx,
                    y: ty - 45.0,
                    text: "INFECTED!".to_string(),
                    color: [0xB4, 0xFF, 0x62],
                    t: 0.0,
                    duration: 1.1,
                });
            }
            LabWeapon::Capture => {
                let t = &mut self.generators[target_id];
                t.faction = fac;
                t.frozen = false;
                t.infected = false;
                t.capture_splash = 0.5;
                t.splash_faction = Some(fac);
                self.splashes.push(SplashEffect {
                    x: tx,
                    y: ty,
                    faction: fac,
                    t: 0.0,
                    duration: 0.6,
                    max_radius: 68.0,
                });
                self.tags.push(FloatingTag {
                    x: tx,
                    y: ty - 45.0,
                    text: "SURGED!".to_string(),
                    color: fac.palette().1,
                    t: 0.0,
                    duration: 1.1,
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
        let ring_r = 62.0;
        match g.kind {
            GeneratorKind::House => {
                let specs: [(RadialAction, f32, i32, &str); 3] = [
                    (RadialAction::BuildBarracks, -2.15, 5, "Spawner"),
                    (RadialAction::BuildFort, -1.57, 10, "Bastion"),
                    (RadialAction::BuildLab, -0.99, 10, "Lab"),
                ];
                for (act, ang, cost, title) in specs {
                    out.push(RadialButton {
                        action: act,
                        x: g.x + ang.cos() * ring_r,
                        y: g.y + ang.sin() * ring_r,
                        radius: 20.0,
                        cost,
                        enabled: g.units >= cost,
                        title,
                    });
                }
            }
            GeneratorKind::Barracks | GeneratorKind::Fort => {
                if let Some(cost) = g.kind.next_upgrade_cost(g.level) {
                    out.push(RadialButton {
                        action: RadialAction::Upgrade,
                        x: g.x,
                        y: g.y - ring_r,
                        radius: 21.0,
                        cost,
                        enabled: g.units >= cost,
                        title: "Upgrade",
                    });
                }
            }
            GeneratorKind::Lab => {
                let mut items: Vec<(RadialAction, i32, &'static str, bool)> = Vec::new();
                if let Some(cost) = g.kind.next_upgrade_cost(g.level) {
                    items.push((RadialAction::Upgrade, cost, "Upgrade", g.units >= cost));
                }
                for w in [LabWeapon::Freeze, LabWeapon::Infect, LabWeapon::Capture] {
                    if g.level >= w.min_lab_level() {
                        items.push((
                            RadialAction::ChargeWeapon(w),
                            w.cost(),
                            w.label(),
                            g.units >= w.cost() && g.lab_charge.is_none() && g.lab_ready.is_none(),
                        ));
                    }
                }
                let n = items.len() as f32;
                let span = 0.68 * (n - 1.0).max(1.0);
                for (idx, (act, cost, title, enabled)) in items.into_iter().enumerate() {
                    let ang = -std::f32::consts::FRAC_PI_2
                        - span * 0.5
                        + (idx as f32) * (span / (n - 1.0).max(1.0));
                    out.push(RadialButton {
                        action: act,
                        x: g.x + ang.cos() * (ring_r + 14.0),
                        y: g.y + ang.sin() * (ring_r + 14.0),
                        radius: 20.0,
                        cost,
                        enabled,
                        title,
                    });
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
            RadialAction::BuildBarracks if kind == GeneratorKind::House && units >= 5 => {
                let g = &mut self.generators[id];
                g.units -= 5;
                g.kind = GeneratorKind::Barracks;
                g.level = 0;
                g.morph_total = 0.8;
                g.morph_timer = 0.8;
                true
            }
            RadialAction::BuildFort if kind == GeneratorKind::House && units >= 10 => {
                let g = &mut self.generators[id];
                g.units -= 10;
                g.kind = GeneratorKind::Fort;
                g.level = 0;
                g.morph_total = 0.8;
                g.morph_timer = 0.8;
                true
            }
            RadialAction::BuildLab if kind == GeneratorKind::House && units >= 10 => {
                let g = &mut self.generators[id];
                g.units -= 10;
                g.kind = GeneratorKind::Lab;
                g.level = 0;
                g.morph_total = 0.8;
                g.morph_timer = 0.8;
                true
            }
            RadialAction::Upgrade => {
                if let Some(cost) = kind.next_upgrade_cost(level) {
                    if units >= cost {
                        let g = &mut self.generators[id];
                        g.units -= cost;
                        g.level += 1;
                        g.morph_total = 0.8;
                        g.morph_timer = 0.8;
                        return true;
                    }
                }
                false
            }
            RadialAction::ChargeWeapon(w) if kind == GeneratorKind::Lab => {
                let g = &mut self.generators[id];
                if g.level >= w.min_lab_level() && g.units >= w.cost() {
                    if g.lab_ready == Some(w) {
                        self.pending_weapon = Some((id, w));
                        return true;
                    }
                    if g.lab_charge.is_none() {
                        // In Stage 1 interactive test, quick-charge in 3.0s so users can test Freeze/Infect/Capture effortlessly!
                        g.lab_charge = Some((w, 0.0, 3.0));
                        return true;
                    }
                }
                false
            }
            _ => false,
        }
    }

    fn step_ai(&mut self, dt: f32) {
        self.ai_timer += dt;
        if self.ai_timer < 1.2 {
            return;
        }
        self.ai_timer = 0.0;
        // Clean Red tactical AI for Stage 1 sandbox combat demo
        let mut action: Option<(usize, usize)> = None;
        for g in &self.generators {
            if g.faction == Faction::Red && g.can_act() && g.units >= 14 {
                if let Some(target) = self
                    .generators
                    .iter()
                    .filter(|t| t.faction != Faction::Red && t.units + 3 < (g.units / 2))
                    .min_by(|a, b| {
                        let da = (a.x - g.x).hypot(a.y - g.y);
                        let db = (b.x - g.x).hypot(b.y - g.y);
                        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                    })
                {
                    action = Some((g.id, target.id));
                    break;
                }
            }
        }
        if let Some((src, dst)) = action {
            self.send_units(src, dst, 0.5);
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

    pub fn pointer_move(&mut self, canvas_x: f32, canvas_y: f32) {
        let lx = canvas_x - STAGE_OFFSET_X;
        let ly = canvas_y - STAGE_OFFSET_Y;
        self.pointer_x = lx;
        self.pointer_y = ly;
        self.hovered_id = self.stage_hit_generator(lx, ly);
    }

    pub fn pointer_down(&mut self, canvas_x: f32, canvas_y: f32) {
        let lx = canvas_x - STAGE_OFFSET_X;
        let ly = canvas_y - STAGE_OFFSET_Y;
        self.pointer_x = lx;
        self.pointer_y = ly;

        if self.mode != StageMode::InteractiveArena {
            return;
        }

        // 1. If waiting for Lab weapon target click
        if let Some((lab_id, weapon)) = self.pending_weapon {
            if let Some(tid) = self.stage_hit_generator(lx, ly) {
                if self.apply_lab_weapon(lab_id, weapon, tid) {
                    self.pending_weapon = None;
                    return;
                }
            }
            self.pending_weapon = None;
        }

        // 2. Check radial buttons on currently selected generator
        if let Some(sel) = self.selected_id {
            for btn in self.radial_buttons_for(sel) {
                let d2 = (lx - btn.x).powi(2) + (ly - btn.y).powi(2);
                if d2 <= (btn.radius + 4.0).powi(2) {
                    if btn.enabled || matches!(btn.action, RadialAction::ChargeWeapon(_)) {
                        self.execute_radial_action(sel, btn.action);
                    }
                    return;
                }
            }
        }

        // 3. Check generator hit
        if let Some(hit_id) = self.stage_hit_generator(lx, ly) {
            let (hit_ready, hit_playable, hit_can_act) = {
                let hit_gen = &self.generators[hit_id];
                (
                    hit_gen.lab_ready,
                    hit_gen.faction.is_playable(),
                    hit_gen.can_act(),
                )
            };
            // If clicking a ready Lab directly while selected, arm its ready weapon!
            if self.selected_id == Some(hit_id) {
                if let Some(w) = hit_ready {
                    self.pending_weapon = Some((hit_id, w));
                    return;
                }
            }
            if let Some(sel) = self.selected_id {
                if sel != hit_id {
                    let is_dbl = self.last_click_id == Some(hit_id)
                        && (self.time - self.last_click_time) < 0.5;
                    let ratio = if is_dbl { 1.0 } else { 0.5 };
                    if self.send_units(sel, hit_id, ratio) {
                        self.last_click_id = Some(hit_id);
                        self.last_click_time = self.time;
                        self.selected_id = None;
                        return;
                    }
                }
            }
            if hit_playable && hit_can_act {
                self.selected_id = Some(hit_id);
                self.dragging_from = Some(hit_id);
            } else {
                self.selected_id = None;
            }
            self.last_click_id = Some(hit_id);
            self.last_click_time = self.time;
        } else {
            self.selected_id = None;
        }
    }

    pub fn pointer_up(&mut self, canvas_x: f32, canvas_y: f32) {
        let lx = canvas_x - STAGE_OFFSET_X;
        let ly = canvas_y - STAGE_OFFSET_Y;
        if let Some(src) = self.dragging_from.take() {
            if let Some(dst) = self.stage_hit_generator(lx, ly) {
                if dst != src {
                    self.send_units(src, dst, 0.5);
                    self.selected_id = None;
                }
            }
        }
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
        let x = ((fi * 173.3 + (self.time * 9.0 + fi).sin() * 14.0) % (CANVAS_W as f32 - 120.0))
            + 60.0;
        let speed = 16.0 + (idx % 5) as f32 * 5.5;
        let y = (CANVAS_H as f32) - ((self.time * speed + fi * 97.0) % (CANVAS_H as f32));
        let r = 2.5 + (idx % 4) as f32 * 1.4;
        (x, y, r)
    }

    pub fn wave_angle(&self) -> f32 {
        (self.time * TAU * 0.5) % TAU
    }
}

fn segment_intersects_segment(
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    cx: f32,
    cy: f32,
    dx: f32,
    dy: f32,
) -> bool {
    let ccw = |p1x: f32, p1y: f32, p2x: f32, p2y: f32, p3x: f32, p3y: f32| {
        (p3y - p1y) * (p2x - p1x) > (p2y - p1y) * (p3x - p1x)
    };
    ccw(ax, ay, cx, cy, dx, dy) != ccw(bx, by, cx, cy, dx, dy)
        && ccw(ax, ay, bx, by, cx, cy) != ccw(ax, ay, bx, by, dx, dy)
}

pub fn steer_around_walls(
    sx: f32,
    sy: f32,
    tx: f32,
    ty: f32,
    walls: &[SlimeWall],
) -> (f32, f32) {
    for w in walls {
        let pad = w.thickness + 10.0;
        let dx = w.x2 - w.x1;
        let dy = w.y2 - w.y1;
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let ux = dx / len;
        let uy = dy / len;
        let ex1 = w.x1 - ux * pad;
        let ey1 = w.y1 - uy * pad;
        let ex2 = w.x2 + ux * pad;
        let ey2 = w.y2 + uy * pad;
        if segment_intersects_segment(sx, sy, tx, ty, ex1, ey1, ex2, ey2) {
            let c1x = w.x1 - ux * (pad + 14.0);
            let c1y = w.y1 - uy * (pad + 14.0);
            let c2x = w.x2 + ux * (pad + 14.0);
            let c2y = w.y2 + uy * (pad + 14.0);
            let d1 = (c1x - sx).hypot(c1y - sy) + (tx - c1x).hypot(ty - c1y);
            let d2 = (c2x - sx).hypot(c2y - sy) + (tx - c2x).hypot(ty - c2y);
            return if d1 <= d2 { (c1x, c1y) } else { (c2x, c2y) };
        }
    }
    (tx, ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_and_overcap_decay() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::BioSlate);
        s.ai_enabled = false;
        let start_u = s.generators[1].units;
        assert_eq!(start_u, 10);
        // Set generator 0 Barracks L1 (cap 20, prod 0.8/s) to 15 and step 2.6s -> +2 units
        s.generators[0].units = 15;
        for _ in 0..52 {
            s.step(0.05);
        }
        assert!(s.generators[0].units >= 17);

        // Over-cap decay at 1.5s interval
        s.generators[0].units = 24;
        for _ in 0..32 {
            s.step(0.05); // 1.6s
        }
        assert_eq!(s.generators[0].units, 23);
    }

    #[test]
    fn packet_send_merge_and_fort_defense_math() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::BioSlate);
        s.ai_enabled = false;
        s.generators[0].units = 20;
        assert!(s.send_units(0, 4, 0.5));
        assert_eq!(s.generators[0].units, 10);
        assert_eq!(s.packets.len(), 1);
        assert_eq!(s.packets[0].units, 10);

        // Second send immediately merges within 22px
        assert!(s.send_units(0, 4, 0.5));
        s.merge_packets();
        assert_eq!(s.packets.len(), 1);
        assert_eq!(s.packets[0].units, 15);

        // Fort defense (def=2.0 on Fort L0) reduces attack efficiency cleanly
        s.generators[6].units = 10; // Fort L0, def=2.0
        s.apply_packet_arrival(6, Faction::Blue, 18); // 18/2 = 9 < 10 -> survives with 1
        assert_eq!(s.generators[6].faction, Faction::Neutral);
        assert_eq!(s.generators[6].units, 1);

        s.apply_packet_arrival(6, Faction::Blue, 5); // 5/2 = 2.5 > 1 -> captured leaving 5 - 2 = 3
        assert_eq!(s.generators[6].faction, Faction::Blue);
        assert_eq!(s.generators[6].units, 3);
    }

    #[test]
    fn lab_weapons_freeze_infect_and_capture() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::BioSlate);
        s.ai_enabled = false;
        s.generators[3].units = 120;
        assert!(s.apply_lab_weapon(3, LabWeapon::Freeze, 7));
        assert_eq!(s.generators[7].faction, Faction::Neutral);
        assert!(s.generators[7].frozen);
        assert!(!s.generators[7].infected);

        assert!(s.apply_lab_weapon(3, LabWeapon::Infect, 8));
        assert!(s.generators[8].infected);
        assert!(!s.generators[8].frozen);

        assert!(s.apply_lab_weapon(3, LabWeapon::Capture, 8));
        assert_eq!(s.generators[8].faction, Faction::Blue);
        assert!(!s.generators[8].infected);
    }

    #[test]
    fn radial_transform_and_upgrade() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::BioSlate);
        assert!(s.execute_radial_action(1, RadialAction::BuildBarracks));
        assert_eq!(s.generators[1].kind, GeneratorKind::Barracks);
        assert_eq!(s.generators[1].units, 5);
        assert!(s.generators[1].is_locked());
    }
}
