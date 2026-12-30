use crate::tpp::{TppAirMode, TppScript};
use macroquad::prelude::*;
use std::cmp::Ordering;
use std::sync::Arc;

pub const MAX_TILE_RESOURCE: f32 = 100.0;
pub const BASE_CYCLE_DURATION: f32 = 35.0;
pub const WORKER_COST: f32 = 25.0;
pub const SOLDIER_COST: f32 = 45.0;
pub const PLANE_COST: f32 = 75.0;
pub const PLANE_CAPACITY: usize = 3;
pub const WALL_COST: f32 = 15.0;
pub const DOOR_COST: f32 = 20.0;
pub const TURRET_COST: f32 = 55.0;
pub const REACTOR_COST: f32 = 65.0;
pub const HOUSE_COST: f32 = 20.0;
pub const WALL_HP: f32 = 260.0;
pub const DOOR_HP: f32 = 200.0;
pub const TURRET_HP: f32 = 180.0;
pub const REACTOR_HP: f32 = 220.0;
pub const HOUSE_HP: f32 = 150.0;
pub const HOUSE_INCOME_PER_SEC: f32 = 1.5;
pub const REACTOR_POWER: usize = 2;
pub const TURRET_POWER_COST: usize = 1;
pub const TURRET_RANGE: f32 = 5.2;
pub const TURRET_DAMAGE: f32 = 18.0;
pub const TURRET_FIRE_COOLDOWN: f32 = 0.85;
pub const PLANE_LOW_HP_RATIO: f32 = 0.30;
pub const PLANE_SAFE_HP_RATIO: f32 = 0.75;
pub const PLANE_REPAIR_DURATION: f32 = 8.0;
pub const PLANE_REPAIR_RATE: f32 = 0.10;
pub const PLANE_RESERVE_RADIUS: f32 = 4.0;
pub const MINING_DANGER_RADIUS: f32 = 7.0;
pub const MINING_DANGER_DURATION: f32 = 18.0;
pub const FIXED_SIM_DT: f32 = 1.0 / 60.0;
pub const SIDEBAR_WIDTH: f32 = 330.0;

pub fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    if max_chars <= 3 {
        return s.chars().take(max_chars).collect();
    }
    let mut out: String = s.chars().take(max_chars - 3).collect();
    out.push_str("...");
    out
}

pub fn quota_for_map(map_size: usize) -> (f32, f32) {
    match map_size {
        28 => (120.0, 80.0),
        38 => (155.0, 105.0),
        48 => (195.0, 135.0),
        60 => (240.0, 170.0),
        _ => {
            let s = map_size as f32;
            ((s * 3.8 + 14.0).round(), (s * 2.8).round())
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppScreen {
    Menu,
    Simulation,
    Benchmark,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnitKind {
    Worker,
    Soldier,
    Plane,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorkerState {
    Seeking,
    Mining(usize, usize),
    Returning,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlaneMission {
    Assault,
    Mining,
    Pickup,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PlaneState {
    Idle,
    Loading {
        mission: PlaneMission,
        target_x: f32,
        target_y: f32,
        wait_timer: f32,
    },
    InTransit {
        mission: PlaneMission,
        target_x: f32,
        target_y: f32,
    },
    Returning,
}

#[derive(Clone, Copy, Debug)]
pub struct CargoUnit {
    pub kind: UnitKind,
    pub hp: f32,
    pub max_hp: f32,
    pub carrying: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AiPersonality {
    Balanced,
    Aggressive,
    Economic,
    TributeHunter,
}

impl AiPersonality {
    pub fn label(&self) -> &'static str {
        match self {
            AiPersonality::Balanced => "Balanced",
            AiPersonality::Aggressive => "Aggressive",
            AiPersonality::Economic => "Economic",
            AiPersonality::TributeHunter => "Tribute Hunter",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RewardKind {
    HyperDrills,
    AegisArmor,
    PlasmaRifles,
    OrbitalDrop,
    TerraEnricher,
    IonThrusters,
}

impl RewardKind {
    pub fn name(&self) -> &'static str {
        match self {
            RewardKind::HyperDrills => "Hyper Drills",
            RewardKind::AegisArmor => "Aegis Armor",
            RewardKind::PlasmaRifles => "Plasma Rifles",
            RewardKind::OrbitalDrop => "Orbital Drop",
            RewardKind::TerraEnricher => "Terra-Enricher",
            RewardKind::IonThrusters => "Ion Thrusters",
        }
    }

    pub fn short_tag(&self) -> &'static str {
        match self {
            RewardKind::HyperDrills => "DRL",
            RewardKind::AegisArmor => "ARM",
            RewardKind::PlasmaRifles => "PLS",
            RewardKind::OrbitalDrop => "DRP",
            RewardKind::TerraEnricher => "TER",
            RewardKind::IonThrusters => "THR",
        }
    }

    pub fn all() -> [RewardKind; 6] {
        [
            RewardKind::HyperDrills,
            RewardKind::AegisArmor,
            RewardKind::PlasmaRifles,
            RewardKind::OrbitalDrop,
            RewardKind::TerraEnricher,
            RewardKind::IonThrusters,
        ]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuildingKind {
    Wall,
    Door,
    Turret,
    Reactor,
    House,
}

impl BuildingKind {
    pub fn name(&self) -> &'static str {
        match self {
            BuildingKind::Wall => "Wall",
            BuildingKind::Door => "Door",
            BuildingKind::Turret => "Turret",
            BuildingKind::Reactor => "Reactor",
            BuildingKind::House => "House",
        }
    }

    pub fn max_hp(&self) -> f32 {
        match self {
            BuildingKind::Wall => WALL_HP,
            BuildingKind::Door => DOOR_HP,
            BuildingKind::Turret => TURRET_HP,
            BuildingKind::Reactor => REACTOR_HP,
            BuildingKind::House => HOUSE_HP,
        }
    }

    pub fn cost(&self) -> f32 {
        match self {
            BuildingKind::Wall => WALL_COST,
            BuildingKind::Door => DOOR_COST,
            BuildingKind::Turret => TURRET_COST,
            BuildingKind::Reactor => REACTOR_COST,
            BuildingKind::House => HOUSE_COST,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TileOccupant {
    Empty,
    Building { owner: usize, kind: BuildingKind },
}

#[derive(Clone, Debug)]
pub struct Building {
    pub owner: usize,
    pub kind: BuildingKind,
    pub tile: (usize, usize),
    pub alive: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub attack_cooldown: f32,
    pub powered: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DecisionCategory {
    Production,
    Build,
    Tribute,
    Combat,
    Mining,
    Transport,
}

impl DecisionCategory {
    pub fn tag(&self) -> &'static str {
        match self {
            DecisionCategory::Production => "PROD",
            DecisionCategory::Build => "BLD",
            DecisionCategory::Tribute => "TRIB",
            DecisionCategory::Combat => "CMBT",
            DecisionCategory::Mining => "MINE",
            DecisionCategory::Transport => "AIR",
        }
    }

    pub fn color(&self) -> Color {
        match self {
            DecisionCategory::Production => Color::from_rgba(125, 200, 255, 255),
            DecisionCategory::Build => Color::from_rgba(165, 225, 255, 255),
            DecisionCategory::Tribute => GOLD,
            DecisionCategory::Combat => Color::from_rgba(255, 120, 110, 255),
            DecisionCategory::Mining => Color::from_rgba(120, 235, 155, 255),
            DecisionCategory::Transport => Color::from_rgba(205, 150, 255, 255),
        }
    }

    pub fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "PROD" => Some(DecisionCategory::Production),
            "BLD" => Some(DecisionCategory::Build),
            "TRIB" => Some(DecisionCategory::Tribute),
            "CMBT" => Some(DecisionCategory::Combat),
            "MINE" => Some(DecisionCategory::Mining),
            "AIR" => Some(DecisionCategory::Transport),
            _ => None,
        }
    }

    pub fn all() -> [DecisionCategory; 6] {
        [
            DecisionCategory::Production,
            DecisionCategory::Build,
            DecisionCategory::Tribute,
            DecisionCategory::Combat,
            DecisionCategory::Mining,
            DecisionCategory::Transport,
        ]
    }
}

pub struct AiDecisionEntry {
    pub cycle: u32,
    pub time_in_sim: f32,
    pub player_id: usize,
    pub player_name: String,
    pub player_color: Color,
    pub category: DecisionCategory,
    pub message: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SidebarAction {
    None,
    Menu,
    Restart,
    ToggleMute,
    VolumeDown,
    VolumeUp,
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct AStarNode {
    pub f_score: i32,
    pub g_score: i32,
    pub pos: usize,
}

impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f_score
            .cmp(&self.f_score)
            .then_with(|| self.pos.cmp(&other.pos))
    }
}

impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FactionProfile {
    pub name: &'static str,
    pub short_name: &'static str,
    pub archetype: &'static str,
    pub color: Color,
    pub personality: AiPersonality,
    pub target_workers: usize,
    pub target_planes: usize,
    pub target_turrets: usize,
    pub max_walls: usize,
    pub door_wall_ratio: usize,
    pub bonus_threshold_extra: f32,
    pub reserve_early_factor: f32,
    pub reserve_urgent_factor: f32,
    pub fort_early_soldiers: usize,
    pub assault_min_soldiers: usize,
    pub max_soldiers_early: usize,
    pub wall_enemy_bias: f32,
    pub turret_dist_target: f32,
    pub wave_freq: f32,
}

pub fn faction_profile(idx: usize) -> FactionProfile {
    let i = idx % 8;
    match i {
        0 => FactionProfile {
            name: "Crimson AI",
            short_name: "Crimson",
            archetype: "Warlord",
            color: Color::from_rgba(235, 77, 75, 255),
            personality: AiPersonality::Aggressive,
            target_workers: 6,
            target_planes: 2,
            target_turrets: 3,
            max_walls: 12,
            door_wall_ratio: 4,
            bonus_threshold_extra: 15.0,
            reserve_early_factor: 0.50,
            reserve_urgent_factor: 1.05,
            fort_early_soldiers: 2,
            assault_min_soldiers: 4,
            max_soldiers_early: 7,
            wall_enemy_bias: 3.4,
            turret_dist_target: 3.6,
            wave_freq: 3.0,
        },
        1 => FactionProfile {
            name: "Cobalt AI",
            short_name: "Cobalt",
            archetype: "Architect",
            color: Color::from_rgba(52, 152, 219, 255),
            personality: AiPersonality::Balanced,
            target_workers: 6,
            target_planes: 2,
            target_turrets: 3,
            max_walls: 15,
            door_wall_ratio: 4,
            bonus_threshold_extra: 15.0,
            reserve_early_factor: 0.48,
            reserve_urgent_factor: 1.05,
            fort_early_soldiers: 2,
            assault_min_soldiers: 5,
            max_soldiers_early: 7,
            wall_enemy_bias: 1.8,
            turret_dist_target: 3.0,
            wave_freq: 4.0,
        },
        2 => FactionProfile {
            name: "Emerald AI",
            short_name: "Emerald",
            archetype: "Harvester",
            color: Color::from_rgba(46, 204, 113, 255),
            personality: AiPersonality::Economic,
            target_workers: 7,
            target_planes: 1,
            target_turrets: 1,
            max_walls: 12,
            door_wall_ratio: 3,
            bonus_threshold_extra: 10.0,
            reserve_early_factor: 0.35,
            reserve_urgent_factor: 1.05,
            fort_early_soldiers: 2,
            assault_min_soldiers: 6,
            max_soldiers_early: 4,
            wall_enemy_bias: 1.2,
            turret_dist_target: 2.8,
            wave_freq: 2.0,
        },
        3 => FactionProfile {
            name: "Solar AI",
            short_name: "Solar",
            archetype: "Inquisitor",
            color: Color::from_rgba(241, 196, 15, 255),
            personality: AiPersonality::TributeHunter,
            target_workers: 6,
            target_planes: 1,
            target_turrets: 2,
            max_walls: 12,
            door_wall_ratio: 4,
            bonus_threshold_extra: 0.0,
            reserve_early_factor: 0.52,
            reserve_urgent_factor: 1.05,
            fort_early_soldiers: 2,
            assault_min_soldiers: 6,
            max_soldiers_early: 6,
            wall_enemy_bias: 1.5,
            turret_dist_target: 2.7,
            wave_freq: 5.0,
        },
        4 => FactionProfile {
            name: "Amethyst AI",
            short_name: "Amethyst",
            archetype: "Skywright",
            color: Color::from_rgba(155, 89, 182, 255),
            personality: AiPersonality::Aggressive,
            target_workers: 7,
            target_planes: 3,
            target_turrets: 2,
            max_walls: 10,
            door_wall_ratio: 3,
            bonus_threshold_extra: 25.0,
            reserve_early_factor: 0.48,
            reserve_urgent_factor: 1.05,
            fort_early_soldiers: 2,
            assault_min_soldiers: 4,
            max_soldiers_early: 7,
            wall_enemy_bias: 2.2,
            turret_dist_target: 3.1,
            wave_freq: 3.0,
        },
        5 => FactionProfile {
            name: "Ember AI",
            short_name: "Ember",
            archetype: "Pyromancer",
            color: Color::from_rgba(230, 126, 34, 255),
            personality: AiPersonality::Aggressive,
            target_workers: 6,
            target_planes: 2,
            target_turrets: 3,
            max_walls: 8,
            door_wall_ratio: 3,
            bonus_threshold_extra: 15.0,
            reserve_early_factor: 0.45,
            reserve_urgent_factor: 1.05,
            fort_early_soldiers: 3,
            assault_min_soldiers: 3,
            max_soldiers_early: 8,
            wall_enemy_bias: 4.0,
            turret_dist_target: 3.9,
            wave_freq: 2.0,
        },
        6 => FactionProfile {
            name: "Teal AI",
            short_name: "Teal",
            archetype: "Sentinel",
            color: Color::from_rgba(26, 188, 156, 255),
            personality: AiPersonality::Economic,
            target_workers: 6,
            target_planes: 1,
            target_turrets: 3,
            max_walls: 18,
            door_wall_ratio: 5,
            bonus_threshold_extra: 25.0,
            reserve_early_factor: 0.45,
            reserve_urgent_factor: 1.05,
            fort_early_soldiers: 2,
            assault_min_soldiers: 7,
            max_soldiers_early: 6,
            wall_enemy_bias: 0.8,
            turret_dist_target: 2.6,
            wave_freq: 4.0,
        },
        _ => FactionProfile {
            name: "Nova AI",
            short_name: "Nova",
            archetype: "Vanguard",
            color: Color::from_rgba(253, 121, 168, 255),
            personality: AiPersonality::Balanced,
            target_workers: 6,
            target_planes: 2,
            target_turrets: 3,
            max_walls: 12,
            door_wall_ratio: 4,
            bonus_threshold_extra: 10.0,
            reserve_early_factor: 0.45,
            reserve_urgent_factor: 1.05,
            fort_early_soldiers: 2,
            assault_min_soldiers: 6,
            max_soldiers_early: 5,
            wall_enemy_bias: 2.6,
            turret_dist_target: 3.3,
            wave_freq: 3.0,
        },
    }
}

pub struct Player {
    pub id: usize,
    pub faction_id: usize,
    pub profile: FactionProfile,
    pub name: String,
    pub color: Color,
    pub personality: AiPersonality,
    pub alive: bool,
    pub eliminated_reason: String,
    pub base_tile: (usize, usize),
    pub base_hp: f32,
    pub base_max_hp: f32,
    pub base_damage_timer: f32,
    pub resources: f32,
    pub total_mined: f32,
    pub total_tribute_sent: f32,
    pub build_cooldown: f32,
    pub fort_cooldown: f32,
    pub emergency_worker_cooldown: f32,
    pub plane_rebuild_cooldown: f32,
    pub urgent_logged_cycle: u32,
    pub last_base_hp_alert: u8,
    pub rewards: Vec<RewardKind>,
    pub mining_mult: f32,
    pub carry_mult: f32,
    pub hp_mult: f32,
    pub dmg_mult: f32,
    pub speed_mult: f32,
    pub power_produced: usize,
    pub power_used: usize,
    pub house_income_rate: f32,
    pub mining_danger_zones: Vec<(f32, f32, f32)>,
    pub custom_script: Option<Arc<TppScript>>,
    pub custom_air_mode: TppAirMode,
    pub custom_bonus_override: Option<f32>,
}

impl Player {
    pub fn short_name(&self) -> &str {
        if let Some(ref script) = self.custom_script {
            &script.name
        } else {
            self.profile.short_name
        }
    }
}

pub struct Unit {
    pub owner: usize,
    pub kind: UnitKind,
    pub alive: bool,
    pub x: f32,
    pub y: f32,
    pub heading: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub carrying: f32,
    pub worker_state: WorkerState,
    pub plane_state: PlaneState,
    pub plane_retreating: bool,
    pub plane_repair_timer: f32,
    pub cargo: Vec<CargoUnit>,
    pub path: Vec<(usize, usize)>,
    pub repath_timer: f32,
    pub attack_cooldown: f32,
    pub decision_cooldown: f32,
    pub last_target_tag: u8,
}

pub enum VisualEffect {
    Laser {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: Color,
        ttl: f32,
        max_ttl: f32,
    },
    Ring {
        x: f32,
        y: f32,
        max_radius: f32,
        color: Color,
        ttl: f32,
        max_ttl: f32,
    },
}

pub enum SimAction {
    DamageUnit { target_idx: usize, dmg: f32 },
    DamageBase {
        player_idx: usize,
        attacker_idx: usize,
        dmg: f32,
    },
    DamageBuilding {
        building_idx: usize,
        attacker_idx: usize,
        dmg: f32,
    },
    Deposit { player_idx: usize, amount: f32 },
    SpawnLaser {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: Color,
        is_turret: bool,
    },
    BoardUnit { plane_idx: usize, passenger_idx: usize },
    UnloadPlane {
        plane_idx: usize,
        tx: f32,
        ty: f32,
        mission: PlaneMission,
    },
    LogDecision {
        player_idx: usize,
        category: DecisionCategory,
        message: String,
    },
    MarkDangerZone {
        player_idx: usize,
        x: f32,
        y: f32,
    },
}

pub struct GameConfig {
    pub seed_input: String,
    pub map_size: usize,
    pub selected_factions: Vec<usize>,
    pub available_tpp: Vec<Arc<TppScript>>,
    pub selected_tpp: Vec<String>,
    pub tpp_scroll: usize,
    pub tpp_scrollbar_drag: bool,
    pub tpp_status: String,
}

impl GameConfig {
    pub fn total_selected(&self) -> usize {
        self.selected_factions.len()
            + self
                .selected_tpp
                .iter()
                .filter(|name| self.available_tpp.iter().any(|s| &s.name == *name))
                .count()
    }

    pub fn build_roster(&self) -> Vec<(usize, Option<Arc<TppScript>>)> {
        let mut out: Vec<(usize, Option<Arc<TppScript>>)> = self
            .selected_factions
            .iter()
            .copied()
            .map(|fid| (fid, None))
            .collect();
        for name in &self.selected_tpp {
            if out.len() >= 8 {
                break;
            }
            if let Some(script) = self.available_tpp.iter().find(|s| &s.name == name) {
                out.push((0, Some(Arc::clone(script))));
            }
        }
        out
    }
}

pub fn player_palette(idx: usize) -> Color {
    faction_profile(idx).color
}

#[allow(dead_code)]
pub fn faction_name(idx: usize) -> &'static str {
    faction_profile(idx).name
}

pub fn faction_short_name(idx: usize) -> &'static str {
    faction_profile(idx).short_name
}
