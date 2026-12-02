use std::f32::consts::TAU;

pub const LOGICAL_W: f32 = 800.0;
pub const LOGICAL_H: f32 = 600.0;
pub const CANVAS_W: u32 = 1024;
pub const CANVAS_H: u32 = 640;
pub const STAGE_OFFSET_X: f32 = 112.0;
pub const STAGE_OFFSET_Y: f32 = 20.0;

pub const PACKET_MERGE_DIST: f32 = 22.0;
pub const PACKET_MAX_UNITS: i32 = 999;
pub const FORT_RANGE: f32 = 162.0;
pub const FORT_BOLT_SPEED: f32 = 220.0;
pub const FORT_BOLT_DAMAGE: i32 = 2;
pub const LAB_CHARGE_TIME: f32 = 15.0;
pub const DECAY_TICK_DT: f32 = 1.5;
pub const MARQUEE_RADIUS: f32 = 15.0;
pub const DOUBLE_CLICK_WINDOW: f32 = 0.50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Faction {
    Blue = 0,
    Neutral = 1,
    Red = 2,
    Green = 3,
    Orange = 4,
    Black = 5,
}

impl Faction {
    pub fn from_u32(v: u32) -> Self {
        match v % 6 {
            0 => Faction::Blue,
            1 => Faction::Neutral,
            2 => Faction::Red,
            3 => Faction::Green,
            4 => Faction::Orange,
            _ => Faction::Black,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Faction::Blue => "Blue",
            Faction::Neutral => "Neutral",
            Faction::Red => "Red",
            Faction::Green => "Green",
            Faction::Orange => "Amber",
            Faction::Black => "Obsidian",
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
            Faction::Blue => ([0x14, 0x8E, 0xFF], [0x7A, 0xDB, 0xFF], [0x06, 0x4A, 0xA8]),
            Faction::Neutral => ([0x7B, 0x8A, 0x99], [0xB4, 0xC4, 0xD2], [0x46, 0x52, 0x5E]),
            Faction::Red => ([0xE2, 0x26, 0x36], [0xFF, 0x82, 0x8C], [0x86, 0x0D, 0x1A]),
            Faction::Green => ([0x1B, 0xBD, 0x45], [0x7E, 0xF5, 0x92], [0x0B, 0x69, 0x24]),
            Faction::Orange => ([0xFF, 0x92, 0x0A], [0xFF, 0xD0, 0x62], [0xA8, 0x4C, 0x00]),
            Faction::Black => ([0x38, 0x3F, 0x5C], [0x7E, 0x8C, 0xC4], [0x14, 0x18, 0x26]),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeneratorKind {
    House = 0,
    Barracks = 1,
    Fort = 2,
    Lab = 3,
    Boss = 4,
}

impl GeneratorKind {
    pub fn from_u32(v: u32) -> Self {
        match v % 5 {
            0 => GeneratorKind::House,
            1 => GeneratorKind::Barracks,
            2 => GeneratorKind::Fort,
            3 => GeneratorKind::Lab,
            _ => GeneratorKind::Boss,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GeneratorKind::House => "Pod",
            GeneratorKind::Barracks => "Spawner",
            GeneratorKind::Fort => "Fort",
            GeneratorKind::Lab => "Lab",
            GeneratorKind::Boss => "Boss",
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
    Freeze = 0,
    Infect = 1,
    Capture = 2,
}

impl LabWeapon {
    pub fn from_u32(v: u32) -> Self {
        match v % 3 {
            0 => LabWeapon::Freeze,
            1 => LabWeapon::Infect,
            _ => LabWeapon::Capture,
        }
    }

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
            LabWeapon::Freeze => "Cryo",
            LabWeapon::Infect => "Toxic",
            LabWeapon::Capture => "Surge",
        }
    }

    /// Bubble & aura color strictly distinct from owning Lab tank liquid!
    pub fn fume_rgb(self) -> [u8; 3] {
        match self {
            LabWeapon::Freeze => [0x4C, 0xF4, 0xFF],
            LabWeapon::Infect => [0x92, 0xFF, 0x26],
            LabWeapon::Capture => [0xFF, 0x3D, 0x86],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackdropKind {
    Primary = 0,
    Secondary = 1,
}

impl BackdropKind {
    pub fn from_u32(v: u32) -> Self {
        if v % 2 == 0 {
            BackdropKind::Primary
        } else {
            BackdropKind::Secondary
        }
    }
}

/// Approved difficulty-graded borderless slime vat shades.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VatTheme {
    EasyEmerald = 0,
    EasyAqua = 1,
    MidDeepSea = 2,
    HardViolet = 3,
    HardCrimson = 4,
}

impl VatTheme {
    pub fn from_u32(v: u32) -> Self {
        match v % 5 {
            0 => VatTheme::EasyEmerald,
            1 => VatTheme::EasyAqua,
            2 => VatTheme::MidDeepSea,
            3 => VatTheme::HardViolet,
            _ => VatTheme::HardCrimson,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            VatTheme::EasyEmerald => "Easy · Emerald",
            VatTheme::EasyAqua => "Easy · Aqua",
            VatTheme::MidDeepSea => "Mid · Deep-Sea",
            VatTheme::HardViolet => "Hard · Violet",
            VatTheme::HardCrimson => "Hard · Crimson",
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
    pub bounce_t: f32,
    pub crystal_glow: f32,
    pub frozen: bool,
    pub infected: bool,
    pub turret_cooldown: f32,
    pub aim_angle: f32,
    pub lab_charge: Option<(LabWeapon, f32, f32)>,
    pub lab_ready: Option<LabWeapon>,
    pub lab_preview_weapon: LabWeapon,
    pub bubble_accum: f32,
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
            bounce_t: 0.0,
            crystal_glow: 0.0,
            frozen: false,
            infected: false,
            turret_cooldown: 0.0,
            aim_angle: -std::f32::consts::FRAC_PI_2,
            lab_charge: None,
            lab_ready: None,
            lab_preview_weapon: match level {
                0 => LabWeapon::Freeze,
                1 => LabWeapon::Infect,
                _ => LabWeapon::Capture,
            },
            bubble_accum: 0.0,
            phase: (id as f32) * 1.17,
            label: None,
        }
    }

    pub fn stats(&self) -> GeneratorStats {
        self.kind.stats(self.level)
    }

    pub fn fill_ratio(&self) -> f32 {
        let cap = self.stats().cap.max(1) as f32;
        (self.units as f32 / cap).clamp(0.12, 1.35)
    }

    pub fn swell_scale(&self) -> f32 {
        let cap = self.stats().cap.max(1) as f32;
        let base = if self.kind == GeneratorKind::Boss {
            1.28
        } else {
            1.0
        };
        if self.units > self.stats().cap {
            let over = ((self.units as f32 - cap) / cap * 0.08).min(0.18);
            base * (1.0 + over)
        } else {
            base
        }
    }

    pub fn squash_xy(&self) -> (f32, f32) {
        if self.bounce_t <= 0.0 {
            return (1.0, 1.0);
        }
        let s = (self.bounce_t * std::f32::consts::PI * 3.0).sin() * self.bounce_t * 0.14;
        (1.0 + s, 1.0 - s * 0.85)
    }

    pub fn is_locked(&self) -> bool {
        self.morph_timer > 0.0
    }

    pub fn can_act(&self) -> bool {
        !self.is_locked() && !self.frozen && self.faction != Faction::Neutral
    }

    pub fn hit_radius(&self) -> f32 {
        match self.kind {
            GeneratorKind::Boss => 68.0,
            GeneratorKind::Fort => 44.0,
            _ => 38.0,
        }
    }

    pub fn active_lab_weapon(&self) -> Option<LabWeapon> {
        if self.kind != GeneratorKind::Lab {
            return None;
        }
        if let Some((w, _, _)) = self.lab_charge {
            Some(w)
        } else if let Some(w) = self.lab_ready {
            Some(w)
        } else {
            Some(self.lab_preview_weapon)
        }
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
    pub anim_phase: f32,
}

impl Packet {
    pub fn radius(&self) -> f32 {
        let u = (self.units as f32).clamp(1.0, 200.0);
        8.5 + (u.sqrt() * 0.72)
    }

    /// Exact 39-frame squash-stretch envelope (0.913..1.087)
    pub fn squash_factor(&self) -> f32 {
        1.0 + 0.087 * self.anim_phase.sin()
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
pub struct WeaponBubble {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub radius: f32,
    pub weapon: LabWeapon,
    pub t: f32,
    pub duration: f32,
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

pub type WallObstacle = SlimeWall;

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
    pub backdrop: BackdropKind,
    pub time: f32,
    pub sim_speed: f32,
    pub paused: bool,
    pub generators: Vec<Generator>,
    pub packets: Vec<Packet>,
    pub bolts: Vec<TurretBolt>,
    pub splashes: Vec<SplashEffect>,
    pub weapon_bubbles: Vec<WeaponBubble>,
    pub tags: Vec<FloatingTag>,
    pub walls: Vec<WallObstacle>,
    pub selected_id: Option<usize>,
    pub selected_ids: Vec<usize>,
    pub hovered_id: Option<usize>,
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
    pub next_packet_id: u32,
    pub ai_timer: f32,
    pub ai_enabled: bool,
    pub hud_shares: [f32; 6],
    // Isolated single-unit / animation tester state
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
            time: 0.0,
            sim_speed: 1.0,
            paused: false,
            generators: Vec::new(),
            packets: Vec::new(),
            bolts: Vec::new(),
            splashes: Vec::new(),
            weapon_bubbles: Vec::new(),
            tags: Vec::new(),
            walls: Vec::new(),
            selected_id: None,
            selected_ids: Vec::new(),
            hovered_id: None,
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
            next_packet_id: 1,
            ai_timer: 0.0,
            ai_enabled: true,
            hud_shares: [0.5, 0.0, 0.5, 0.0, 0.0, 0.0],
            unit_focus: None,
            tester_faction: Faction::Blue,
            tester_level: 2,
            tester_weapon: LabWeapon::Freeze,
            tester_scale: 1.45,
        };
        s.load_mode(mode);
        s
    }

    fn sync_selected_primary(&mut self) {
        self.selected_ids.retain(|&id| {
            id < self.generators.len()
                && self.generators[id].faction.is_playable()
                && self.generators[id].can_act()
        });
        let prev = self.selected_id;
        self.selected_id = if self.selected_ids.len() == 1 {
            self.selected_ids.first().copied()
        } else {
            self.selected_ids.first().copied()
        };
        if self.selected_id.is_some() && prev != self.selected_id {
            self.radial_anim = 0.01;
        } else if self.selected_id.is_none() {
            self.radial_anim = 0.0;
        }
    }

    pub fn load_mode(&mut self, mode: StageMode) {
        self.mode = mode;
        self.time = 0.0;
        self.paused = false;
        self.generators.clear();
        self.packets.clear();
        self.bolts.clear();
        self.splashes.clear();
        self.weapon_bubbles.clear();
        self.tags.clear();
        self.walls.clear();
        self.selected_id = None;
        self.selected_ids.clear();
        self.dragging_from = None;
        self.marquee_start = None;
        self.radial_anim = 0.0;
        self.pending_weapon = None;
        self.fill_override = None;
        self.last_sources.clear();
        self.last_target = None;
        self.last_send_time = -10.0;
        self.ai_timer = 0.0;

        match mode {
            StageMode::InteractiveArena => {
                self.ai_enabled = true;
                // Complete Example Level: crisp spacing, all 4 generator types, curved tactical lane walls!
                self.generators.push(Generator::new(
                    0, 118.0, 145.0, Faction::Blue, GeneratorKind::Barracks, 1, 22,
                ));
                self.generators.push(Generator::new(
                    1, 112.0, 312.0, Faction::Blue, GeneratorKind::House, 0, 10,
                ));
                self.generators.push(Generator::new(
                    2, 168.0, 475.0, Faction::Blue, GeneratorKind::Fort, 1, 34,
                ));
                let mut lab = Generator::new(
                    3, 275.0, 212.0, Faction::Blue, GeneratorKind::Lab, 2, 72,
                );
                lab.lab_ready = Some(LabWeapon::Freeze);
                lab.lab_preview_weapon = LabWeapon::Freeze;
                self.generators.push(lab);

                // Central Neutral Tactical Cluster
                self.generators.push(Generator::new(
                    4, 405.0, 128.0, Faction::Neutral, GeneratorKind::House, 0, 7,
                ));
                self.generators.push(Generator::new(
                    5, 410.0, 474.0, Faction::Neutral, GeneratorKind::Barracks, 1, 12,
                ));
                self.generators.push(Generator::new(
                    6, 404.0, 304.0, Faction::Neutral, GeneratorKind::Fort, 0, 9,
                ));

                // Right Rival Red Cluster
                self.generators.push(Generator::new(
                    7, 658.0, 146.0, Faction::Red, GeneratorKind::Barracks, 2, 24,
                ));
                self.generators.push(Generator::new(
                    8, 578.0, 306.0, Faction::Red, GeneratorKind::Fort, 1, 26,
                ));
                self.generators.push(Generator::new(
                    9, 668.0, 466.0, Faction::Red, GeneratorKind::House, 0, 10,
                ));

                // Dark-eyed viscous slime barrier tendrils creating clean tactical lanes
                self.walls.push(SlimeWall {
                    x1: 318.0,
                    y1: 266.0,
                    x2: 332.0,
                    y2: 388.0,
                    thickness: 15.0,
                });
                self.walls.push(SlimeWall {
                    x1: 486.0,
                    y1: 210.0,
                    x2: 476.0,
                    y2: 338.0,
                    thickness: 15.0,
                });
            }
            StageMode::GeneratorFillLab => {
                self.ai_enabled = false;
                self.rebuild_unit_tester_scene();
            }
            StageMode::FactionsShowcase => {
                self.ai_enabled = false;
                let factions = [
                    (Faction::Blue, GeneratorKind::Barracks, 3, 46, 130.0, 175.0, "Blue Spawner"),
                    (Faction::Red, GeneratorKind::Fort, 3, 68, 400.0, 148.0, "Red Fort"),
                    (Faction::Green, GeneratorKind::Lab, 2, 110, 670.0, 175.0, "Green Lab"),
                    (Faction::Orange, GeneratorKind::Barracks, 2, 24, 155.0, 430.0, "Amber Spawner"),
                    (Faction::Neutral, GeneratorKind::House, 0, 6, 400.0, 448.0, "Neutral Pod"),
                    (Faction::Black, GeneratorKind::Boss, 0, 240, 645.0, 418.0, "Obsidian Boss"),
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
                    x: 265.0,
                    y: 162.0,
                    vx: 68.0,
                    vy: -8.0,
                    speed: 68.0,
                    launch_timer: 0.0,
                    arrive_timer: 0.0,
                    phase: 0.0,
                    anim_phase: 0.5,
                });
                self.packets.push(Packet {
                    id: 2,
                    faction: Faction::Orange,
                    src_id: 3,
                    dst_id: 4,
                    units: 12,
                    x: 276.0,
                    y: 438.0,
                    vx: 55.0,
                    vy: 5.0,
                    speed: 55.0,
                    launch_timer: 0.0,
                    arrive_timer: 0.0,
                    phase: 1.5,
                    anim_phase: 2.1,
                });
                self.bolts.push(TurretBolt {
                    x: 342.0,
                    y: 145.0,
                    vx: -185.0,
                    vy: 18.0,
                    faction: Faction::Red,
                    target_packet_id: 1,
                    ttl: 0.5,
                });
                self.splashes.push(SplashEffect {
                    x: 400.0,
                    y: 448.0,
                    faction: Faction::Blue,
                    t: 0.14,
                    duration: 0.45,
                    max_radius: 58.0,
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

        // All-units & tiers matrix showcase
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

        let row2_y = 308.0;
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

        let row3_y = 480.0;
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
            g.lab_preview_weapon = LabWeapon::from_u32(lvl as u32);
            g.lab_charge = Some((g.lab_preview_weapon, 8.0, LAB_CHARGE_TIME));
            g.label = Some(match lvl {
                0 => "Lab Cryo",
                1 => "Lab Toxic",
                _ => "Lab Surge",
            });
            self.generators.push(g);
        }

        let mut boss = Generator::new(
            14, 472.0, 476.0, Faction::Black, GeneratorKind::Boss, 0, 210,
        );
        boss.label = Some("Boss");
        self.generators.push(boss);

        let mut frozen = Generator::new(
            15, 615.0, 480.0, Faction::Neutral, GeneratorKind::Barracks, 2, 18,
        );
        frozen.frozen = true;
        frozen.label = Some("Frozen");
        self.generators.push(frozen);

        let mut infected = Generator::new(
            16, 722.0, 480.0, Faction::Orange, GeneratorKind::House, 0, 14,
        );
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
                // Packet surge launch + unit squash-stretch recoil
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
                    });
                }
                self.tags.push(FloatingTag {
                    x: gx,
                    y: gy - 68.0,
                    text: "LAUNCH!".to_string(),
                    color: fac.palette().1,
                    t: 0.0,
                    duration: 0.9,
                });
            }
            2 => {
                // Fort crystal crest flare + homing crystal bolt firing
                let gx = self.generators[target_idx].x;
                let gy = self.generators[target_idx].y;
                let fac = self.generators[target_idx].faction;
                self.generators[target_idx].crystal_glow = 1.0;
                self.generators[target_idx].bounce_t = 0.7;
                let enemy_fac = if fac == Faction::Red {
                    Faction::Blue
                } else {
                    Faction::Red
                };
                let pid = self.next_packet_id;
                self.next_packet_id += 1;
                self.packets.push(Packet {
                    id: pid,
                    faction: enemy_fac,
                    src_id: target_idx,
                    dst_id: target_idx,
                    units: 12,
                    x: gx + 175.0,
                    y: gy - 38.0,
                    vx: -48.0,
                    vy: 12.0,
                    speed: 50.0,
                    launch_timer: 0.0,
                    arrive_timer: 0.0,
                    phase: 0.0,
                    anim_phase: 0.0,
                });
                self.bolts.push(TurretBolt {
                    x: gx + 18.0,
                    y: gy - 62.0,
                    vx: 205.0,
                    vy: 14.0,
                    faction: fac,
                    target_packet_id: pid,
                    ttl: 1.2,
                });
                self.tags.push(FloatingTag {
                    x: gx,
                    y: gy - 110.0,
                    text: "CRYSTAL BOLT!".to_string(),
                    color: [0x9A, 0xF5, 0xFF],
                    t: 0.0,
                    duration: 0.9,
                });
            }
            3 => {
                // Lab weapon bubble plume + pulse wave
                let gx = self.generators[target_idx].x;
                let gy = self.generators[target_idx].y;
                let w = self.tester_weapon;
                self.generators[target_idx].bounce_t = 0.85;
                self.generators[target_idx].lab_preview_weapon = w;
                self.generators[target_idx].lab_ready = Some(w);
                for k in 0..14 {
                    let fk = k as f32;
                    let spread = ((fk * 1.73).sin()) * 16.0;
                    self.weapon_bubbles.push(WeaponBubble {
                        x: gx + spread,
                        y: gy - 38.0 - (k % 3) as f32 * 6.0,
                        vx: ((fk * 2.3).cos()) * 16.0,
                        vy: -(36.0 + (k % 5) as f32 * 10.0),
                        radius: 4.0 + (k % 3) as f32 * 2.0,
                        weapon: w,
                        t: 0.0,
                        duration: 1.25,
                    });
                }
                self.splashes.push(SplashEffect {
                    x: gx,
                    y: gy,
                    faction: match w {
                        LabWeapon::Freeze => Faction::Blue,
                        LabWeapon::Infect => Faction::Green,
                        LabWeapon::Capture => Faction::Red,
                    },
                    t: 0.0,
                    duration: 0.65,
                    max_radius: 92.0,
                });
                self.tags.push(FloatingTag {
                    x: gx,
                    y: gy - 110.0,
                    text: format!("{} FUMES!", w.label().to_uppercase()),
                    color: w.fume_rgb(),
                    t: 0.0,
                    duration: 1.0,
                });
            }
            4 => {
                // Upgrade / Morph ring pop
                let g = &mut self.generators[target_idx];
                if g.kind.max_level() > 0 {
                    g.level = (g.level + 1) % (g.kind.max_level() + 1);
                    self.tester_level = g.level;
                }
                g.morph_total = 0.85;
                g.morph_timer = 0.85;
                g.bounce_t = 1.0;
                let gx = g.x;
                let gy = g.y;
                let lvl = g.level;
                self.tags.push(FloatingTag {
                    x: gx,
                    y: gy - 72.0,
                    text: format!("MORPH L{}", lvl),
                    color: [0xFF, 0xEA, 0x7A],
                    t: 0.0,
                    duration: 1.0,
                });
            }
            5 => {
                // Capture splash ripple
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
                    max_radius: 94.0,
                });
            }
            6 => {
                // Toggle Frozen / Infected status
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
        self.sync_selected_primary();
    }

    pub fn set_shift(&mut self, held: bool) {
        self.shift_held = held;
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
        // ~10% per 60Hz frame interpolation (`dt * 6.0`), instant if dt >= 1.0
        let alpha = (dt * 6.0).clamp(0.0, 1.0);
        for i in 0..6 {
            self.hud_shares[i] += (target[i] - self.hud_shares[i]) * alpha;
        }
    }

    pub fn step(&mut self, dt: f32) {
        if self.paused {
            return;
        }
        let dt = (dt * self.sim_speed).clamp(0.0, 0.08);
        self.time += dt;

        if self.selected_id.is_some() && self.radial_anim < 1.0 {
            self.radial_anim = (self.radial_anim + dt * 7.5).min(1.0);
        }

        let mut spawned_bubbles = Vec::new();
        let mut spawned_tags = Vec::new();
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

            // Lab weapon-colored bubbles rising out of the helical coils!
            if let Some(weapon) = g.active_lab_weapon() {
                if !g.frozen {
                    let rate = if g.lab_ready.is_some() || g.lab_charge.is_some() {
                        4.2
                    } else {
                        1.8
                    };
                    g.bubble_accum += dt * rate;
                    while g.bubble_accum >= 1.0 {
                        g.bubble_accum -= 1.0;
                        let coil_side = if ((self.time * 13.0) as i32) % 2 == 0 {
                            -10.0
                        } else {
                            10.0
                        };
                        let jitter = ((self.time * 19.3 + g.phase).sin()) * 4.5;
                        spawned_bubbles.push(WeaponBubble {
                            x: g.x + coil_side + jitter,
                            y: g.y - 38.0,
                            vx: ((self.time * 7.1 + g.phase).cos()) * 8.0,
                            vy: -(24.0 + ((g.phase * 3.0).sin().abs()) * 14.0),
                            radius: 3.2 + ((self.time * 5.0).sin().abs()) * 1.8,
                            weapon,
                            t: 0.0,
                            duration: 1.15,
                        });
                    }
                }
            }

            // Lab weapon charging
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
                            spawned_tags.push(FloatingTag {
                                x: g.x,
                                y: g.y - 48.0,
                                text: format!("{} Ready!", weapon.label()),
                                color: weapon.fume_rgb(),
                                t: 0.0,
                                duration: 1.2,
                            });
                        } else {
                            // Loop smoothly in showcase/tester modes
                            g.lab_charge = Some((weapon, 0.0, total));
                        }
                    } else {
                        g.lab_charge = Some((weapon, elapsed, total));
                    }
                }
            }

            if self.mode != StageMode::InteractiveArena {
                continue;
            }

            // Production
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

            // Over-cap & Infection decay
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

        // Fort crystal targeting & firing (fires from crystal crest tip!)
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
                        let crest_y = g.y - 34.0;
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
            self.bolts.extend(new_bolts);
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
                self.packets[pi].units -= FORT_BOLT_DAMAGE;
                self.splashes.push(SplashEffect {
                    x: bx,
                    y: by,
                    faction: bfac,
                    t: 0.0,
                    duration: 0.28,
                    max_radius: 24.0,
                });
                if self.packets[pi].units <= 0 {
                    self.packets.swap_remove(pi);
                }
                self.bolts.swap_remove(i);
                continue;
            }
            i += 1;
        }

        // Update packets
        if self.mode == StageMode::InteractiveArena {
            self.step_packets(dt);
            self.merge_packets();
            if self.ai_enabled {
                self.step_ai(dt);
            }
        } else {
            // In UnitTester / Showcase, animate fired demo packets along their velocity vector!
            for p in &mut self.packets {
                p.phase += dt * 7.0;
                p.anim_phase = (p.anim_phase + dt * TAU * (60.0 / 39.0)) % TAU;
                if self.mode == StageMode::GeneratorFillLab {
                    p.x += p.vx * dt;
                    p.y += p.vy * dt;
                }
            }
            if self.mode == StageMode::GeneratorFillLab {
                self.packets
                    .retain(|p| p.x > -40.0 && p.x < LOGICAL_W + 40.0 && p.y > -40.0 && p.y < LOGICAL_H + 40.0);
            }
        }

        // Update splash effects, weapon bubbles, tags, and HUD bar
        self.splashes.retain_mut(|s| {
            s.t += dt;
            s.t < s.duration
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
        self.update_hud_shares(dt);
    }

    fn step_packets(&mut self, dt: f32) {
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
            let (tx, ty) = steer_around_walls(p.x, p.y, dst.x, dst.y, &self.walls);
            let dx = tx - p.x;
            let dy = ty - p.y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= 22.0 {
                arrivals.push((p.dst_id, p.faction, p.units));
                p.arrive_timer = 0.001;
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
        let (gx, gy, def, cur_fac, cur_units) = {
            let g = &mut self.generators[dst_id];
            g.bounce_t = g.bounce_t.max(0.55);
            if g.faction == fac {
                g.units = (g.units + units).min(PACKET_MAX_UNITS);
                g.capture_splash = 0.22;
                g.splash_faction = Some(fac);
                return;
            }
            (g.x, g.y, g.stats().def, g.faction, g.units)
        };
        let effective_atk = (units as f32) / def;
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
            if !fac.is_playable() {
                self.selected_ids.retain(|&id| id != dst_id);
                self.sync_selected_primary();
            }
            self.splashes.push(SplashEffect {
                x: gx,
                y: gy,
                faction: fac,
                t: 0.0,
                duration: 0.48,
                max_radius: 56.0,
            });
            self.tags.push(FloatingTag {
                x: gx,
                y: gy - 44.0,
                text: "CAPTURED!".to_string(),
                color: fac.palette().1,
                t: 0.0,
                duration: 1.0,
            });
        } else {
            let _ = cur_fac;
            {
                let g = &mut self.generators[dst_id];
                g.units = (g.units - (effective_atk.floor() as i32)).max(0);
                g.capture_splash = 0.18;
                g.splash_faction = Some(fac);
            }
            self.splashes.push(SplashEffect {
                x: gx,
                y: gy,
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
        self.generators[src_id].bounce_t = 0.8;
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
            x: sx + (dx / d) * 24.0,
            y: sy + (dy / d) * 24.0,
            vx: (dx / d) * speed,
            vy: (dy / d) * speed,
            speed,
            launch_timer: 0.9,
            arrive_timer: 0.0,
            phase: (pid as f32) * 0.7,
            anim_phase: (pid as f32) * 0.4,
        });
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
        self.generators[lab_id].units -= cost;
        self.generators[lab_id].lab_ready = None;
        self.generators[lab_id].bounce_t = 0.9;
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
                t.bounce_t = 0.8;
                self.selected_ids.retain(|&id| id != target_id);
                self.sync_selected_primary();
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
                    text: "CRYO FROZEN!".to_string(),
                    color: weapon.fume_rgb(),
                    t: 0.0,
                    duration: 1.1,
                });
            }
            LabWeapon::Infect => {
                let t = &mut self.generators[target_id];
                t.infected = true;
                t.frozen = false;
                t.bounce_t = 0.8;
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
                    text: "TOXIC INFECT!".to_string(),
                    color: weapon.fume_rgb(),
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
                t.bounce_t = 1.0;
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
                    color: weapon.fume_rgb(),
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
        let ring_r = 60.0;
        match g.kind {
            GeneratorKind::House => {
                let specs: [(RadialAction, f32, i32, &str); 3] = [
                    (RadialAction::BuildBarracks, -2.18, 5, "Spawner"),
                    (RadialAction::BuildFort, -1.57, 10, "Fort"),
                    (RadialAction::BuildLab, -0.96, 10, "Lab"),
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
                            g.units >= w.cost()
                                && g.lab_charge.is_none()
                                && (g.lab_ready.is_none() || g.lab_ready == Some(w)),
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
                g.bounce_t = 1.0;
                true
            }
            RadialAction::BuildFort if kind == GeneratorKind::House && units >= 10 => {
                let g = &mut self.generators[id];
                g.units -= 10;
                g.kind = GeneratorKind::Fort;
                g.level = 0;
                g.morph_total = 0.8;
                g.morph_timer = 0.8;
                g.bounce_t = 1.0;
                true
            }
            RadialAction::BuildLab if kind == GeneratorKind::House && units >= 10 => {
                let g = &mut self.generators[id];
                g.units -= 10;
                g.kind = GeneratorKind::Lab;
                g.level = 0;
                g.morph_total = 0.8;
                g.morph_timer = 0.8;
                g.bounce_t = 1.0;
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
                        g.bounce_t = 1.0;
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
                        return true;
                    }
                    if g.lab_charge.is_none() {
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

        if self.mode == StageMode::GeneratorFillLab && self.unit_focus.is_some() {
            // Clicking isolated unit in tester fires a quick test launch!
            if self.stage_hit_generator(lx, ly).is_some() {
                self.trigger_unit_anim(1);
            }
            return;
        }

        if self.mode != StageMode::InteractiveArena {
            return;
        }

        // 1. Lab weapon targeting click
        if let Some((lab_id, weapon)) = self.pending_weapon {
            if let Some(tid) = self.stage_hit_generator(lx, ly) {
                if self.apply_lab_weapon(lab_id, weapon, tid) {
                    self.pending_weapon = None;
                    return;
                }
            }
            self.pending_weapon = None;
        }

        // 2. Check radial buttons on single selected generator
        if self.selected_ids.len() == 1 {
            let sel = self.selected_ids[0];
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

        // 3. Generator hit
        if let Some(hit_id) = self.stage_hit_generator(lx, ly) {
            let (hit_ready, hit_playable, hit_can_act) = {
                let hit_gen = &self.generators[hit_id];
                (
                    hit_gen.lab_ready,
                    hit_gen.faction.is_playable(),
                    hit_gen.can_act(),
                )
            };

            // Double-click < 500ms on same target -> 100% Send-All from last_sources!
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

            // Shift-click toggles multi-selection
            if self.shift_held && hit_playable && hit_can_act {
                if let Some(pos) = self.selected_ids.iter().position(|&id| id == hit_id) {
                    self.selected_ids.remove(pos);
                } else {
                    self.selected_ids.push(hit_id);
                }
                self.sync_selected_primary();
                return;
            }

            // Clicking ready Lab while selected arms its weapon!
            if self.selected_ids == [hit_id] {
                if let Some(w) = hit_ready {
                    self.pending_weapon = Some((hit_id, w));
                    return;
                }
            }

            // If we have active selected source(s) and click a different target -> send 50%!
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
            }

            if hit_playable && hit_can_act {
                self.selected_ids = vec![hit_id];
                self.dragging_from = Some(hit_id);
                self.sync_selected_primary();
            } else {
                self.selected_ids.clear();
                self.sync_selected_primary();
            }
            self.last_click_id = Some(hit_id);
            self.last_click_time = self.time;
        } else {
            // Start marquee box-select when clicking open vat space!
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
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.ai_enabled = false;
        assert_eq!(s.generators[1].units, 10);
        s.generators[0].units = 15;
        for _ in 0..52 {
            s.step(0.05);
        }
        assert!(s.generators[0].units >= 17);

        s.generators[0].units = 24;
        for _ in 0..32 {
            s.step(0.05);
        }
        assert_eq!(s.generators[0].units, 23);
    }

    #[test]
    fn packet_send_merge_and_fort_defense_math() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.ai_enabled = false;
        s.generators[0].units = 20;
        assert!(s.send_units(0, 4, 0.5));
        assert_eq!(s.generators[0].units, 10);
        assert_eq!(s.packets.len(), 1);
        assert_eq!(s.packets[0].units, 10);

        assert!(s.send_units(0, 4, 0.5));
        s.merge_packets();
        assert_eq!(s.packets.len(), 1);
        assert_eq!(s.packets[0].units, 15);

        s.generators[6].units = 10;
        s.apply_packet_arrival(6, Faction::Blue, 18);
        assert_eq!(s.generators[6].faction, Faction::Neutral);
        assert_eq!(s.generators[6].units, 1);

        s.apply_packet_arrival(6, Faction::Blue, 5);
        assert_eq!(s.generators[6].faction, Faction::Blue);
        assert_eq!(s.generators[6].units, 3);
    }

    #[test]
    fn lab_weapons_freeze_infect_and_capture() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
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
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        assert!(s.execute_radial_action(1, RadialAction::BuildBarracks));
        assert_eq!(s.generators[1].kind, GeneratorKind::Barracks);
        assert_eq!(s.generators[1].units, 5);
        assert!(s.generators[1].is_locked());
    }

    #[test]
    fn jelly_go_marquee_double_click_and_space_select() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.ai_enabled = false;
        // Space selects all owned Spawners (or owned playable units)
        s.select_all_spawners();
        assert_eq!(s.selected_ids, vec![0]);

        // Marquee drag box across left Blue cluster (x=60..220, y=100..520)
        s.pointer_down(STAGE_OFFSET_X + 60.0, STAGE_OFFSET_Y + 100.0);
        s.pointer_move(STAGE_OFFSET_X + 220.0, STAGE_OFFSET_Y + 520.0);
        assert!(s.marquee_rect().is_some());
        s.pointer_up(STAGE_OFFSET_X + 220.0, STAGE_OFFSET_Y + 520.0);
        assert!(s.selected_ids.contains(&0));
        assert!(s.selected_ids.contains(&1));
        assert!(s.selected_ids.contains(&2));

        // First click on target sends 50% from all selected sources
        s.generators[0].units = 20;
        s.generators[1].units = 10;
        s.generators[2].units = 30;
        let t_x = STAGE_OFFSET_X + s.generators[4].x;
        let t_y = STAGE_OFFSET_Y + s.generators[4].y;
        s.pointer_down(t_x, t_y);
        assert_eq!(s.generators[0].units, 10);
        assert_eq!(s.generators[1].units, 5);
        assert_eq!(s.generators[2].units, 15);

        // Second click within < 500ms sends remaining 100% from last_sources!
        s.step(0.15);
        s.pointer_down(t_x, t_y);
        assert_eq!(s.generators[0].units, 0);
        assert_eq!(s.generators[1].units, 0);
        assert_eq!(s.generators[2].units, 0);
    }
}
