use crate::levels::{LevelAi, LevelFaction, LevelKind};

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
/// How long a capture chain stays alive. Jelly Go rewards fast, greedy play; a window
/// slightly wider than one packet flight (~1 s at default speed) means a good player can
/// chain across the board, but a hesitant one cannot.
pub const COMBO_WINDOW: f32 = 2.5;

pub const SFX_LAUNCH: u32 = 1 << 0;
pub const SFX_CAPTURE: u32 = 1 << 1;
pub const SFX_UPGRADE: u32 = 1 << 2;
pub const SFX_BOLT: u32 = 1 << 3;
pub const SFX_WEAPON: u32 = 1 << 4;
pub const SFX_BONUS: u32 = 1 << 5;
pub const SFX_VICTORY: u32 = 1 << 6;
pub const SFX_DEFEAT: u32 = 1 << 7;
pub const SFX_SELECT: u32 = 1 << 8;
pub const SFX_FIGHT: u32 = 1 << 9;
pub const SFX_CANCEL: u32 = 1 << 10;
pub const SFX_FREEZE: u32 = 1 << 11;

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
            Faction::Orange => ([0xFF, 0xA6, 0x16], [0xFF, 0xDE, 0x70], [0xB8, 0x56, 0x04]),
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
    pub locked_rival: Option<Faction>,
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
                0 => Some("Labs hold special weapons! Click your blue Lab to brew Freeze (-25)."),
                1 => Some("Brewing Freeze! Sending is locked (click Cancel to abort) until READY."),
                _ => Some("Frozen forts turn Neutral and cannot shoot while frozen!"),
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
            GeneratorKind::Boss => 66.0,
            GeneratorKind::Fort => 31.0 + (self.level as f32) * 2.0,
            GeneratorKind::Barracks => 28.0 + (self.level as f32) * 2.2,
            GeneratorKind::Lab => 30.0 + (self.level as f32) * 2.5,
            GeneratorKind::House => 27.0,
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
    /// Crisp Jelly Go slime orb radius scaled smoothly by unit count (12..20 px, never alters speed)
    pub fn radius(&self) -> f32 {
        let scale = ((self.units as f32 / 110.0) + 1.0).clamp(1.0, 1.45);
        10.8 * scale + ((self.units as f32).clamp(1.0, 100.0).sqrt() * 0.34)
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
    CancelWeapon,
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

