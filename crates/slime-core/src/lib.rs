pub mod levels;

use std::f32::consts::TAU;

use levels::{CampaignLevel, LevelAi, LevelFaction, LevelKind, CAMPAIGN_LEVELS};

pub const LOGICAL_W: f32 = 1024.0;
pub const LOGICAL_H: f32 = 640.0;
pub const CANVAS_W: u32 = 1024;
pub const CANVAS_H: u32 = 640;
pub const STAGE_OFFSET_X: f32 = 0.0;
pub const STAGE_OFFSET_Y: f32 = 0.0;

pub const PACKET_MERGE_DIST: f32 = 26.0;
pub const PACKET_MAX_UNITS: i32 = 999;
pub const FORT_RANGE: f32 = 159.0;
pub const FORT_BOLT_SPEED: f32 = 200.0;
pub const FORT_BOLT_DAMAGE: i32 = 2;
pub const LAB_CHARGE_TIME: f32 = 15.0;
pub const DECAY_TICK_DT: f32 = 1.5;
pub const MARQUEE_RADIUS: f32 = 15.0;
pub const DOUBLE_CLICK_WINDOW: f32 = 0.50;

pub const SFX_LAUNCH: u32 = 1 << 0;
pub const SFX_CAPTURE: u32 = 1 << 1;
pub const SFX_UPGRADE: u32 = 1 << 2;
pub const SFX_BOLT: u32 = 1 << 3;
pub const SFX_WEAPON: u32 = 1 << 4;
pub const SFX_BONUS: u32 = 1 << 5;
pub const SFX_VICTORY: u32 = 1 << 6;
pub const SFX_DEFEAT: u32 = 1 << 7;
pub const SFX_SELECT: u32 = 1 << 8;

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

    pub fn from_level(lf: LevelFaction) -> Self {
        match lf {
            LevelFaction::Neutral => Faction::Neutral,
            LevelFaction::Blue => Faction::Blue,
            LevelFaction::Red => Faction::Red,
            LevelFaction::Green => Faction::Green,
            LevelFaction::Amber => Faction::Orange,
            LevelFaction::Obsidian => Faction::Black,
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

    /// (core_rgb, highlight_rgb, shade_rgb) tuned for crisp contrast on calm pastel chapters
    pub fn palette(self) -> ([u8; 3], [u8; 3], [u8; 3]) {
        match self {
            Faction::Blue => ([0x14, 0x8C, 0xF5], [0x78, 0xD8, 0xFF], [0x09, 0x52, 0xAC]),
            Faction::Neutral => ([0x8A, 0x94, 0xA0], [0xC2, 0xCC, 0xD6], [0x54, 0x5E, 0x68]),
            Faction::Red => ([0xDF, 0x2B, 0x3A], [0xFF, 0x86, 0x8E], [0x8E, 0x11, 0x1E]),
            Faction::Green => ([0x20, 0xB8, 0x48], [0x82, 0xF2, 0x96], [0x0D, 0x6E, 0x28]),
            Faction::Orange => ([0xF6, 0x90, 0x12], [0xFF, 0xCD, 0x64], [0xA8, 0x50, 0x04]),
            Faction::Black => ([0x44, 0x4C, 0x62], [0x88, 0x95, 0xB4], [0x1C, 0x20, 0x2E]),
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

    pub fn from_level(lk: LevelKind) -> Self {
        match lk {
            LevelKind::Pod => GeneratorKind::House,
            LevelKind::Spawner => GeneratorKind::Barracks,
            LevelKind::Fort => GeneratorKind::Fort,
            LevelKind::Lab => GeneratorKind::Lab,
            LevelKind::Boss => GeneratorKind::Boss,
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

    /// Exact Jelly Go `<buildings>` XML values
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
                const RATES: [f32; 5] = [0.5, 0.85, 1.2, 1.6, 2.0];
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
            LabWeapon::Freeze => "Freeze",
            LabWeapon::Infect => "Infect",
            LabWeapon::Capture => "Capture",
        }
    }

    pub fn fume_rgb(self) -> [u8; 3] {
        match self {
            LabWeapon::Freeze => [0x42, 0xEC, 0xFF],
            LabWeapon::Infect => [0x8A, 0xF5, 0x28],
            LabWeapon::Capture => [0xFF, 0x4C, 0x90],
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
            VatTheme::EasyEmerald => "Easy Meadow",
            VatTheme::EasyAqua => "Normal Mist",
            VatTheme::MidDeepSea => "Hard Dusk",
            VatTheme::HardViolet => "Crazy Amber",
            VatTheme::HardCrimson => "Insane Slate",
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchOutcome {
    Playing = 0,
    Victory = 1,
    Defeat = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BonusKind {
    Speed = 0,      // +50 speed for 80s
    Defense = 1,    // +1.5 def for 40s
    Production = 2, // +1.0 prod/s for 25s
}

impl BonusKind {
    pub fn duration(self) -> f32 {
        match self {
            BonusKind::Speed => 80.0,
            BonusKind::Defense => 40.0,
            BonusKind::Production => 25.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            BonusKind::Speed => "Speed +50",
            BonusKind::Defense => "Shield +1.5",
            BonusKind::Production => "Prod +1/s",
        }
    }

    pub fn rgb(self) -> [u8; 3] {
        match self {
            BonusKind::Speed => [0x3C, 0xD4, 0xFF],
            BonusKind::Defense => [0xFF, 0xCC, 0x42],
            BonusKind::Production => [0x58, 0xEB, 0x7A],
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FactionBoosts {
    pub speed_rem: f32,
    pub defense_rem: f32,
    pub prod_rem: f32,
}

#[derive(Clone, Debug)]
pub struct BonusOrb {
    pub target_id: usize,
    pub kind: BonusKind,
    pub x: f32,
    pub y: f32,
    pub target_y: f32,
    pub landed: bool,
    pub pulse: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MatchStats {
    pub killed: i32,
    pub killed_fort: i32,
    pub captured_neutral: u32,
    pub captured_total: u32,
    pub upgrades_cost: i32,
    pub created_barracks: u32,
    pub created_forts: u32,
    pub created_labs: u32,
    pub lab_freezes: u32,
    pub lab_infects: u32,
    pub lab_captures: u32,
    pub bonuses_picked: u32,
    pub jellies_produced: u32,
}

#[derive(Clone, Debug)]
pub struct AiAgent {
    pub faction: Faction,
    pub kind: LevelAi,
    pub timer: f32,
    pub tick_dt: f32,
    pub slow_cycles: u8,
    pub stall_ticks: u8,
    pub prev_owned: usize,
    pub regen_timer: f32,
    pub boss_rush_cd: f32,
}

#[derive(Clone, Debug)]
pub struct TutorialGuide {
    pub level: u8,
    pub step: u8,
    pub double_click_warn: f32,
    pub upgrade_count: u32,
    pub home_selected: bool,
    pub lab_loaded_once: bool,
}

impl TutorialGuide {
    pub fn new(level: u8) -> Self {
        Self {
            level,
            step: 0,
            double_click_warn: 0.0,
            upgrade_count: 0,
            home_selected: false,
            lab_loaded_once: false,
        }
    }

    pub fn message(&self) -> Option<&'static str> {
        if self.double_click_warn > 0.0 {
            return Some("Tip: Avoid sending all jellies too early while your colony is small!");
        }
        match self.level {
            1 => match self.step {
                0 => Some("Step 1: Click your blue jelly to select it."),
                1 => Some("Step 2: Click the red jelly to send half your jellies!"),
                _ => Some("Capture all red jellies! (Double-click target to send 100%)"),
            },
            2 => match self.step {
                0 => Some("Select your blue jelly, or press SPACE / drag a box to select multiple."),
                1 => Some("Capture neutral grey jellies first to grow your production!"),
                _ => Some("Overpower all enemies! Double-click target to surge 100%."),
            },
            3 => match self.step {
                0 => Some("Click your blue Spawner to reveal its Upgrade button above it."),
                1 => Some("Click Upgrade (-5) to evolve your Spawner for faster jelly growth!"),
                _ => Some("Upgraded Spawners hold more jellies and produce faster!"),
            },
            4 => match self.step {
                0 => Some("Hover or select multiple jellies and upgrade when they reach full cap!"),
                _ => Some("Use upgraded Spawners to overwhelm the opponent."),
            },
            5 => match self.step {
                0 => Some("Forts defend with x2 armor and shoot incoming jellies inside range!"),
                _ => Some("Capture the Fort or overwhelm its defense by double-clicking!"),
            },
            8 => match self.step {
                0 => Some("Labs hold special weapons! Click your blue Lab to see Freeze (-25)."),
                1 => Some("Charge Freeze, then click the Lab and click an enemy to turn it Neutral!"),
                _ => Some("Frozen jellies cannot produce or fire while frozen!"),
            },
            9 => match self.step {
                0 => Some("Upgrade your Lab to Tier 1 (-15) to unlock Infect!"),
                1 => Some("Feed your Lab to 30+ jellies, then charge & fire Infect at an enemy!"),
                _ => Some("Infected buildings lose jellies over time until captured or cleared."),
            },
            10 => match self.step {
                0 => Some("Click a blue Pod and morph it into a Spawner, Fort, or Lab!"),
                _ => Some("Transform Pods early to build the economy you need."),
            },
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Generator {
    pub id: usize,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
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
            scale: 1.0,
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
        (self.units as f32 / cap).clamp(0.10, 1.35)
    }

    pub fn swell_scale(&self) -> f32 {
        let cap = self.stats().cap.max(1) as f32;
        let base = self.scale;
        if self.units > self.stats().cap {
            let over = ((self.units as f32 - cap) / cap * 0.10).min(0.28);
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
        let base = match self.kind {
            GeneratorKind::Boss => 74.0,
            GeneratorKind::Fort => 42.0 + (self.level as f32) * 2.5,
            GeneratorKind::Barracks => 38.0 + (self.level as f32) * 3.0,
            GeneratorKind::Lab => 40.0 + (self.level as f32) * 3.5,
            GeneratorKind::House => 36.0,
        };
        base * self.scale.max(0.75)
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
    pub waypoints: Vec<(f32, f32)>,
}

impl Packet {
    /// Big, readable Jelly Go slime orb scaled smoothly from 1.0x..1.5x by unit count (never alters speed!)
    pub fn radius(&self) -> f32 {
        let scale = ((self.units as f32 / 100.0) + 1.0).clamp(1.0, 1.5);
        16.5 * scale + ((self.units as f32).clamp(1.0, 90.0).sqrt() * 0.44)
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
pub struct LabBeam {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub weapon: LabWeapon,
    pub t: f32,
    pub duration: f32,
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

    fn next_rand(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x as f32) / (u32::MAX as f32)
    }

    fn sync_selected_primary(&mut self) {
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
            });
        }

        // Tutorial levels 1, 2, 3, 5, 8, 10 intentionally have ais=[] in Jelly Go;
        // every other level (4, 6, 7, 9, 11..75) carries its own SWF AI list.
        self.update_hud_shares(1.0);
    }

    pub fn rebuild_path_graph(&mut self) {
        let nb = self.generators.len();
        self.path_nodes.clear();
        for g in &self.generators {
            self.path_nodes.push((g.x, g.y));
        }
        for &(wx, wy) in &self.level_waypoints {
            self.path_nodes.push((wx, wy));
        }
        // Also add subtle wall-endpoint escape nodes outside tight wall tips so even slightly offset
        // mid-flight packets or missing waypoints always have a guaranteed bypass route
        for w in &self.walls {
            let dx = w.x2 - w.x1;
            let dy = w.y2 - w.y1;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let ux = dx / len;
            let uy = dy / len;
            for &(cx, cy) in &[
                ((w.x1 - ux * 20.0).clamp(26.0, LOGICAL_W - 26.0), (w.y1 - uy * 20.0).clamp(26.0, LOGICAL_H - 26.0)),
                ((w.x2 + ux * 20.0).clamp(26.0, LOGICAL_W - 26.0), (w.y2 + uy * 20.0).clamp(26.0, LOGICAL_H - 26.0)),
            ] {
                if self.path_nodes.iter().all(|&(px, py)| (px - cx).hypot(py - cy) > 14.0) {
                    self.path_nodes.push((cx, cy));
                }
            }
        }

        let n = self.path_nodes.len();
        let inf = 1.0e9_f32;
        let mut dist = vec![vec![inf; n]; n];
        let mut next = vec![vec![None; n]; n];
        for i in 0..n {
            dist[i][i] = 0.0;
            next[i][i] = Some(i);
            let (ax, ay) = self.path_nodes[i];
            for j in (i + 1)..n {
                let (bx, by) = self.path_nodes[j];
                if clear_line_of_sight(ax, ay, bx, by, &self.walls) {
                    let d = (bx - ax).hypot(by - ay);
                    dist[i][j] = d;
                    dist[j][i] = d;
                    next[i][j] = Some(j);
                    next[j][i] = Some(i);
                }
            }
        }
        for k in 0..n {
            for i in 0..n {
                let dik = dist[i][k];
                if dik >= inf * 0.5 {
                    continue;
                }
                for j in 0..n {
                    let cand = dik + dist[k][j];
                    if cand < dist[i][j] {
                        dist[i][j] = cand;
                        next[i][j] = next[i][k];
                    }
                }
            }
        }
        self.path_dist = dist;
        self.path_next = next;
        let _ = nb;
    }

    pub fn path_distance(&self, src_id: usize, dst_id: usize) -> f32 {
        if src_id < self.path_dist.len() && dst_id < self.path_dist[src_id].len() {
            let d = self.path_dist[src_id][dst_id];
            if d < 1.0e8 {
                return d;
            }
        }
        if src_id < self.generators.len() && dst_id < self.generators.len() {
            let s = &self.generators[src_id];
            let d = &self.generators[dst_id];
            return (d.x - s.x).hypot(d.y - s.y);
        }
        9999.0
    }

    pub fn compute_packet_path(&self, src_id: usize, dst_id: usize) -> Vec<(f32, f32)> {
        if dst_id >= self.generators.len() {
            return Vec::new();
        }
        let dst_pt = (self.generators[dst_id].x, self.generators[dst_id].y);
        if self.walls.is_empty()
            || src_id >= self.path_next.len()
            || dst_id >= self.path_next[src_id].len()
        {
            return vec![dst_pt];
        }
        if self.path_next[src_id][dst_id].is_none() {
            return vec![dst_pt];
        }
        let mut pts = Vec::new();
        let mut cur = src_id;
        let mut guard = 0;
        while cur != dst_id && guard < 40 {
            guard += 1;
            let Some(nxt) = self.path_next[cur][dst_id] else {
                break;
            };
            if nxt == cur {
                break;
            }
            cur = nxt;
            pts.push(self.path_nodes[cur]);
        }
        if pts.is_empty() || pts.last().copied() != Some(dst_pt) {
            pts.push(dst_pt);
        }
        pts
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
        if self.mode == StageMode::InteractiveArena && self.outcome == MatchOutcome::Playing {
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

    pub fn describe_faction_ai(&self, fac: Faction) -> Option<&'static str> {
        let a = self.ais.iter().find(|a| a.faction == fac)?;
        let desc = match (fac, a.kind) {
            (Faction::Red, LevelAi::Rush) => "Boss Rush (75% Skip + 30s Surge)",
            (Faction::Black, LevelAi::Rush) => "Obsidian Boss Rush (30s Surge)",
            (_, LevelAi::Expand) => "Agile Swarm (Multi-Wave 90%)",
            (_, LevelAi::Balanced) => "Expand + 12s Regen Cycle",
            (_, LevelAi::Defensive) => "Fortress First (3x Margin)",
            (_, LevelAi::Tactical) => "Lab Master (Superweapons + Feed)",
            (_, LevelAi::Siege) => "Coordinated Siege (Rage Multi-Wave)",
            (_, LevelAi::Rush) => "Boss Rush (30s Surge)",
        };
        Some(desc)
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
            let dst_pt = (dst.x, dst.y);

            // Advance waypoint queue using Jelly Go visibility corner-cutting (_-Pk)
            while p.waypoints.len() > 1 {
                let wp0 = p.waypoints[0];
                let d0 = (wp0.0 - p.x).hypot(wp0.1 - p.y);
                let next_pt = p.waypoints[1];
                let can_cut = p.launch_timer <= 0.55
                    && d0 <= 38.0
                    && clear_line_of_sight(p.x, p.y, next_pt.0, next_pt.1, &self.walls);
                if d0 <= 18.0 || can_cut {
                    p.waypoints.remove(0);
                } else {
                    break;
                }
            }

            let (tx, ty) = p.waypoints.first().copied().unwrap_or(dst_pt);
            let dx = tx - p.x;
            let dy = ty - p.y;
            let dist = (dx * dx + dy * dy).sqrt();
            if p.waypoints.len() <= 1 && dist <= 22.0 {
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
        let (fac, units, sx, sy, can_send) = {
            let g = &self.generators[src_id];
            (
                g.faction,
                g.units,
                g.x,
                g.y,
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
        let waypoints = self.compute_packet_path(src_id, dst_id);
        let first_pt = waypoints
            .first()
            .copied()
            .unwrap_or((self.generators[dst_id].x, self.generators[dst_id].y));
        let dx = first_pt.0 - sx;
        let dy = first_pt.1 - sy;
        let d = (dx * dx + dy * dy).sqrt().max(1.0);
        let pid = self.next_packet_id;
        self.next_packet_id += 1;
        // Exact Jelly Go speed: strictly `source.speed` (+ bonus speed), never multiplied by count!
        self.packets.push(Packet {
            id: pid,
            faction: fac,
            src_id,
            dst_id,
            units: send_n,
            x: sx + (dx / d) * 18.0,
            y: sy + (dy / d) * 18.0,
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
        self.sound_events |= SFX_WEAPON;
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
        let ring_r = 56.0 * g.scale.max(0.85);
        match g.kind {
            GeneratorKind::House => {
                if self.upgrades_locked {
                    return out;
                }
                let specs: [(RadialAction, f32, i32, &str); 3] = [
                    (RadialAction::BuildBarracks, -2.18, 5, "Spawn"),
                    (RadialAction::BuildFort, -1.57, 10, "Fort"),
                    (RadialAction::BuildLab, -0.96, 10, "Lab"),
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
                if !self.upgrades_locked {
                    if let Some(cost) = g.kind.next_upgrade_cost(g.level) {
                        items.push((RadialAction::Upgrade, cost, "Upgrade", g.units >= cost));
                    }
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
                if n > 0.0 {
                    let span = if n == 1.0 { 0.0 } else { 0.68 * (n - 1.0) };
                    for (idx, (act, cost, title, enabled)) in items.into_iter().enumerate() {
                        let ang = -std::f32::consts::FRAC_PI_2
                            - span * 0.5
                            + if n > 1.0 { (idx as f32) * (span / (n - 1.0)) } else { 0.0 };
                        out.push(RadialButton {
                            action: act,
                            x: g.x + ang.cos() * (ring_r + 12.0),
                            y: g.y + ang.sin() * (ring_r + 12.0),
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
                    if g.lab_charge.is_none() {
                        g.lab_charge = Some((w, 0.0, LAB_CHARGE_TIME));
                        self.sound_events |= SFX_UPGRADE;
                        return true;
                    }
                }
                false
            }
            _ => false,
        }
    }

    fn step_ais(&mut self, dt: f32) {
        let num_ais = self.ais.len();
        let bonus_target = self.bonus_orb.as_ref().and_then(|o| {
            if self.generators.get(o.target_id).map_or(false, |g| g.faction == Faction::Neutral) {
                Some(o.target_id)
            } else {
                None
            }
        });

        for ai_idx in 0..num_ais {
            let fac = self.ais[ai_idx].faction;
            let kind = self.ais[ai_idx].kind;
            if self.ais[ai_idx].regen_timer > 0.0 {
                self.ais[ai_idx].regen_timer = (self.ais[ai_idx].regen_timer - dt).max(0.0);
            }
            if self.ais[ai_idx].boss_rush_cd > 0.0 {
                self.ais[ai_idx].boss_rush_cd = (self.ais[ai_idx].boss_rush_cd - dt).max(0.0);
            }
            self.ais[ai_idx].timer += dt;
            if self.ais[ai_idx].timer < self.ais[ai_idx].tick_dt {
                continue;
            }
            self.ais[ai_idx].timer = 0.0;

            let owned_count = self.generators.iter().filter(|g| g.faction == fac).count();
            if owned_count == 0 {
                continue;
            }
            let in_flight = self.packets.iter().filter(|p| p.faction == fac).count();

            // Track territorial growth for _-0d regenerate() stalls
            if owned_count != self.ais[ai_idx].prev_owned {
                self.ais[ai_idx].prev_owned = owned_count;
                self.ais[ai_idx].stall_ticks = 0;
            } else {
                self.ais[ai_idx].stall_ticks = self.ais[ai_idx].stall_ticks.saturating_add(1);
            }

            // Authentic _-8p slowdown once AI controls >= 3 nodes (keeps waves breathable & natural!)
            if owned_count >= 3 && kind != LevelAi::Rush {
                self.ais[ai_idx].timer = -(self.ais[ai_idx].tick_dt * 0.60);
            }

            // Authentic _-RH Boss AI (L45 Red / L75 Obsidian): 75% cautious pause per think cycle
            if kind == LevelAi::Rush {
                if self.next_rand() < 0.75 || in_flight >= 1 {
                    continue;
                }
            } else {
                let max_in_flight = match (kind, fac) {
                    (LevelAi::Siege, _) => 3,
                    (LevelAi::Expand, _) | (_, Faction::Orange) => 2,
                    (LevelAi::Defensive, _) => 1,
                    _ => 2,
                };
                if in_flight >= max_in_flight {
                    continue;
                }
                if kind == LevelAi::Balanced && self.ais[ai_idx].stall_ticks >= 5 && self.ais[ai_idx].regen_timer <= 0.0 {
                    // _-0d regenerate(): brief 12s save & upgrade phase before heavy push
                    self.ais[ai_idx].regen_timer = 12.0;
                    self.ais[ai_idx].stall_ticks = 0;
                }
                if kind == LevelAi::Balanced && self.next_rand() < 0.30 {
                    continue;
                }
            }

            // 1. Lab Superweapon Dispatch & Charging (_-SD, _-RH, _-34, _-0d)
            let ready_lab = self.generators.iter().find(|g| {
                g.faction == fac && g.kind == GeneratorKind::Lab && g.can_act() && g.lab_ready.is_some()
            });
            if let Some(lab) = ready_lab {
                let lab_id = lab.id;
                let w = lab.lab_ready.unwrap();
                if let Some(t) = self
                    .generators
                    .iter()
                    .filter(|t| {
                        t.faction != fac
                            && t.faction != Faction::Neutral
                            && t.kind != GeneratorKind::Boss
                            && !t.frozen
                    })
                    .max_by_key(|t| ((t.units as f32) * self.effective_stats(t).def) as i32)
                {
                    let tid = t.id;
                    self.apply_lab_weapon(lab_id, w, tid);
                    continue;
                }
            } else if matches!(kind, LevelAi::Rush | LevelAi::Tactical | LevelAi::Siege | LevelAi::Balanced) {
                let lab_thresh = if kind == LevelAi::Tactical { 2 } else { 10 };
                let chargeable = self.generators.iter().find(|g| {
                    g.faction == fac
                        && g.kind == GeneratorKind::Lab
                        && g.can_act()
                        && g.lab_charge.is_none()
                        && g.lab_ready.is_none()
                        && g.units >= LabWeapon::Freeze.cost() + lab_thresh
                });
                if let Some(lab) = chargeable {
                    let lid = lab.id;
                    let w = if lab.level >= 2 && lab.units >= LabWeapon::Capture.cost() + 4 {
                        LabWeapon::Capture
                    } else if lab.level >= 1 && lab.units >= LabWeapon::Infect.cost() + 4 {
                        LabWeapon::Infect
                    } else {
                        LabWeapon::Freeze
                    };
                    self.generators[lid].lab_charge = Some((w, 0.0, LAB_CHARGE_TIME));
                }
            }

            // 2. Strategic Morphing & Upgrades tuned per archetype + color
            let mut upgraded = false;
            if !self.upgrades_locked {
                let num_forts = self.generators.iter().filter(|g| g.faction == fac && g.kind == GeneratorKind::Fort).count();
                let num_labs = self.generators.iter().filter(|g| g.faction == fac && g.kind == GeneratorKind::Lab).count();
                let fort_target = if kind == LevelAi::Defensive || fac == Faction::Green { 3 } else { 1 };
                for idx in 0..self.generators.len() {
                    let rush_roll = self.next_rand();
                    let g = &self.generators[idx];
                    if g.faction != fac || !g.can_act() || g.kind == GeneratorKind::Boss {
                        continue;
                    }
                    if kind == LevelAi::Rush && rush_roll > 0.22 {
                        continue;
                    }
                    let cap = g.stats().cap;
                    if g.kind == GeneratorKind::House && g.units >= 7 {
                        let new_k = if kind == LevelAi::Defensive && num_forts < fort_target {
                            GeneratorKind::Fort
                        } else if kind == LevelAi::Tactical && num_labs == 0 && g.units >= 12 {
                            GeneratorKind::Lab
                        } else if fac == Faction::Green && num_forts < 2 && g.units >= 12 {
                            GeneratorKind::Fort
                        } else {
                            GeneratorKind::Barracks
                        };
                        let cost = if new_k == GeneratorKind::Barracks { 5 } else { 10 };
                        if g.units >= cost + 3 {
                            let gm = &mut self.generators[idx];
                            gm.units -= cost;
                            gm.kind = new_k;
                            gm.level = 0;
                            gm.morph_total = 0.8;
                            gm.morph_timer = 0.8;
                            upgraded = true;
                            break;
                        }
                    } else if let Some(cost) = g.kind.next_upgrade_cost(g.level) {
                        let want = match kind {
                            LevelAi::Tactical if g.kind == GeneratorKind::Lab => g.units >= cost + 2,
                            LevelAi::Defensive if g.kind == GeneratorKind::Fort => g.units >= cost + 4,
                            LevelAi::Rush => g.units >= cost + 5,
                            _ => g.units >= cost.max((cap as f32 * 0.82) as i32),
                        };
                        if want {
                            let gm = &mut self.generators[idx];
                            gm.units -= cost;
                            gm.level += 1;
                            gm.morph_total = 0.8;
                            gm.morph_timer = 0.8;
                            upgraded = true;
                            break;
                        }
                    }
                }
            }
            if upgraded {
                continue;
            }
            if kind == LevelAi::Balanced && self.ais[ai_idx].regen_timer > 0.0 {
                // While regenerating, hold non-full troops and charge stronger bases
                continue;
            }

            // 3. Support & Feeding (_-SD feeds Labs, _-Eq feeds depleted Forts, _-RH occasionally feeds low Lab)
            if kind == LevelAi::Tactical || (kind == LevelAi::Rush && self.next_rand() < 0.30) {
                let target_thresh = if kind == LevelAi::Rush { LabWeapon::Freeze.cost() } else { LabWeapon::Capture.cost() };
                if let Some(lab_dst) = self
                    .generators
                    .iter()
                    .filter(|g| g.faction == fac && g.kind == GeneratorKind::Lab && g.units < target_thresh && g.lab_ready.is_none())
                    .min_by_key(|g| g.units)
                    .map(|g| g.id)
                {
                    if let Some(feeder) = self
                        .generators
                        .iter()
                        .filter(|g| g.faction == fac && g.can_act() && g.kind == GeneratorKind::Barracks && g.id != lab_dst && g.units >= (g.stats().cap as f32 * 0.65) as i32)
                        .min_by_key(|g| self.path_distance(g.id, lab_dst) as i32)
                        .map(|g| g.id)
                    {
                        let ratio = if kind == LevelAi::Rush { 0.8 } else { 0.5 };
                        self.send_units(feeder, lab_dst, ratio);
                        continue;
                    }
                }
            }
            if kind == LevelAi::Defensive || fac == Faction::Green {
                if let Some(fort_dst) = self
                    .generators
                    .iter()
                    .filter(|g| g.faction == fac && g.kind == GeneratorKind::Fort && g.units < g.stats().cap / 2)
                    .min_by_key(|g| g.units)
                    .map(|g| g.id)
                {
                    if let Some(feeder) = self
                        .generators
                        .iter()
                        .filter(|g| g.faction == fac && g.can_act() && g.kind == GeneratorKind::Barracks && g.id != fort_dst && g.units >= (g.stats().cap as f32 * 0.72) as i32)
                        .min_by_key(|g| self.path_distance(g.id, fort_dst) as i32)
                        .map(|g| g.id)
                    {
                        self.send_units(feeder, fort_dst, 0.5);
                        continue;
                    }
                }
            }

            // 4. Multi-Wave vs Precision Strikes by Archetype & Color
            //    _-Ev (Expand) & _-34 (Siege) can dispatch from MULTIPLE full buildings in one cycle!
            let rush_surge = kind == LevelAi::Rush && self.ais[ai_idx].boss_rush_cd <= 0.0;
            let max_waves_this_tick: usize = match (kind, fac) {
                (LevelAi::Expand, _) => 2,
                (LevelAi::Siege, _) => 2,
                (LevelAi::Rush, _) => 1,
                (_, Faction::Orange) => 2,
                _ => 1,
            };

            let min_src = match kind {
                LevelAi::Rush => 12,
                LevelAi::Expand => 12,
                LevelAi::Defensive => 24,
                LevelAi::Tactical => 20,
                _ => 15,
            };

            // Collect eligible ready sources sorted fullest first
            let mut src_ids: Vec<usize> = self
                .generators
                .iter()
                .filter(|src| {
                    src.faction == fac
                        && src.can_act()
                        && src.units >= min_src
                        && !(kind == LevelAi::Rush && !matches!(src.kind, GeneratorKind::Barracks | GeneratorKind::House))
                })
                .map(|g| g.id)
                .collect();
            src_ids.sort_by(|&a, &b| self.generators[b].units.cmp(&self.generators[a].units));

            let mut waves_sent = 0usize;
            for src_id in src_ids {
                if waves_sent >= max_waves_this_tick {
                    break;
                }
                let src = &self.generators[src_id];
                let cap = src.stats().cap.max(1);
                // Check _-Ev 60% full requirement for secondary burst waves
                if waves_sent > 0 && src.units < ((cap as f32) * 0.60) as i32 {
                    continue;
                }

                // Evaluate enemy incoming threat to this node
                let under_threat = self.packets.iter().any(|p| p.dst_id == src_id && p.faction != fac);
                let send_ratio = match (kind, fac) {
                    (LevelAi::Expand, _) => {
                        if under_threat { 0.4 } else if owned_count >= 2 && src.units >= ((cap as f32) * 0.65) as i32 { 0.85 } else { 0.5 }
                    }
                    (LevelAi::Siege, _) => {
                        if under_threat { 0.5 } else if owned_count >= 2 && src.units >= ((cap as f32) * 0.70) as i32 { 0.9 } else { 0.5 }
                    }
                    (LevelAi::Rush, _) => {
                        if rush_surge && src.units >= ((cap as f32) * 0.75) as i32 { 0.85 } else { 0.5 }
                    }
                    (_, Faction::Black) => if owned_count >= 4 && src.units >= cap - 3 { 0.8 } else { 0.5 },
                    _ => 0.5,
                };
                let send_n = ((src.units as f32) * send_ratio).round() as i32;

                let mut best_dst: Option<(usize, f32)> = None;
                for dst in &self.generators {
                    if dst.id == src_id || dst.faction == fac {
                        continue;
                    }
                    let dist = self.path_distance(src_id, dst.id).max(30.0);
                    if dist > 1.0e7 {
                        continue;
                    }
                    // Use live effective_stats(dst).def so Defense power-ups work accurately against AIs too!
                    let dst_def = self.effective_stats(dst).def;
                    let def_cost = ((dst.units as f32) * dst_def).ceil() as i32;

                    let margin = match kind {
                        LevelAi::Expand | LevelAi::Balanced => 3,
                        LevelAi::Defensive => 6,
                        _ => 4,
                    };
                    let strong_enough = send_n > def_cost + margin;
                    let can_chip_boss = dst.kind == GeneratorKind::Boss
                        && kind == LevelAi::Siege
                        && src.units >= ((cap as f32) * 0.72) as i32;
                    if !strong_enough && !can_chip_boss {
                        continue;
                    }

                    let mut priority = 1000.0 / dist;
                    // Neutral expansion bias (highest early game + Amber swarm + Bonus Orb contest!)
                    if dst.faction == Faction::Neutral {
                        let expand_boost = if owned_count < 3 { 2.2 } else { 1.45 };
                        priority *= match (kind, fac) {
                            (LevelAi::Expand, _) | (_, Faction::Orange) => expand_boost * 1.25,
                            (LevelAi::Balanced, _) => expand_boost * 1.15,
                            _ => expand_boost,
                        };
                        if bonus_target == Some(dst.id) {
                            priority *= 1.85; // Race to capture Neutral holding the Power-Up orb!
                        }
                    } else {
                        if fac == Faction::Red && owned_count >= 3 {
                            priority *= 1.12;
                        }
                        if kind == LevelAi::Defensive {
                            priority *= 0.45;
                        }
                    }
                    if best_dst.map_or(true, |b| priority > b.1) {
                        best_dst = Some((dst.id, priority));
                    }
                }

                if let Some((dst_id, _)) = best_dst {
                    if self.send_units(src_id, dst_id, send_ratio) {
                        if rush_surge {
                            self.ais[ai_idx].boss_rush_cd = 30.0;
                        }
                        waves_sent += 1;
                    }
                }
            }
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

pub fn clear_line_of_sight(
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    walls: &[SlimeWall],
) -> bool {
    for w in walls {
        if segment_intersects_segment(ax, ay, bx, by, w.x1, w.y1, w.x2, w.y2) {
            return false;
        }
    }
    true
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
    fn all_75_campaign_levels_load_cleanly() {
        assert_eq!(CAMPAIGN_LEVELS.len(), 75);
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        for num in 1..=75u8 {
            s.load_campaign_level(num);
            assert!(!s.generators.is_empty(), "level {} empty", num);
            assert!(
                s.generators.iter().any(|g| g.faction == Faction::Blue),
                "level {} missing Blue",
                num
            );
            assert!(
                s.generators.iter().any(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral),
                "level {} missing rival",
                num
            );
        }
    }

    #[test]
    fn all_75_levels_visibility_graph_connected() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        for num in 1..=75u8 {
            s.load_campaign_level(num);
            let nb = s.generators.len();
            for i in 0..nb {
                for j in 0..nb {
                    if i == j {
                        continue;
                    }
                    let d = s.path_distance(i, j);
                    assert!(
                        d < 1.0e7,
                        "level {} disconnected path {} -> {}",
                        num,
                        i,
                        j
                    );
                }
            }
        }
    }

    #[test]
    fn packets_route_cleanly_around_multi_wall_mazes() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        for num in [14u8, 19, 24, 37, 74] {
            s.load_campaign_level(num);
            s.ai_enabled = false;
            let b_idx = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
            let e_idx = s
                .generators
                .iter()
                .position(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral)
                .unwrap();
            s.generators[b_idx].units = 80;
            s.generators[e_idx].units = 5;
            assert!(s.send_units(b_idx, e_idx, 0.5), "send failed on L{}", num);
            let mut arrived = false;
            for _ in 0..1600 {
                s.step(0.05);
                if s.generators[e_idx].faction == Faction::Blue {
                    arrived = true;
                    break;
                }
            }
            assert!(arrived, "packet trapped around walls on L{}", num);
        }
    }

    #[test]
    fn headless_campaign_bot_beats_benchmark_levels() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        for num in [1u8, 2, 3, 5, 8, 10, 14, 19, 37, 45, 74, 75] {
            s.load_campaign_level(num);
            let mut tick_idx = 0usize;
            for _ in 0..10000 {
                tick_idx += 1;
                if tick_idx % 8 == 0 && s.outcome == MatchOutcome::Playing {
                    // Smart human-like heuristic controller
                    if num == 8 {
                        // L8 Freeze tutorial: charge Freeze on Lab and freeze both Red Forts
                        if let Some(lab) = s.generators.iter().find(|g| g.faction == Faction::Blue && g.kind == GeneratorKind::Lab) {
                            let lid = lab.id;
                            if let Some(w) = lab.lab_ready {
                                if let Some(t) = s.generators.iter().find(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral && g.kind != GeneratorKind::Boss) {
                                    let tid = t.id;
                                    s.apply_lab_weapon(lid, w, tid);
                                }
                            } else if lab.lab_charge.is_none() && lab.units >= LabWeapon::Freeze.cost() {
                                s.execute_radial_action(lid, RadialAction::ChargeWeapon(LabWeapon::Freeze));
                            }
                        }
                    } else {
                        // 1. Fire ready Lab weapons on highest non-Boss enemy
                        let ready: Option<(usize, LabWeapon)> = s
                            .generators
                            .iter()
                            .find(|g| g.faction == Faction::Blue && g.can_act() && g.lab_ready.is_some())
                            .map(|g| (g.id, g.lab_ready.unwrap()));
                        if let Some((lid, w)) = ready {
                            if let Some(t) = s
                                .generators
                                .iter()
                                .filter(|t| t.faction != Faction::Blue && t.faction != Faction::Neutral && t.kind != GeneratorKind::Boss && !t.frozen)
                                .max_by_key(|t| (t.units as f32 * t.stats().def) as i32)
                            {
                                let tid = t.id;
                                s.apply_lab_weapon(lid, w, tid);
                            }
                        }

                        // 2. Transform Pods -> Barracks, upgrade Barracks/Labs smartly (never drop exposed bases near 0!)
                        if !s.upgrades_locked {
                            let blue_count = s.generators.iter().filter(|g| g.faction == Faction::Blue).count();
                            let cheap_neu = s.generators.iter().any(|g| g.faction == Faction::Neutral && g.units <= 6);
                            for idx in 0..s.generators.len() {
                                let g = &s.generators[idx];
                                if g.faction != Faction::Blue || !g.can_act() {
                                    continue;
                                }
                                let has_hostile = s.generators.iter().any(|e| e.faction != Faction::Blue && e.faction != Faction::Neutral && e.kind != GeneratorKind::Boss);
                                if g.kind == GeneratorKind::House && g.units >= 6 && (!has_hostile || g.units >= 8 || blue_count > 2) {
                                    s.execute_radial_action(idx, RadialAction::BuildBarracks);
                                    break;
                                } else if matches!(g.kind, GeneratorKind::Barracks | GeneratorKind::Lab) {
                                    if let Some(cost) = g.kind.next_upgrade_cost(g.level) {
                                        let safe_margin = if has_hostile && cost >= 10 {
                                            if blue_count == 1 && cheap_neu { 8 } else { 6 }
                                        } else if has_hostile {
                                            2
                                        } else {
                                            0
                                        };
                                        if g.units >= cost + safe_margin {
                                            s.execute_radial_action(idx, RadialAction::Upgrade);
                                            break;
                                        }
                                    }
                                }
                            }
                        }

                        // 3. Charge Labs when wealthy
                        for idx in 0..s.generators.len() {
                            let g = &s.generators[idx];
                            if g.faction == Faction::Blue && g.kind == GeneratorKind::Lab && g.can_act() && g.lab_charge.is_none() && g.lab_ready.is_none() {
                                let w = if g.level >= 2 && g.units >= LabWeapon::Capture.cost() {
                                    Some(LabWeapon::Capture)
                                } else if g.units >= LabWeapon::Freeze.cost() + 10 {
                                    Some(LabWeapon::Freeze)
                                } else {
                                    None
                                };
                                if let Some(wp) = w {
                                    s.execute_radial_action(idx, RadialAction::ChargeWeapon(wp));
                                }
                            }
                        }

                        // 4. Expand to affordable neutrals first, or coordinate multi-source surge on weakest target!
                        let enemy_non_neutral: Vec<usize> = s
                            .generators
                            .iter()
                            .filter(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral)
                            .map(|g| g.id)
                            .collect();

                        // Authentic Boss Finale: when ONLY Boss remains, funnel Spawner output into closest Fort/Lab staging nodes until ready, then 100% ALL-IN surge!
                        if enemy_non_neutral.len() == 1 && s.generators[enemy_non_neutral[0]].kind == GeneratorKind::Boss {
                            let boss_id = enemy_non_neutral[0];
                            let boss_units = s.generators[boss_id].units;
                            let boss_def = s.generators[boss_id].stats().def;
                            let boss_hp = ((boss_units as f32) * boss_def).ceil() as i32;
                            let close_total: i32 = s
                                .generators
                                .iter()
                                .filter(|g| g.faction == Faction::Blue && g.can_act() && s.path_distance(g.id, boss_id) < 280.0)
                                .map(|g| g.units)
                                .sum();
                            let all_blue: Vec<usize> = s
                                .generators
                                .iter()
                                .filter(|g| g.faction == Faction::Blue && g.can_act() && g.units >= 12)
                                .map(|g| g.id)
                                .collect();
                            if close_total >= boss_hp + 180 {
                                s.send_from_sources(&all_blue, boss_id, 1.0);
                            } else {
                                // Feed full Spawners forward to the closest non-Boss staging Fort/Lab near Boss
                                let stage_id = s
                                    .generators
                                    .iter()
                                    .filter(|g| g.faction == Faction::Blue && g.can_act() && matches!(g.kind, GeneratorKind::Lab | GeneratorKind::Fort))
                                    .min_by_key(|g| s.path_distance(g.id, boss_id) as i32)
                                    .map(|g| g.id);
                                if let Some(sid_dst) = stage_id {
                                    for g in &s.generators {
                                        if g.faction == Faction::Blue && g.can_act() && g.id != sid_dst && g.kind == GeneratorKind::Barracks && g.units >= g.stats().cap - 6 {
                                            let src = g.id;
                                            let _ = src;
                                        }
                                    }
                                    let feeders: Vec<usize> = s
                                        .generators
                                        .iter()
                                        .filter(|g| g.faction == Faction::Blue && g.can_act() && g.id != sid_dst && g.kind == GeneratorKind::Barracks && g.units >= g.stats().cap - 6)
                                        .map(|g| g.id)
                                        .collect();
                                    if !feeders.is_empty() {
                                        s.send_from_sources(&feeders, sid_dst, 0.5);
                                    }
                                }
                            }
                            s.step(0.05);
                            if s.outcome != MatchOutcome::Playing {
                                break;
                            }
                            continue;
                        }

                        // Single-source safe neutral grab
                        let mut sent = false;
                        let blue_srcs: Vec<usize> = s
                            .generators
                            .iter()
                            .filter(|g| g.faction == Faction::Blue && g.can_act() && g.units >= 8 && g.kind != GeneratorKind::Lab)
                            .map(|g| g.id)
                            .collect();
                        if !blue_srcs.is_empty() {
                            let mut best: Option<(usize, usize, f32)> = None;
                            for &sid in &blue_srcs {
                                let src = &s.generators[sid];
                                let half = src.units / 2;
                                for dst in &s.generators {
                                    if dst.faction == Faction::Blue {
                                        continue;
                                    }
                                    // Avoid feeding Labs or Boss early before overwhelming
                                    if dst.kind == GeneratorKind::Boss && enemy_non_neutral.len() > 1 {
                                        continue;
                                    }
                                    let need = ((dst.units as f32) * s.effective_stats(dst).def).ceil() as i32 + 1;
                                    let fort_guard = dst.faction != Faction::Neutral
                                        && s.generators.iter().any(|f| {
                                            f.faction != Faction::Blue
                                                && f.faction != Faction::Neutral
                                                && f.kind == GeneratorKind::Fort
                                                && !f.frozen
                                                && (f.x - dst.x).hypot(f.y - dst.y) <= FORT_RANGE + 30.0
                                        });
                                    let chip_fort = dst.kind == GeneratorKind::Fort && enemy_non_neutral.len() == 1 && src.units >= src.stats().cap - 6 && half >= 12;
                                    if (half >= need + if fort_guard { 16 } else { 0 }) || chip_fort {
                                        let d = s.path_distance(sid, dst.id).max(30.0);
                                        let neu_w = if dst.faction == Faction::Neutral { 1.8 } else { 1.0 };
                                        let prod_w = if dst.kind == GeneratorKind::Barracks { 1.4 } else { 1.0 };
                                        let sc = 1000.0 * neu_w * prod_w / (d * (need.max(1) as f32));
                                        if best.map_or(true, |b| sc > b.2) {
                                            best = Some((sid, dst.id, sc));
                                        }
                                    }
                                }
                            }
                            if let Some((sid, tid, _)) = best {
                                s.send_units(sid, tid, 0.5);
                                sent = true;
                            }
                            // Multi-source / double-click strike when single 50% isn't enough (e.g. L2, L3, L5, L10, Boss!)
                            if !sent && s.packets.iter().filter(|p| p.faction == Faction::Blue).count() == 0 {
                                let total_half: i32 = blue_srcs.iter().map(|&id| s.generators[id].units / 2).sum();
                                if let Some(tid) = s
                                    .generators
                                    .iter()
                                    .filter(|g| g.faction != Faction::Blue)
                                    .min_by_key(|g| (if g.kind == GeneratorKind::Boss && enemy_non_neutral.len() > 1 { 1 } else { 0 }, (g.units as f32 * s.effective_stats(g).def) as i32))
                                    .map(|g| g.id)
                                {
                                    let dst = &s.generators[tid];
                                    let def_hp = ((dst.units as f32) * s.effective_stats(dst).def).ceil() as i32;
                                    let fort_guard = dst.faction != Faction::Neutral
                                        && s.generators.iter().any(|f| {
                                            f.faction != Faction::Blue
                                                && f.faction != Faction::Neutral
                                                && f.kind == GeneratorKind::Fort
                                                && !f.frozen
                                                && (f.x - dst.x).hypot(f.y - dst.y) <= FORT_RANGE + 30.0
                                        });
                                    let guard_pad = if fort_guard { 45 } else { 2 };
                                    let all_blue: Vec<usize> = s
                                        .generators
                                        .iter()
                                        .filter(|g| g.faction == Faction::Blue && g.can_act() && g.units >= 12)
                                        .map(|g| g.id)
                                        .collect();
                                    let all_sum: i32 = all_blue.iter().map(|&id| s.generators[id].units).sum();
                                    if total_half > def_hp + guard_pad {
                                        s.send_from_sources(&blue_srcs, tid, 0.5);
                                    } else if all_blue.len() >= 4 && dst.kind != GeneratorKind::Boss && all_sum > def_hp + 90 {
                                        s.send_from_sources(&all_blue, tid, 1.0);
                                    } else if let Some(&big_id) = blue_srcs.iter().max_by_key(|&&id| s.generators[id].units) {
                                        let big = &s.generators[big_id];
                                        if big.units >= big.stats().cap - 2 && big.units > def_hp + 3 {
                                            s.send_units(big_id, tid, 1.0);
                                        } else if blue_srcs.iter().all(|&id| s.generators[id].units >= s.generators[id].stats().cap - 2) && total_half >= 14 {
                                            s.send_from_sources(&blue_srcs, tid, 0.5);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                s.step(0.05);
                if s.outcome != MatchOutcome::Playing {
                    break;
                }
            }
            assert_eq!(
                s.outcome,
                MatchOutcome::Victory,
                "bot could not win level {} (time={:.1}s, blue_cnt={}, enemy_cnt={}, blue_units={}, enemy_units={})",
                num,
                s.time,
                s.generators.iter().filter(|g| g.faction == Faction::Blue).count(),
                s.generators.iter().filter(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral).count(),
                s.generators.iter().filter(|g| g.faction == Faction::Blue).map(|g| g.units).sum::<i32>(),
                s.generators.iter().filter(|g| g.faction != Faction::Blue && g.faction != Faction::Neutral).map(|g| g.units).sum::<i32>(),
            );
        }
    }

    #[test]
    fn production_and_overcap_decay() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.ai_enabled = false;
        s.load_campaign_level(10);
        // Find blue Spawner/Pod and test production + overcap decay
        let b_idx = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
        s.generators[b_idx].kind = GeneratorKind::Barracks;
        s.generators[b_idx].level = 1;
        s.generators[b_idx].units = 10;
        for _ in 0..52 {
            s.step(0.05);
        }
        assert!(s.generators[b_idx].units >= 12);

        s.generators[b_idx].units = 25;
        for _ in 0..32 {
            s.step(0.05);
        }
        assert_eq!(s.generators[b_idx].units, 24);
    }

    #[test]
    fn exact_jelly_go_packet_speed_and_scoring() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(1);
        let blue_idx = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
        let red_idx = s.generators.iter().position(|g| g.faction == Faction::Red).unwrap();
        s.generators[blue_idx].units = 60;
        assert!(s.send_units(blue_idx, red_idx, 0.5));
        assert_eq!(s.packets[0].speed, 50.0); // Exact Jelly Go Spawner speed!
        assert!(s.packets[0].radius() >= 18.0); // Big readable slime balls!

        let (score, stars) = s.calculate_score();
        assert!(score > 0);
        assert!(stars >= 1 && stars <= 3);
    }

    #[test]
    fn lab_weapons_freeze_infect_and_capture() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(14);
        s.ai_enabled = false;
        let b_idx = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
        let g_idx = s.generators.iter().position(|g| g.faction == Faction::Green).unwrap();
        s.generators[b_idx].kind = GeneratorKind::Lab;
        s.generators[b_idx].level = 2;
        s.generators[b_idx].units = 120;
        assert!(s.apply_lab_weapon(b_idx, LabWeapon::Freeze, g_idx));
        assert_eq!(s.generators[g_idx].faction, Faction::Neutral);
        assert!(s.generators[g_idx].frozen);

        assert!(s.apply_lab_weapon(b_idx, LabWeapon::Infect, g_idx));
        assert!(s.generators[g_idx].infected);

        assert!(s.apply_lab_weapon(b_idx, LabWeapon::Capture, g_idx));
        assert_eq!(s.generators[g_idx].faction, Faction::Blue);
    }

    #[test]
    fn upgrade_lock_on_l1_l2_l8_and_unlock_on_l10() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(1);
        let b1 = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
        assert!(s.radial_buttons_for(b1).is_empty());

        s.load_campaign_level(10);
        let b10 = s.generators.iter().position(|g| g.faction == Faction::Blue).unwrap();
        assert!(!s.radial_buttons_for(b10).is_empty());
    }

    #[test]
    fn bonus_orb_targets_neutral_and_waits_for_capture() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(14);
        assert!(s.tutorial.is_none());
        assert!(s.bonus_spawn_timer >= 30.0 && s.bonus_spawn_timer <= 60.0);

        // Trigger exact _-BZ() neutral selection
        assert!(s.spawn_bonus_orb());
        let orb = s.bonus_orb.as_ref().expect("bonus orb spawned");
        let tid = orb.target_id;
        assert_eq!(s.generators[tid].faction, Faction::Neutral);

        // Descend until landed — orb must stay hovering and NOT activate while target remains Neutral
        for _ in 0..300 {
            s.step(0.05);
            if s.bonus_orb.as_ref().map_or(false, |o| o.landed) {
                break;
            }
        }
        assert!(s.bonus_orb.as_ref().map_or(false, |o| o.landed));
        assert!(s.active_bonus_badges().is_empty());

        // Once captured by Blue, orb vanishes and grants faction-wide bonus + live inheritance
        let kind = s.bonus_orb.as_ref().unwrap().kind;
        s.apply_packet_arrival(tid, Faction::Blue, 80);
        s.step(0.05);
        assert!(s.bonus_orb.is_none());
        let badges = s.active_bonus_badges();
        assert_eq!(badges.len(), 1);
        assert_eq!(badges[0].0, Faction::Blue);
        assert_eq!(badges[0].1, kind);

        // Verify live inheritance on every Blue building
        let blue_g = s.generators.iter().find(|g| g.faction == Faction::Blue && g.kind == GeneratorKind::Barracks);
        if let Some(bg) = blue_g {
            let eff = s.effective_stats(bg);
            match kind {
                BonusKind::Speed => assert!(eff.speed > bg.stats().speed),
                BonusKind::Defense => assert!(eff.def > bg.stats().def),
                BonusKind::Production => assert!(eff.prod > bg.stats().prod),
            }
        }
    }

    #[test]
    fn ai_archetypes_and_colors_have_distinct_pacing() {
        let mut s = SimState::new(StageMode::InteractiveArena, VatTheme::EasyEmerald);
        s.load_campaign_level(74); // Multi-faction clash: Green (Defensive), Black (Balanced), Red (Tactical)
        let ticks: Vec<(Faction, f32)> = s.ais.iter().map(|a| (a.faction, a.tick_dt)).collect();
        assert_eq!(ticks.len(), 3);
        let t_red = ticks.iter().find(|t| t.0 == Faction::Red).unwrap().1;
        let t_green = ticks.iter().find(|t| t.0 == Faction::Green).unwrap().1;
        assert!(t_red < t_green, "Red Tactical should tick faster than Green Defensive");
        assert!(s.describe_faction_ai(Faction::Green).is_some());
    }
}
