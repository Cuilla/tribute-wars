use crate::audio::SfxKind;
use crate::grid::Grid;
use crate::log_window::LogWindowHandle;
use crate::rng::SeededRng;
use crate::tpp::{TppAirMode, TppContext, TppScript};
use crate::types::*;
use macroquad::miniquad::window::clipboard_set;
use macroquad::prelude::*;
use std::collections::VecDeque;
use std::sync::Arc;

pub struct GameState {
    pub seed: u64,
    pub initial_roster: Vec<(usize, Option<Arc<TppScript>>)>,
    pub rng: SeededRng,
    pub grid: Grid,
    pub players: Vec<Player>,
    pub units: Vec<Unit>,
    pub buildings: Vec<Building>,
    pub effects: Vec<VisualEffect>,
    pub logs: VecDeque<(String, Color)>,
    pub event_scroll: usize,
    pub event_scrollbar_drag: bool,
    pub event_copy_timer: f32,
    pub sfx_queue: Vec<SfxKind>,
    pub emit_sfx: bool,
    pub log_window: LogWindowHandle,
    pub sim_time: f32,
    pub last_combat_time: f32,
    pub sim_accumulator: f32,
    pub cycle_number: u32,
    pub cycle_timer: f32,
    pub cycle_duration: f32,
    pub cycle_quota: f32,
    pub cycle_quota_step: f32,
    pub sim_speed: f32,
    pub paused: bool,
    pub winner: Option<String>,
    pub winner_announced: bool,
    pub cam_x: f32,
    pub cam_y: f32,
    pub tile_px: f32,
    pub dragging: bool,
    pub last_mouse: (f32, f32),
}

impl GameState {
    #[allow(dead_code)]
    pub fn new(seed: u64, map_size: usize, num_players: usize) -> Self {
        let factions: Vec<usize> = (0..num_players.min(8)).collect();
        Self::new_with_factions(seed, map_size, &factions)
    }

    #[allow(dead_code)]
    pub fn new_with_factions(seed: u64, map_size: usize, selected_factions: &[usize]) -> Self {
        let entries: Vec<(usize, Option<Arc<TppScript>>)> = selected_factions
            .iter()
            .copied()
            .map(|fid| (fid, None))
            .collect();
        Self::new_with_roster(seed, map_size, &entries)
    }

    pub fn new_with_roster(
        seed: u64,
        map_size: usize,
        entries: &[(usize, Option<Arc<TppScript>>)],
    ) -> Self {
        let roster: Vec<(usize, Option<Arc<TppScript>>)> = if entries.is_empty() {
            vec![(0, None), (1, None)]
        } else {
            entries.iter().take(8).cloned().collect()
        };
        Self::new_internal(seed, map_size, &roster, LogWindowHandle::new(), false)
    }

    pub fn new_for_benchmark(
        seed: u64,
        map_size: usize,
        entries: &[(usize, Option<Arc<TppScript>>)],
    ) -> Self {
        Self::new_internal(seed, map_size, entries, LogWindowHandle::detached(), true)
    }

    pub fn step_headless(&mut self, dt: f32) {
        self.step_simulation(dt);
    }

    fn new_internal(
        seed: u64,
        map_size: usize,
        entries: &[(usize, Option<Arc<TppScript>>)],
        mut log_window: LogWindowHandle,
        headless: bool,
    ) -> Self {
        let selected_factions_vec: Vec<usize> = entries.iter().map(|(fid, _)| *fid).collect();
        let selected_factions = selected_factions_vec.as_slice();
        let num_players = entries.len();
        let mut rng = SeededRng::new(seed);
        let mut grid = Grid::new(map_size, map_size, seed);

        let cx = map_size as f32 / 2.0;
        let cy = map_size as f32 / 2.0;
        let max_r = (map_size as f32 * 0.5 - 3.5).max(5.0);
        let radius = if map_size <= 32 {
            max_r
        } else {
            (map_size as f32 * 0.39).min(max_r)
        };
        let angle_jitter = if map_size <= 32 { 0.03 } else { 0.1 };
        let radial_span = if map_size <= 32 { 0.02 } else { 0.1 };
        let base_angle_offset = rng.next_f32() * std::f32::consts::TAU;

        let mut base_f: Vec<(f32, f32)> = Vec::with_capacity(num_players);
        for i in 0..num_players {
            let angle = base_angle_offset
                + (i as f32 / num_players as f32) * std::f32::consts::TAU
                + (rng.next_f32() - 0.5) * angle_jitter;
            let r = radius * (1.0 - radial_span * 0.5 + rng.next_f32() * radial_span);
            let bx = (cx + angle.cos() * r).clamp(3.0, (map_size - 4) as f32);
            let by = (cy + angle.sin() * r).clamp(3.0, (map_size - 4) as f32);
            base_f.push((bx, by));
        }

        let target_sep = if num_players > 1 {
            2.0 * radius * (std::f32::consts::PI / num_players as f32).sin() * 0.96
        } else {
            0.0
        };
        for _ in 0..8 {
            for i in 0..num_players {
                let mut fx = 0.0f32;
                let mut fy = 0.0f32;
                for j in 0..num_players {
                    if i == j {
                        continue;
                    }
                    let dx = base_f[i].0 - base_f[j].0;
                    let dy = base_f[i].1 - base_f[j].1;
                    let d = (dx * dx + dy * dy).sqrt().max(0.01);
                    if d < target_sep {
                        let push = (target_sep - d) * 0.35;
                        fx += (dx / d) * push;
                        fy += (dy / d) * push;
                    }
                }
                base_f[i].0 = (base_f[i].0 + fx).clamp(3.0, (map_size - 4) as f32);
                base_f[i].1 = (base_f[i].1 + fy).clamp(3.0, (map_size - 4) as f32);
            }
        }

        let mut base_positions = Vec::with_capacity(num_players);
        for (fx, fy) in base_f {
            let bx = fx.round().clamp(3.0, (map_size - 4) as f32) as usize;
            let by = fy.round().clamp(3.0, (map_size - 4) as f32) as usize;
            base_positions.push((bx, by));
            grid.clear_area(bx, by, 2, true);
        }

        grid.ensure_connectivity(&base_positions);

        let mut players = Vec::with_capacity(num_players);
        let mut units = Vec::new();

        for i in 0..num_players {
            let (faction_id, ref script_opt) = entries[i];
            let base_tile = base_positions[i];
            let (profile, name, color, custom_script) = if let Some(script) = script_opt {
                (
                    script.profile,
                    script.name.clone(),
                    script.color,
                    Some(Arc::clone(script)),
                )
            } else {
                let pr = faction_profile(faction_id);
                (pr, pr.name.to_string(), pr.color, None)
            };
            let p = Player {
                id: i,
                faction_id,
                profile,
                name,
                color,
                personality: profile.personality,
                alive: true,
                eliminated_reason: String::new(),
                base_tile,
                base_hp: 500.0,
                base_max_hp: 500.0,
                base_damage_timer: 0.0,
                resources: 35.0,
                total_mined: 0.0,
                total_tribute_sent: 0.0,
                build_cooldown: 1.0,
                fort_cooldown: 2.5,
                emergency_worker_cooldown: 0.0,
                plane_rebuild_cooldown: 0.0,
                urgent_logged_cycle: 0,
                last_base_hp_alert: 100,
                rewards: Vec::new(),
                mining_mult: 1.0,
                carry_mult: 1.0,
                hp_mult: 1.0,
                dmg_mult: 1.0,
                speed_mult: 1.0,
                power_produced: 0,
                power_used: 0,
                house_income_rate: 0.0,
                mining_danger_zones: Vec::new(),
                custom_script,
                custom_air_mode: TppAirMode::Auto,
                custom_bonus_override: None,
            };

            units.push(Self::make_unit(
                i,
                UnitKind::Worker,
                base_tile.0 as f32 + 0.5,
                base_tile.1 as f32 + 1.2,
                1.0,
            ));

            players.push(p);
        }

        let (initial_quota, quota_step) = quota_for_map(map_size);
        if !headless {
            let display_profiles: Vec<(String, Color)> = players
                .iter()
                .map(|p| (p.short_name().to_string(), p.color))
                .collect();
            log_window.reset(seed, map_size, selected_factions, &display_profiles);
        }

        let mut state = Self {
            seed,
            initial_roster: entries.to_vec(),
            rng,
            grid,
            players,
            units,
            buildings: Vec::new(),
            effects: Vec::new(),
            logs: VecDeque::new(),
            event_scroll: 0,
            event_scrollbar_drag: false,
            event_copy_timer: 0.0,
            sfx_queue: Vec::new(),
            emit_sfx: !headless,
            log_window,
            sim_time: 0.0,
            last_combat_time: 0.0,
            sim_accumulator: 0.0,
            cycle_number: 1,
            cycle_timer: BASE_CYCLE_DURATION,
            cycle_duration: BASE_CYCLE_DURATION,
            cycle_quota: initial_quota,
            cycle_quota_step: quota_step,
            sim_speed: 1.0,
            paused: false,
            winner: None,
            winner_announced: false,
            cam_x: 0.0,
            cam_y: 0.0,
            tile_px: 16.0,
            dragging: false,
            last_mouse: (0.0, 0.0),
        };
        if !headless {
            state.reset_camera();
        }
        if !headless {
            state.push_log(
                format!(
                    "Simulation started! Seed: {} | Map: {}x{} | {} AIs",
                    seed, map_size, map_size, num_players
                ),
                Color::from_rgba(180, 220, 255, 255),
            );
            for i in 0..num_players {
                let arch = state.players[i].profile.archetype;
                let pers = state.players[i].personality.label();
                state.push_decision(
                    i,
                    DecisionCategory::Production,
                    format!("Spawned with 1 Worker ({} / {})", arch, pers),
                );
            }
        }
        state
    }

    pub fn make_unit(owner: usize, kind: UnitKind, x: f32, y: f32, hp_mult: f32) -> Unit {
        let base_hp = match kind {
            UnitKind::Worker => 45.0,
            UnitKind::Soldier => 95.0,
            UnitKind::Plane => 120.0,
        };
        let max_hp = base_hp * hp_mult;
        Unit {
            owner,
            kind,
            alive: true,
            x,
            y,
            heading: 0.0,
            hp: max_hp,
            max_hp,
            carrying: 0.0,
            worker_state: WorkerState::Seeking,
            plane_state: PlaneState::Idle,
            plane_retreating: false,
            plane_repair_timer: 0.0,
            cargo: Vec::new(),
            path: Vec::new(),
            repath_timer: 0.0,
            attack_cooldown: 0.0,
            decision_cooldown: 0.0,
            last_target_tag: 0,
        }
    }

    pub fn count_units(&self) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
        let n = self.players.len();
        let mut workers = vec![0usize; n];
        let mut soldiers = vec![0usize; n];
        let mut planes = vec![0usize; n];

        for u in &self.units {
            if !u.alive {
                continue;
            }
            match u.kind {
                UnitKind::Worker => workers[u.owner] += 1,
                UnitKind::Soldier => soldiers[u.owner] += 1,
                UnitKind::Plane => {
                    planes[u.owner] += 1;
                    for c in &u.cargo {
                        match c.kind {
                            UnitKind::Worker => workers[u.owner] += 1,
                            UnitKind::Soldier => soldiers[u.owner] += 1,
                            UnitKind::Plane => {}
                        }
                    }
                }
            }
        }

        (workers, soldiers, planes)
    }

    pub fn reset_camera(&mut self) {
        let view_w = (screen_width() - SIDEBAR_WIDTH).max(200.0);
        let view_h = screen_height().max(200.0);
        let fit_px = ((view_w - 32.0) / self.grid.width as f32)
            .min((view_h - 32.0) / self.grid.height as f32)
            .clamp(6.0, 48.0);
        self.tile_px = fit_px;
        let map_w_px = self.grid.width as f32 * self.tile_px;
        let map_h_px = self.grid.height as f32 * self.tile_px;
        self.cam_x = (view_w - map_w_px) * 0.5;
        self.cam_y = (view_h - map_h_px) * 0.5;
    }

    pub fn queue_sfx(&mut self, kind: SfxKind) {
        if !self.emit_sfx {
            return;
        }
        if self.sfx_queue.len() < 64 && !self.sfx_queue.contains(&kind) {
            self.sfx_queue.push(kind);
        }
    }

    pub fn push_log(&mut self, msg: String, color: Color) {
        self.logs.push_front((msg, color));
        if self.event_scroll > 0 {
            self.event_scroll += 1;
        }
        while self.logs.len() > 50 {
            self.logs.pop_back();
        }
        if self.event_scroll >= self.logs.len() {
            self.event_scroll = self.logs.len().saturating_sub(1);
        }
    }

    pub fn copy_event_log(&mut self) {
        let mut text = String::new();
        for (msg, _) in self.logs.iter().rev() {
            text.push_str(msg);
            text.push_str("\r\n");
        }
        clipboard_set(&text);
        self.event_copy_timer = 1.6;
    }

    pub fn push_decision(&mut self, player_idx: usize, category: DecisionCategory, message: String) {
        if player_idx >= self.players.len() {
            return;
        }
        let entry = AiDecisionEntry {
            cycle: self.cycle_number,
            time_in_sim: self.sim_time,
            player_id: player_idx,
            player_name: self.players[player_idx].short_name().to_string(),
            player_color: self.players[player_idx].color,
            category,
            message,
        };
        self.log_window.append(&entry);
    }

    pub fn restart(&mut self) {
        let seed = self.seed;
        let map_size = self.grid.width;
        let roster = self.initial_roster.clone();
        let log_window = std::mem::replace(&mut self.log_window, LogWindowHandle::detached());
        *self = Self::new_internal(seed, map_size, &roster, log_window, false);
    }

    pub fn update(&mut self, real_dt: f32) {
        self.event_copy_timer = (self.event_copy_timer - real_dt).max(0.0);
        self.handle_camera_input(real_dt);
        self.advance_simulation(real_dt);
    }

    pub fn advance_simulation(&mut self, real_dt: f32) {
        if self.paused {
            self.update_effects(real_dt);
            return;
        }

        self.sim_accumulator += real_dt * self.sim_speed;
        let max_steps = 24usize;
        let mut steps = 0usize;
        while self.sim_accumulator >= FIXED_SIM_DT && steps < max_steps {
            self.step_simulation(FIXED_SIM_DT);
            self.sim_accumulator -= FIXED_SIM_DT;
            steps += 1;
        }
        if steps >= max_steps {
            self.sim_accumulator = self.sim_accumulator.min(FIXED_SIM_DT);
        }
    }

    fn handle_camera_input(&mut self, dt: f32) {
        let pan_speed = 420.0 * dt;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            self.cam_y += pan_speed;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            self.cam_y -= pan_speed;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            self.cam_x += pan_speed;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            self.cam_x -= pan_speed;
        }
        if is_key_pressed(KeyCode::R) {
            self.reset_camera();
            self.queue_sfx(SfxKind::UiClick);
        }
        if is_key_pressed(KeyCode::Space) {
            self.paused = !self.paused;
            self.queue_sfx(SfxKind::UiClick);
        }
        if is_key_pressed(KeyCode::L) {
            self.log_window.toggle();
            self.queue_sfx(SfxKind::UiClick);
        }

        let (mx, my) = mouse_position();
        let view_w = screen_width() - SIDEBAR_WIDTH;

        if mx < view_w {
            let (_, wy) = mouse_wheel();
            if wy.abs() > 0.01 {
                let zoom_factor = if wy > 0.0 { 1.12 } else { 0.89 };
                let old_px = self.tile_px;
                let new_px = (old_px * zoom_factor).clamp(5.0, 64.0);
                let world_x = (mx - self.cam_x) / old_px;
                let world_y = (my - self.cam_y) / old_px;
                self.tile_px = new_px;
                self.cam_x = mx - world_x * new_px;
                self.cam_y = my - world_y * new_px;
            }

            if is_mouse_button_pressed(MouseButton::Right)
                || is_mouse_button_pressed(MouseButton::Middle)
            {
                self.dragging = true;
                self.last_mouse = (mx, my);
            }
        }

        if is_mouse_button_down(MouseButton::Right) || is_mouse_button_down(MouseButton::Middle) {
            if self.dragging {
                self.cam_x += mx - self.last_mouse.0;
                self.cam_y += my - self.last_mouse.1;
                self.last_mouse = (mx, my);
            }
        } else {
            self.dragging = false;
        }
    }

    fn update_effects(&mut self, dt: f32) {
        for eff in &mut self.effects {
            match eff {
                VisualEffect::Laser { ttl, .. } => *ttl -= dt,
                VisualEffect::Ring { ttl, .. } => *ttl -= dt,
            }
        }
        self.effects.retain(|e| match e {
            VisualEffect::Laser { ttl, .. } => *ttl > 0.0,
            VisualEffect::Ring { ttl, .. } => *ttl > 0.0,
        });
    }

    fn step_simulation(&mut self, dt: f32) {
        self.sim_time += dt;
        self.update_effects(dt);

        let prev_timer = self.cycle_timer;
        self.cycle_timer -= dt;
        if self.cycle_timer <= 0.0 {
            self.resolve_cycle();
        } else if self.cycle_timer <= 5.0
            && (prev_timer.ceil() as i32) != (self.cycle_timer.ceil() as i32)
        {
            self.queue_sfx(SfxKind::CycleTick);
        }

        self.update_ai_production(dt);

        let mut actions = Vec::new();
        self.update_power_and_turrets(dt, &mut actions);
        let unit_count = self.units.len();

        for i in 0..unit_count {
            if !self.units[i].alive {
                continue;
            }
            let owner = self.units[i].owner;
            if !self.players[owner].alive {
                self.units[i].alive = false;
                continue;
            }

            match self.units[i].kind {
                UnitKind::Worker => self.update_worker(i, dt, &mut actions),
                UnitKind::Soldier => self.update_soldier(i, dt, &mut actions),
                UnitKind::Plane => self.update_plane(i, dt, &mut actions),
            }
        }

        for act in actions {
            match act {
                SimAction::Deposit { player_idx, amount } => {
                    if self.players[player_idx].alive {
                        self.players[player_idx].resources += amount;
                        self.players[player_idx].total_mined += amount;
                        self.players[player_idx].emergency_worker_cooldown = 0.0;
                        self.queue_sfx(SfxKind::MiningDeliver);
                    }
                }
                SimAction::SpawnLaser {
                    x1,
                    y1,
                    x2,
                    y2,
                    color,
                    is_turret,
                } => {
                    self.queue_sfx(if is_turret {
                        SfxKind::TurretFire
                    } else {
                        SfxKind::Laser
                    });
                    self.effects.push(VisualEffect::Laser {
                        x1,
                        y1,
                        x2,
                        y2,
                        color,
                        ttl: 0.14,
                        max_ttl: 0.14,
                    });
                }
                SimAction::DamageUnit { target_idx, dmg } => {
                    if target_idx < self.units.len() && self.units[target_idx].alive {
                        self.last_combat_time = self.sim_time;
                        self.units[target_idx].hp -= dmg;
                        if self.units[target_idx].hp <= 0.0 {
                            let is_plane = self.units[target_idx].kind == UnitKind::Plane;
                            let ux = self.units[target_idx].x;
                            let uy = self.units[target_idx].y;
                            let owner = self.units[target_idx].owner;
                            let col = self.players[owner].color;
                            let cargo = std::mem::take(&mut self.units[target_idx].cargo);
                            self.units[target_idx].alive = false;
                            self.queue_sfx(if is_plane {
                                SfxKind::PlaneLost
                            } else {
                                SfxKind::Explosion
                            });

                            self.effects.push(VisualEffect::Ring {
                                x: ux,
                                y: uy,
                                max_radius: if is_plane { 2.0 } else { 1.1 },
                                color: col,
                                ttl: if is_plane { 0.55 } else { 0.35 },
                                max_ttl: if is_plane { 0.55 } else { 0.35 },
                            });

                            if is_plane {
                                self.players[owner].plane_rebuild_cooldown = 18.0;
                                let mut ejected = 0usize;
                                let mut lost = 0usize;
                                for c in cargo {
                                    let ox = (self.rng.next_f32() - 0.5) * 1.4;
                                    let oy = (self.rng.next_f32() - 0.5) * 1.4;
                                    if let Some((px, py)) = self
                                        .grid
                                        .find_nearest_passable_for(ux + ox, uy + oy, 2, owner)
                                        .or_else(|| {
                                            self.grid.find_nearest_passable(ux + ox, uy + oy, 2)
                                        })
                                    {
                                        let mut u = Self::make_unit(
                                            owner,
                                            c.kind,
                                            px as f32 + 0.5,
                                            py as f32 + 0.5,
                                            1.0,
                                        );
                                        u.max_hp = c.max_hp;
                                        u.hp = (c.hp * 0.6).max(10.0).min(c.max_hp);
                                        u.carrying = c.carrying;
                                        if c.kind == UnitKind::Worker && c.carrying > 1.0 {
                                            u.worker_state = WorkerState::Returning;
                                        }
                                        self.units.push(u);
                                        ejected += 1;
                                    } else {
                                        lost += 1;
                                    }
                                }
                                self.push_decision(
                                    owner,
                                    DecisionCategory::Transport,
                                    format!(
                                        "Plane lost! Ejected {}, lost {}. Ground fallback 18s",
                                        ejected, lost
                                    ),
                                );
                            }
                        }
                    }
                }
                SimAction::DamageBuilding {
                    building_idx,
                    attacker_idx,
                    dmg,
                } => {
                    if building_idx < self.buildings.len() && self.buildings[building_idx].alive {
                        self.last_combat_time = self.sim_time;
                        self.buildings[building_idx].hp -= dmg;
                        if self.buildings[building_idx].hp <= 0.0 {
                            let b_owner = self.buildings[building_idx].owner;
                            let b_kind = self.buildings[building_idx].kind;
                            let (tx, ty) = self.buildings[building_idx].tile;
                            self.buildings[building_idx].alive = false;
                            self.grid.set_occupant(tx, ty, TileOccupant::Empty);
                            self.queue_sfx(SfxKind::Explosion);
                            self.effects.push(VisualEffect::Ring {
                                x: tx as f32 + 0.5,
                                y: ty as f32 + 0.5,
                                max_radius: 1.4,
                                color: self.players[b_owner].color,
                                ttl: 0.4,
                                max_ttl: 0.4,
                            });
                            self.push_decision(
                                b_owner,
                                DecisionCategory::Combat,
                                format!(
                                    "{} at ({},{}) destroyed by {}",
                                    b_kind.name(),
                                    tx,
                                    ty,
                                    self.players[attacker_idx].short_name()
                                ),
                            );
                        }
                    }
                }
                SimAction::DamageBase {
                    player_idx,
                    attacker_idx,
                    dmg,
                } => {
                    if self.players[player_idx].alive {
                        self.players[player_idx].base_hp =
                            (self.players[player_idx].base_hp - dmg).max(0.0);
                        if dmg > 0.0 {
                            self.last_combat_time = self.sim_time;
                            self.players[player_idx].base_damage_timer = 4.0;
                        }
                        let hp = self.players[player_idx].base_hp;
                        let max_hp = self.players[player_idx].base_max_hp;
                        let pct = ((hp / max_hp) * 100.0).ceil() as u8;
                        let attacker_name = self.players[attacker_idx].short_name().to_string();

                        if hp <= 0.0 {
                            self.push_decision(
                                player_idx,
                                DecisionCategory::Combat,
                                format!("Base DESTROYED by {}!", attacker_name),
                            );
                            self.push_decision(
                                attacker_idx,
                                DecisionCategory::Combat,
                                format!(
                                    "Destroyed {} base!",
                                    self.players[player_idx].short_name()
                                ),
                            );
                            let reason = format!("Base Destroyed by {}", attacker_name);
                            self.eliminate_player(player_idx, &reason);
                        } else {
                            let prev = self.players[player_idx].last_base_hp_alert;
                            let next_threshold = if pct <= 25 {
                                25
                            } else if pct <= 50 {
                                50
                            } else if pct <= 75 {
                                75
                            } else {
                                100
                            };
                            if next_threshold < prev {
                                self.players[player_idx].last_base_hp_alert = next_threshold;
                                self.push_decision(
                                    player_idx,
                                    DecisionCategory::Combat,
                                    format!(
                                        "Base under attack by {}! HP {:.0}/{:.0} ({}%)",
                                        attacker_name, hp, max_hp, pct
                                    ),
                                );
                            }
                        }
                    }
                }
                SimAction::BoardUnit {
                    plane_idx,
                    passenger_idx,
                } => {
                    if plane_idx < self.units.len()
                        && passenger_idx < self.units.len()
                        && self.units[plane_idx].alive
                        && self.units[passenger_idx].alive
                        && self.units[plane_idx].kind == UnitKind::Plane
                        && !self.units[plane_idx].plane_retreating
                        && self.units[plane_idx].cargo.len() < PLANE_CAPACITY
                    {
                        let p_kind = self.units[passenger_idx].kind;
                        if p_kind != UnitKind::Plane
                            && self.units[passenger_idx].owner == self.units[plane_idx].owner
                        {
                            let cargo_unit = CargoUnit {
                                kind: p_kind,
                                hp: self.units[passenger_idx].hp,
                                max_hp: self.units[passenger_idx].max_hp,
                                carrying: self.units[passenger_idx].carrying,
                            };
                            self.units[passenger_idx].alive = false;
                            self.units[plane_idx].cargo.push(cargo_unit);
                            let count = self.units[plane_idx].cargo.len();
                            let owner = self.units[plane_idx].owner;
                            let kind_label = match p_kind {
                                UnitKind::Worker => "Worker",
                                UnitKind::Soldier => "Soldier",
                                UnitKind::Plane => "Plane",
                            };
                            let mission_label = match self.units[plane_idx].plane_state {
                                PlaneState::Loading {
                                    mission: PlaneMission::Assault,
                                    ..
                                } => "Assault",
                                PlaneState::Loading {
                                    mission: PlaneMission::Mining,
                                    ..
                                } => "Mining",
                                PlaneState::Loading {
                                    mission: PlaneMission::Pickup,
                                    ..
                                } => "Pickup",
                                _ => "Transit",
                            };
                            self.push_decision(
                                owner,
                                DecisionCategory::Transport,
                                format!(
                                    "Plane boarded {} ({}/{}) [{}]",
                                    kind_label, count, PLANE_CAPACITY, mission_label
                                ),
                            );
                            self.queue_sfx(SfxKind::PlaneBoard);
                        }
                    }
                }
                SimAction::UnloadPlane {
                    plane_idx,
                    tx,
                    ty,
                    mission,
                } => {
                    if plane_idx < self.units.len() && self.units[plane_idx].alive {
                        let owner = self.units[plane_idx].owner;
                        let cargo = std::mem::take(&mut self.units[plane_idx].cargo);
                        let mut dropped_w = 0usize;
                        let mut dropped_s = 0usize;
                        let mut lost = 0usize;
                        let drop_x = self.units[plane_idx].x;
                        let drop_y = self.units[plane_idx].y;

                        for c in cargo {
                            let ox = (self.rng.next_f32() - 0.5) * 1.6;
                            let oy = (self.rng.next_f32() - 0.5) * 1.6;
                            let target = self
                                .grid
                                .find_nearest_passable_for(tx + ox, ty + oy, 5, owner)
                                .or_else(|| self.grid.find_nearest_passable(tx + ox, ty + oy, 5))
                                .or_else(|| {
                                    self.grid.find_nearest_passable_for(drop_x, drop_y, 5, owner)
                                })
                                .or_else(|| self.grid.find_nearest_passable(drop_x, drop_y, 5));
                            if let Some((ux, uy)) = target {
                                let mut u = Self::make_unit(
                                    owner,
                                    c.kind,
                                    ux as f32 + 0.5,
                                    uy as f32 + 0.5,
                                    1.0,
                                );
                                u.max_hp = c.max_hp;
                                u.hp = c.hp.min(c.max_hp);
                                u.carrying = c.carrying;
                                if c.kind == UnitKind::Worker {
                                    let max_carry = 22.0 * self.players[owner].carry_mult;
                                    let keep_mining = mission == PlaneMission::Mining
                                        && c.carrying < max_carry * 0.85;
                                    u.worker_state = if !keep_mining && c.carrying > 1.0 {
                                        WorkerState::Returning
                                    } else {
                                        WorkerState::Seeking
                                    };
                                    dropped_w += 1;
                                } else {
                                    dropped_s += 1;
                                }
                                self.units.push(u);
                            } else {
                                lost += 1;
                            }
                        }

                        if mission == PlaneMission::Mining {
                            let enemy_near_drop = self.units.iter().any(|u| {
                                u.alive
                                    && u.owner != owner
                                    && u.kind == UnitKind::Soldier
                                    && self.players[u.owner].alive
                                    && ((u.x - tx).powi(2) + (u.y - ty).powi(2)).sqrt()
                                        <= MINING_DANGER_RADIUS
                            });
                            if enemy_near_drop {
                                self.add_mining_danger_zone(owner, tx, ty, MINING_DANGER_DURATION);
                                self.push_decision(
                                    owner,
                                    DecisionCategory::Mining,
                                    format!(
                                        "Blacklisted ambush zone ({:.0},{:.0}) for {:.0}s",
                                        tx, ty, MINING_DANGER_DURATION
                                    ),
                                );
                            }
                        }

                        let mission_label = match mission {
                            PlaneMission::Assault => "Assault drop",
                            PlaneMission::Mining => "Mining drop",
                            PlaneMission::Pickup => "Return shuttle drop",
                        };
                        if dropped_w + dropped_s > 0 {
                            self.queue_sfx(SfxKind::PlaneDrop);
                            self.effects.push(VisualEffect::Ring {
                                x: tx,
                                y: ty,
                                max_radius: 1.8,
                                color: self.players[owner].color,
                                ttl: 0.45,
                                max_ttl: 0.45,
                            });
                            let msg = if lost > 0 {
                                format!(
                                    "{} at ({:.0},{:.0}): {}W {}S, {} lost (no passable tile)",
                                    mission_label, tx, ty, dropped_w, dropped_s, lost
                                )
                            } else {
                                format!(
                                    "{} at ({:.0},{:.0}): {}W {}S",
                                    mission_label, tx, ty, dropped_w, dropped_s
                                )
                            };
                            self.push_decision(owner, DecisionCategory::Transport, msg);
                        } else if lost > 0 {
                            self.push_decision(
                                owner,
                                DecisionCategory::Transport,
                                format!(
                                    "{} failed at ({:.0},{:.0}): all {} lost (no passable tile)",
                                    mission_label, tx, ty, lost
                                ),
                            );
                        }
                    }
                }
                SimAction::LogDecision {
                    player_idx,
                    category,
                    message,
                } => {
                    self.push_decision(player_idx, category, message);
                }
                SimAction::MarkDangerZone { player_idx, x, y } => {
                    self.add_mining_danger_zone(player_idx, x, y, MINING_DANGER_DURATION);
                }
            }
        }

        if self.units.len() > 280 {
            self.units.retain(|u| u.alive);
        }
        if self.buildings.len() > 240 {
            self.buildings.retain(|b| b.alive);
        }

        self.check_winner();
    }

    pub fn place_building(&mut self, owner: usize, kind: BuildingKind, tile: (usize, usize)) -> bool {
        let (x, y) = tile;
        if x >= self.grid.width || y >= self.grid.height {
            return false;
        }
        if !self.grid.is_passable(x, y) || self.grid.is_occupied(x, y) {
            return false;
        }
        if self.players[owner].base_tile == tile {
            return false;
        }
        self.grid.set_occupant(x, y, TileOccupant::Building { owner, kind });
        let max_hp = kind.max_hp();
        self.buildings.push(Building {
            owner,
            kind,
            tile,
            alive: true,
            hp: max_hp,
            max_hp,
            attack_cooldown: 0.0,
            powered: false,
        });
        self.queue_sfx(SfxKind::BuildStructure);
        true
    }

    fn update_power_and_turrets(&mut self, dt: f32, actions: &mut Vec<SimAction>) {
        let n = self.players.len();
        let mut power_caps = vec![0usize; n];
        let mut power_used = vec![0usize; n];
        let mut house_counts = vec![0usize; n];

        for b in &self.buildings {
            if !b.alive || !self.players[b.owner].alive {
                continue;
            }
            match b.kind {
                BuildingKind::Reactor => power_caps[b.owner] += REACTOR_POWER,
                BuildingKind::Turret => power_used[b.owner] += TURRET_POWER_COST,
                BuildingKind::House => house_counts[b.owner] += 1,
                _ => {}
            }
        }

        for p_idx in 0..n {
            if self.players[p_idx].alive {
                let rate = house_counts[p_idx] as f32 * HOUSE_INCOME_PER_SEC;
                self.players[p_idx].power_produced = power_caps[p_idx];
                self.players[p_idx].power_used = power_used[p_idx];
                self.players[p_idx].house_income_rate = rate;
                if rate > 0.0 {
                    self.players[p_idx].resources += rate * dt;
                }
            } else {
                self.players[p_idx].power_produced = 0;
                self.players[p_idx].power_used = 0;
                self.players[p_idx].house_income_rate = 0.0;
            }
        }

        let mut remaining_power = power_caps;
        for b in &mut self.buildings {
            if !b.alive || !self.players[b.owner].alive {
                b.powered = false;
                continue;
            }
            if b.kind != BuildingKind::Turret {
                b.powered = b.kind == BuildingKind::Reactor;
                continue;
            }
            if remaining_power[b.owner] >= TURRET_POWER_COST {
                remaining_power[b.owner] -= TURRET_POWER_COST;
                b.powered = true;
            } else {
                b.powered = false;
                continue;
            }

            b.attack_cooldown = (b.attack_cooldown - dt).max(0.0);
            if b.attack_cooldown > 0.0 {
                continue;
            }

            let bx = b.tile.0 as f32 + 0.5;
            let by = b.tile.1 as f32 + 0.5;
            let owner = b.owner;
            let mut best_target: Option<(usize, f32, f32, f32)> = None;

            for (j, u) in self.units.iter().enumerate() {
                if !u.alive || u.owner == owner || !self.players[u.owner].alive {
                    continue;
                }
                let d = ((u.x - bx).powi(2) + (u.y - by).powi(2)).sqrt();
                if d > TURRET_RANGE {
                    continue;
                }
                let has_los = u.kind == UnitKind::Plane
                    || self
                        .grid
                        .has_line_of_sight_for(bx, by, u.x, u.y, owner, Some(b.tile));
                if !has_los {
                    continue;
                }
                if best_target.map_or(true, |(_, bd, _, _)| d < bd) {
                    best_target = Some((j, d, u.x, u.y));
                }
            }

            if let Some((target_idx, _, tx, ty)) = best_target {
                b.attack_cooldown = TURRET_FIRE_COOLDOWN;
                actions.push(SimAction::DamageUnit {
                    target_idx,
                    dmg: TURRET_DAMAGE,
                });
                actions.push(SimAction::SpawnLaser {
                    x1: bx,
                    y1: by,
                    x2: tx,
                    y2: ty,
                    color: Color::from_rgba(120, 240, 255, 255),
                    is_turret: true,
                });
            }
        }
    }

    fn update_ai_production(&mut self, dt: f32) {
        let (worker_counts, soldier_counts, plane_counts) = self.count_units();

        let urgent_tribute = self.cycle_timer < 12.5;
        let quota = self.cycle_quota;
        let cycle = self.cycle_number;

        for p_idx in 0..self.players.len() {
            if !self.players[p_idx].alive {
                continue;
            }

            self.players[p_idx].emergency_worker_cooldown =
                (self.players[p_idx].emergency_worker_cooldown - dt).max(0.0);
            self.players[p_idx].plane_rebuild_cooldown =
                (self.players[p_idx].plane_rebuild_cooldown - dt).max(0.0);
            self.players[p_idx].base_damage_timer =
                (self.players[p_idx].base_damage_timer - dt).max(0.0);
            self.players[p_idx].fort_cooldown =
                (self.players[p_idx].fort_cooldown - dt).max(0.0);
            for zone in &mut self.players[p_idx].mining_danger_zones {
                zone.2 -= dt;
            }
            self.players[p_idx]
                .mining_danger_zones
                .retain(|z| z.2 > 0.0);

            if urgent_tribute && self.players[p_idx].urgent_logged_cycle != cycle {
                self.players[p_idx].urgent_logged_cycle = cycle;
                let res = self.players[p_idx].resources;
                self.push_decision(
                    p_idx,
                    DecisionCategory::Tribute,
                    format!(
                        "Urgent reserve active for C{} (have {:.0}/{:.0})",
                        cycle, res, quota
                    ),
                );
            }

            self.players[p_idx].build_cooldown =
                (self.players[p_idx].build_cooldown - dt).max(0.0);
            let can_spawn_unit = self.players[p_idx].build_cooldown <= 0.0;
            let can_build_fort = self.players[p_idx].fort_cooldown <= 0.0;
            if !can_spawn_unit && !can_build_fort {
                continue;
            }

            let res = self.players[p_idx].resources;
            let pers = self.players[p_idx].personality;
            let workers = worker_counts[p_idx];
            let soldiers = soldier_counts[p_idx];
            let planes = plane_counts[p_idx];
            let (bx, by) = self.players[p_idx].base_tile;
            let base_x = bx as f32 + 0.5;
            let base_y = by as f32 + 0.5;

            let mut enemies_in_10 = 0usize;
            let mut defenders_in_10 = 0usize;
            let mut enemy_near_base = false;
            for u in &self.units {
                if !u.alive || u.kind != UnitKind::Soldier {
                    continue;
                }
                let d = ((u.x - base_x).powi(2) + (u.y - base_y).powi(2)).sqrt();
                if u.owner == p_idx {
                    if d < 10.0 {
                        defenders_in_10 += 1;
                    }
                } else if self.players[u.owner].alive {
                    if d < 10.0 {
                        enemies_in_10 += 1;
                    }
                    if d < 7.5 {
                        enemy_near_base = true;
                    }
                }
            }
            let base_losing_hp = self.players[p_idx].base_damage_timer > 0.0;
            let severe_outnumber = if urgent_tribute {
                enemies_in_10 > 0
                    && (defenders_in_10 == 0 || enemies_in_10 >= defenders_in_10 + 2)
            } else {
                enemies_in_10 > 0 && enemies_in_10 > defenders_in_10
            };
            let critical_threat = base_losing_hp || severe_outnumber;

            let min_econ_workers = 3usize;
            let can_build_soldiers = self.cycle_number >= 2;

            let profile = self.players[p_idx].profile;
            let reserve = if workers < 2 {
                0.0
            } else if pers == AiPersonality::TributeHunter && workers < min_econ_workers {
                if self.cycle_timer < 10.0 {
                    quota
                } else {
                    0.0
                }
            } else if urgent_tribute {
                quota * profile.reserve_urgent_factor
            } else if self.cycle_timer < 20.0 {
                quota * profile.reserve_early_factor
            } else if pers == AiPersonality::TributeHunter {
                quota * 0.15
            } else {
                0.0
            };

            let spendable = res - reserve;

            let post_victory = self.winner_announced;
            let soldier_cap = if self.cycle_number <= 3 {
                profile.max_soldiers_early
            } else {
                18
            };
            let quiet_map = self.sim_time - self.last_combat_time >= 15.0;
            let high_quota = quota >= 500.0;
            let worker_bonus = if matches!(
                pers,
                AiPersonality::Balanced | AiPersonality::Aggressive
            ) && self.cycle_number >= 2
                && (quiet_map || high_quota)
            {
                if high_quota && planes >= 1 { 2 } else { 1 }
            } else {
                0
            };
            let target_workers = profile.target_workers + worker_bonus;
            let extra_worker_cap = target_workers + 2;
            let target_planes = profile.target_planes;
            let worker_soldier_slack = if quiet_map || high_quota { 2 } else { 1 };

            if let Some(script) = self.players[p_idx].custom_script.clone() {
                if !script.rules.is_empty() {
                    let mut turrets = 0usize;
                    let mut reactors = 0usize;
                    let mut walls = 0usize;
                    let mut doors = 0usize;
                    let mut houses = 0usize;
                    for b in &self.buildings {
                        if !b.alive || b.owner != p_idx {
                            continue;
                        }
                        match b.kind {
                            BuildingKind::Turret => turrets += 1,
                            BuildingKind::Reactor => reactors += 1,
                            BuildingKind::Wall => walls += 1,
                            BuildingKind::Door => doors += 1,
                            BuildingKind::House => houses += 1,
                        }
                    }
                    let alive_factions = self.players.iter().filter(|p| p.alive).count();
                    let mut ctx = TppContext {
                        cycle: self.cycle_number as f32,
                        timer: self.cycle_timer,
                        quota,
                        res,
                        spendable,
                        reserve,
                        workers: workers as f32,
                        soldiers: soldiers as f32,
                        planes: planes as f32,
                        turrets: turrets as f32,
                        reactors: reactors as f32,
                        walls: walls as f32,
                        doors: doors as f32,
                        houses: houses as f32,
                        enemies: enemies_in_10 as f32,
                        defenders: defenders_in_10 as f32,
                        enemy_near: enemy_near_base,
                        base_hp: self.players[p_idx].base_hp,
                        base_max_hp: self.players[p_idx].base_max_hp,
                        base_under_attack: base_losing_hp,
                        rewards: self.players[p_idx].rewards.len() as f32,
                        quiet: quiet_map,
                        power_used: self.players[p_idx].power_used as f32,
                        power_cap: self.players[p_idx].power_produced as f32,
                        alive_factions: alive_factions as f32,
                        win_mode: post_victory,
                        house_income: self.players[p_idx].house_income_rate,
                        total_mined: self.players[p_idx].total_mined,
                    };
                    let dec = script.eval(&mut ctx);
                    if let Some(b_ov) = dec.bonus_override {
                        self.players[p_idx].custom_bonus_override = Some(b_ov);
                    }
                    if let Some(mode) = dec.air_mode {
                        self.players[p_idx].custom_air_mode = mode;
                    }
                    if can_spawn_unit {
                        if let Some(ukind) = dec.unit_build {
                            let cost = match ukind {
                                UnitKind::Worker => WORKER_COST,
                                UnitKind::Soldier => SOLDIER_COST,
                                UnitKind::Plane => PLANE_COST,
                            };
                            let cycle_ok = ukind == UnitKind::Worker || can_build_soldiers;
                            let plane_ok = ukind != UnitKind::Plane
                                || self.players[p_idx].plane_rebuild_cooldown <= 0.0;
                            if cycle_ok && plane_ok && self.players[p_idx].resources >= cost {
                                self.players[p_idx].resources -= cost;
                                self.players[p_idx].build_cooldown =
                                    if ukind == UnitKind::Plane { 2.6 } else { 1.9 };
                                let ox = (self.rng.next_f32() - 0.5) * 0.8;
                                let oy = (self.rng.next_f32() - 0.5) * 0.8;
                                let hp_mult = self.players[p_idx].hp_mult;
                                self.units.push(Self::make_unit(
                                    p_idx,
                                    ukind,
                                    (bx as f32 + 0.5 + ox).clamp(0.5, self.grid.width as f32 - 0.5),
                                    (by as f32 + 0.5 + oy).clamp(0.5, self.grid.height as f32 - 0.5),
                                    hp_mult,
                                ));
                                self.push_decision(
                                    p_idx,
                                    DecisionCategory::Production,
                                    format!("T++ built {:?}", ukind),
                                );
                                self.queue_sfx(SfxKind::BuildUnit);
                            }
                        }
                    }
                    if can_build_fort && can_build_soldiers {
                        if let Some(bkind) = dec.building_build {
                            let cost = bkind.cost();
                            if self.players[p_idx].resources >= cost {
                                let enemy_dir = self.nearest_enemy_dir(p_idx);
                                let max_r = if post_victory {
                                    (6 + ((turrets + reactors + walls + doors + houses) / 10)
                                        as i32)
                                        .min(14)
                                } else {
                                    5
                                };
                                if let Some(tile) = self.pick_organic_tile(
                                    p_idx,
                                    bkind,
                                    2,
                                    max_r,
                                    enemy_dir,
                                    post_victory,
                                ) {
                                    if self.place_building(p_idx, bkind, tile) {
                                        self.players[p_idx].resources -= cost;
                                        self.players[p_idx].fort_cooldown = match bkind {
                                            BuildingKind::Wall => 1.1,
                                            BuildingKind::Door => 1.4,
                                            BuildingKind::House => 1.0,
                                            BuildingKind::Turret | BuildingKind::Reactor => 2.2,
                                        };
                                        self.push_decision(
                                            p_idx,
                                            DecisionCategory::Build,
                                            format!(
                                                "T++ built {} at ({},{})",
                                                bkind.name(),
                                                tile.0,
                                                tile.1
                                            ),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    continue;
                }
            }

            let mut spawn_choice: Option<(UnitKind, f32, String)> = None;

            if can_spawn_unit {
                if post_victory {
                    if workers == 0
                        && res >= WORKER_COST
                        && self.players[p_idx].emergency_worker_cooldown <= 0.0
                    {
                        self.players[p_idx].emergency_worker_cooldown = 5.0;
                        spawn_choice = Some((
                            UnitKind::Worker,
                            WORKER_COST,
                            format!("Emergency Worker (0 workers, res={:.0})", res),
                        ));
                    } else if spendable >= PLANE_COST
                        && self.players[p_idx].plane_rebuild_cooldown <= 0.0
                        && (planes == 0 || workers >= planes * 3 + 2)
                    {
                        spawn_choice = Some((
                            UnitKind::Plane,
                            PLANE_COST,
                            format!(
                                "Post-victory Plane (p={}, no cap, spend={:.0})",
                                planes + 1,
                                spendable
                            ),
                        ));
                    } else if spendable >= WORKER_COST {
                        spawn_choice = Some((
                            UnitKind::Worker,
                            WORKER_COST,
                            format!(
                                "Post-victory Worker (w={}, no cap, spend={:.0})",
                                workers + 1,
                                spendable
                            ),
                        ));
                    }
                } else if can_build_soldiers
                    && critical_threat
                    && res >= SOLDIER_COST
                    && (soldiers == 0 || (spendable < SOLDIER_COST && soldiers < soldier_cap))
                {
                    let cause = if base_losing_hp {
                        format!("base losing HP, res={:.0}", res)
                    } else {
                        format!(
                            "outnumbered {}v{} <10t, res={:.0}",
                            enemies_in_10, defenders_in_10, res
                        )
                    };
                    spawn_choice = Some((
                        UnitKind::Soldier,
                        SOLDIER_COST,
                        format!("Emergency Defender ({})", cause),
                    ));
                } else if workers == 0
                    && res >= WORKER_COST
                    && self.players[p_idx].emergency_worker_cooldown <= 0.0
                {
                    let cd = if enemy_near_base { 7.5 } else { 5.0 };
                    self.players[p_idx].emergency_worker_cooldown = cd;
                    spawn_choice = Some((
                        UnitKind::Worker,
                        WORKER_COST,
                        format!(
                            "Emergency Worker (0 workers, res={:.0}, cd={:.0}s)",
                            res, cd
                        ),
                    ));
                } else if workers < min_econ_workers
                    && res >= WORKER_COST
                    && (self.cycle_timer >= 8.0 || workers < 2)
                    && !(can_build_soldiers && critical_threat && soldiers == 0)
                {
                    spawn_choice = Some((
                        UnitKind::Worker,
                        WORKER_COST,
                        format!(
                            "Economy-first Worker (w={}/{}, res={:.0})",
                            workers + 1,
                            min_econ_workers,
                            res
                        ),
                    ));
                } else if can_build_soldiers
                    && enemy_near_base
                    && spendable >= SOLDIER_COST
                    && soldiers < soldier_cap
                {
                    spawn_choice = Some((
                        UnitKind::Soldier,
                        SOLDIER_COST,
                        format!(
                            "Defense Soldier (enemy at base, s={}, spend={:.0})",
                            soldiers + 1,
                            spendable
                        ),
                    ));
                } else if workers >= min_econ_workers
                    && workers < target_workers
                    && spendable >= WORKER_COST
                    && (!can_build_soldiers || workers <= soldiers + worker_soldier_slack)
                {
                    spawn_choice = Some((
                        UnitKind::Worker,
                        WORKER_COST,
                        format!(
                            "Built Worker (w={}/{}, spend={:.0}, resv={:.0})",
                            workers + 1,
                            target_workers,
                            spendable,
                            reserve
                        ),
                    ));
                } else if can_build_soldiers
                    && workers >= min_econ_workers
                    && planes < target_planes
                    && soldiers >= 2
                    && self.players[p_idx].plane_rebuild_cooldown <= 0.0
                    && spendable >= PLANE_COST
                {
                    spawn_choice = Some((
                        UnitKind::Plane,
                        PLANE_COST,
                        format!(
                            "Built Plane (p={}/{}, spend={:.0}, resv={:.0})",
                            planes + 1,
                            target_planes,
                            spendable,
                            reserve
                        ),
                    ));
                } else if can_build_soldiers
                    && workers >= min_econ_workers
                    && spendable >= SOLDIER_COST
                    && soldiers < soldier_cap
                {
                    spawn_choice = Some((
                        UnitKind::Soldier,
                        SOLDIER_COST,
                        format!(
                            "Built Soldier (s={}, spend={:.0}, resv={:.0})",
                            soldiers + 1,
                            spendable,
                            reserve
                        ),
                    ));
                } else if workers >= min_econ_workers
                    && spendable >= WORKER_COST
                    && workers < extra_worker_cap
                {
                    spawn_choice = Some((
                        UnitKind::Worker,
                        WORKER_COST,
                        format!(
                            "Built extra Worker (w={}, spend={:.0})",
                            workers + 1,
                            spendable
                        ),
                    ));
                }
            }

            if let Some((kind, cost, reason)) = spawn_choice {
                self.players[p_idx].resources -= cost;
                self.players[p_idx].build_cooldown = if kind == UnitKind::Plane { 2.6 } else { 1.9 };
                let ox = (self.rng.next_f32() - 0.5) * 0.8;
                let oy = (self.rng.next_f32() - 0.5) * 0.8;
                let hp_mult = self.players[p_idx].hp_mult;
                self.units.push(Self::make_unit(
                    p_idx,
                    kind,
                    (bx as f32 + 0.5 + ox).clamp(0.5, self.grid.width as f32 - 0.5),
                    (by as f32 + 0.5 + oy).clamp(0.5, self.grid.height as f32 - 0.5),
                    hp_mult,
                ));
                self.push_decision(p_idx, DecisionCategory::Production, reason);
                self.queue_sfx(SfxKind::BuildUnit);
            }

            // Build fortifications on their own cooldown so AIs actively fortify
            // during the match and expand organically with houses/walls/doors after victory.
            let fort_min_workers = target_workers.saturating_sub(1).max(min_econ_workers);
            let fort_ready = if post_victory {
                can_build_fort && workers >= 1
            } else {
                can_build_fort
                    && can_build_soldiers
                    && (workers >= fort_min_workers || (enemy_near_base && workers >= min_econ_workers))
                    && (soldiers >= profile.fort_early_soldiers || enemy_near_base)
            };
            if fort_ready {
                let fort_spendable = self.players[p_idx].resources - reserve;
                if fort_spendable > 0.0 {
                    self.try_build_fortification(
                        p_idx,
                        pers,
                        fort_spendable,
                        soldiers,
                        enemy_near_base,
                        post_victory,
                    );
                }
            }
        }
    }

    fn is_tile_clear_for_building(&self, tile: (usize, usize)) -> bool {
        let (x, y) = tile;
        if x >= self.grid.width || y >= self.grid.height {
            return false;
        }
        if !self.grid.is_passable(x, y) || self.grid.is_occupied(x, y) {
            return false;
        }
        for p in &self.players {
            if p.alive && p.base_tile == tile {
                return false;
            }
        }
        let cx = x as f32 + 0.5;
        let cy = y as f32 + 0.5;
        !self.units.iter().any(|u| {
            if !u.alive {
                return false;
            }
            if u.kind == UnitKind::Worker && u.worker_state == WorkerState::Mining(x, y) {
                return true;
            }
            u.kind != UnitKind::Plane && (u.x - cx).powi(2) + (u.y - cy).powi(2) < 0.30
        })
    }

    fn is_solid_blocker(&self, x: i32, y: i32, _owner: usize) -> bool {
        if x < 0 || y < 0 || x >= self.grid.width as i32 || y >= self.grid.height as i32 {
            return true;
        }
        let ux = x as usize;
        let uy = y as usize;
        let idx = self.grid.idx(ux, uy);
        if self.grid.rocks[idx] {
            return true;
        }
        match self.grid.occupants[idx] {
            TileOccupant::Empty => false,
            TileOccupant::Building {
                kind: BuildingKind::Door,
                ..
            } => false,
            TileOccupant::Building { .. } => true,
        }
    }

    fn is_empty_open(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.grid.width as i32 || y >= self.grid.height as i32 {
            return false;
        }
        let ux = x as usize;
        let uy = y as usize;
        let idx = self.grid.idx(ux, uy);
        !self.grid.rocks[idx] && self.grid.occupants[idx] == TileOccupant::Empty
    }

    /// A Door is only valid as a true pass-through gate between opposite open sides,
    /// with solid walls/rocks on the perpendicular sides — never buried inside walls.
    fn is_valid_door_tile(&self, tile: (usize, usize), owner: usize) -> bool {
        let x = tile.0 as i32;
        let y = tile.1 as i32;
        let l_blk = self.is_solid_blocker(x - 1, y, owner);
        let r_blk = self.is_solid_blocker(x + 1, y, owner);
        let u_blk = self.is_solid_blocker(x, y - 1, owner);
        let d_blk = self.is_solid_blocker(x, y + 1, owner);

        let l_open = self.is_empty_open(x - 1, y);
        let r_open = self.is_empty_open(x + 1, y);
        let u_open = self.is_empty_open(x, y - 1);
        let d_open = self.is_empty_open(x, y + 1);

        let vert_gate = l_blk && r_blk && u_open && d_open;
        let horiz_gate = u_blk && d_blk && l_open && r_open;
        vert_gate || horiz_gate
    }

    /// Prevents sealing an existing own Door by building directly adjacent to it.
    fn would_block_existing_door(&self, tile: (usize, usize), owner: usize) -> bool {
        let tx = tile.0 as i32;
        let ty = tile.1 as i32;
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let nx = tx + dx;
            let ny = ty + dy;
            if nx < 0 || ny < 0 || nx >= self.grid.width as i32 || ny >= self.grid.height as i32 {
                continue;
            }
            let ux = nx as usize;
            let uy = ny as usize;
            let idx = self.grid.idx(ux, uy);
            if matches!(
                self.grid.occupants[idx],
                TileOccupant::Building {
                    owner: bo,
                    kind: BuildingKind::Door,
                } if bo == owner
            ) {
                return true;
            }
        }
        false
    }

    fn neighbor_stats(&self, tile: (usize, usize), owner: usize) -> (usize, usize, usize, usize) {
        let (tx, ty) = tile;
        let mut adj_walls_rocks = 0usize;
        let mut adj_houses = 0usize;
        let mut adj_doors = 0usize;
        let mut open_cardinal = 0usize;

        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let nx = tx as i32 + dx;
            let ny = ty as i32 + dy;
            if nx < 0 || ny < 0 || nx >= self.grid.width as i32 || ny >= self.grid.height as i32 {
                adj_walls_rocks += 1;
                continue;
            }
            let ux = nx as usize;
            let uy = ny as usize;
            let idx = self.grid.idx(ux, uy);
            if self.grid.rocks[idx] {
                adj_walls_rocks += 1;
            } else {
                match self.grid.occupants[idx] {
                    TileOccupant::Empty => open_cardinal += 1,
                    TileOccupant::Building {
                        owner: bo,
                        kind: BuildingKind::Wall,
                    } if bo == owner => adj_walls_rocks += 1,
                    TileOccupant::Building {
                        owner: bo,
                        kind: BuildingKind::Door,
                    } if bo == owner => adj_doors += 1,
                    TileOccupant::Building {
                        owner: bo,
                        kind: BuildingKind::House,
                    } if bo == owner => adj_houses += 1,
                    TileOccupant::Building { .. } => {}
                }
            }
        }
        (adj_walls_rocks, adj_houses, adj_doors, open_cardinal)
    }

    fn nearest_enemy_dir(&self, p_idx: usize) -> (f32, f32) {
        let (bx, by) = self.players[p_idx].base_tile;
        let mut best: Option<(f32, f32, f32)> = None;
        for p in &self.players {
            if !p.alive || p.id == p_idx {
                continue;
            }
            let dx = p.base_tile.0 as f32 - bx as f32;
            let dy = p.base_tile.1 as f32 - by as f32;
            let d = (dx * dx + dy * dy).sqrt();
            if d > 0.1 && best.map_or(true, |(_, _, bd)| d < bd) {
                best = Some((dx / d, dy / d, d));
            }
        }
        best.map(|(x, y, _)| (x, y)).unwrap_or((1.0, 0.0))
    }

    fn pick_organic_tile(
        &mut self,
        p_idx: usize,
        kind: BuildingKind,
        min_r: i32,
        max_r: i32,
        enemy_dir: (f32, f32),
        post_victory: bool,
    ) -> Option<(usize, usize)> {
        let (bx, by) = self.players[p_idx].base_tile;
        let ibx = bx as i32;
        let iby = by as i32;
        let w = self.grid.width as i32;
        let h = self.grid.height as i32;
        let profile = self.players[p_idx].profile;
        let phase = (self.seed as f32 * 0.013 + self.players[p_idx].faction_id as f32 * 1.97).sin()
            * std::f32::consts::PI;

        let mut scored: Vec<((usize, usize), f32)> = Vec::new();
        for dy in -max_r..=max_r {
            for dx in -max_r..=max_r {
                let cheb = dx.abs().max(dy.abs());
                if cheb < min_r || cheb > max_r {
                    continue;
                }
                let nx = ibx + dx;
                let ny = iby + dy;
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                let tile = (nx as usize, ny as usize);
                if !self.is_tile_clear_for_building(tile) {
                    continue;
                }

                let fdx = dx as f32;
                let fdy = dy as f32;
                let dist = (fdx * fdx + fdy * fdy).sqrt();
                let dir_x = fdx / dist;
                let dir_y = fdy / dist;
                let enemy_align = dir_x * enemy_dir.0 + dir_y * enemy_dir.1;
                let angle = fdy.atan2(fdx);
                let wave = (angle * profile.wave_freq + phase).sin() * 0.7
                    + (angle * (profile.wave_freq + 2.0) - phase * 0.5).cos() * 0.4;

                let (adj_wr, adj_house, adj_door, open_card) = self.neighbor_stats(tile, p_idx);

                let jitter = (self.rng.next_f32() - 0.5) * 1.4;
                let mut score = jitter;

                match kind {
                    BuildingKind::Reactor => {
                        if dist > 4.6 || open_card < 2 {
                            continue;
                        }
                        // Sheltered behind base, away from enemies
                        score += -enemy_align * 3.5 + (3.2 - dist).abs() * -1.2 + open_card as f32 * 0.8;
                    }
                    BuildingKind::Turret => {
                        if dist > 5.5 || open_card < 1 {
                            continue;
                        }
                        let mut too_close = false;
                        let mut near_turret_bonus = 0.0f32;
                        for b in &self.buildings {
                            if b.alive && b.owner == p_idx && b.kind == BuildingKind::Turret {
                                let td = ((b.tile.0 as f32 - tile.0 as f32).powi(2)
                                    + (b.tile.1 as f32 - tile.1 as f32).powi(2))
                                .sqrt();
                                if td < 2.2 {
                                    too_close = true;
                                    break;
                                }
                                near_turret_bonus += (4.5 - (td - 3.5).abs()).max(0.0) * 0.3;
                            }
                        }
                        if too_close {
                            continue;
                        }
                        score += enemy_align * 3.8
                            + (dist - profile.turret_dist_target).abs() * -1.1
                            + near_turret_bonus;
                    }
                    BuildingKind::Door => {
                        if !self.is_valid_door_tile(tile, p_idx) {
                            continue;
                        }
                        let mut near_door = false;
                        for b in &self.buildings {
                            if b.alive && b.owner == p_idx && b.kind == BuildingKind::Door {
                                let dd = ((b.tile.0 as f32 - tile.0 as f32).powi(2)
                                    + (b.tile.1 as f32 - tile.1 as f32).powi(2))
                                .sqrt();
                                if dd < 2.5 {
                                    near_door = true;
                                    break;
                                }
                            }
                        }
                        if near_door || adj_door > 0 {
                            continue;
                        }
                        let ideal_r = if post_victory { 3.5 + wave } else { 3.2 + wave * 0.6 };
                        score += (dist - ideal_r).abs() * -1.1 + 4.0;
                        let tx_i = tile.0 as i32;
                        let ty_i = tile.1 as i32;
                        let u_open = self.is_empty_open(tx_i, ty_i - 1);
                        let d_open = self.is_empty_open(tx_i, ty_i + 1);
                        let radial_ok = if u_open && d_open {
                            dy.abs() >= dx.abs()
                        } else {
                            dx.abs() >= dy.abs()
                        };
                        if radial_ok {
                            score += 3.5;
                        }
                        if !post_victory {
                            score += enemy_align * 0.8;
                        }
                    }
                    BuildingKind::Wall => {
                        if adj_wr >= 4 || self.would_block_existing_door(tile, p_idx) {
                            continue;
                        }
                        if post_victory {
                            let target_r = 3.6 + wave * 1.1;
                            score += adj_wr as f32 * 2.2
                                + adj_house as f32 * 0.9
                                + (dist - target_r).abs() * -0.55
                                - dist * 0.25;
                            if open_card == 0 {
                                score -= 3.0;
                            }
                        } else {
                            let target_r = 3.2 + wave * 0.9;
                            score += enemy_align * profile.wall_enemy_bias
                                + adj_wr as f32 * 2.8
                                + (dist - target_r).abs() * -1.4
                                + if adj_door > 0 { 1.2 } else { 0.0 };
                            if open_card < 1 {
                                score -= 2.5;
                            }
                        }
                    }
                    BuildingKind::House => {
                        if open_card < 1
                            || adj_house >= 3
                            || self.would_block_existing_door(tile, p_idx)
                        {
                            continue;
                        }
                        score += adj_house as f32 * 1.7
                            + open_card as f32 * 0.8
                            + wave * 0.6
                            - dist * 0.55;
                    }
                }

                if kind != BuildingKind::Door && self.would_block_existing_door(tile, p_idx) {
                    continue;
                }

                scored.push((tile, score));
            }
        }

        if scored.is_empty() {
            return None;
        }
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        if kind == BuildingKind::Door {
            let top_k = scored.len().min(3);
            return Some(scored[self.rng.range_usize(0, top_k)].0);
        }

        let exit_dist = (max_r + 2).min((self.grid.width as i32 / 2).max(4));
        let mut valid = Vec::new();
        for (tile, _) in scored.into_iter().take(12) {
            if self
                .grid
                .base_has_open_exit(self.players[p_idx].base_tile, p_idx, tile, exit_dist)
            {
                valid.push(tile);
                if valid.len() >= 3 {
                    break;
                }
            }
        }
        if valid.is_empty() {
            return None;
        }
        Some(valid[self.rng.range_usize(0, valid.len())])
    }

    fn try_build_fortification(
        &mut self,
        p_idx: usize,
        pers: AiPersonality,
        spendable: f32,
        soldiers: usize,
        enemy_near_base: bool,
        post_victory: bool,
    ) {
        let mut turrets = 0usize;
        let mut reactors = 0usize;
        let mut doors = 0usize;
        let mut walls = 0usize;
        let mut houses = 0usize;
        for b in &self.buildings {
            if !b.alive || b.owner != p_idx {
                continue;
            }
            match b.kind {
                BuildingKind::Turret => turrets += 1,
                BuildingKind::Reactor => reactors += 1,
                BuildingKind::Door => doors += 1,
                BuildingKind::Wall => walls += 1,
                BuildingKind::House => houses += 1,
            }
        }
        let total_buildings = turrets + reactors + doors + walls + houses;
        let enemy_dir = self.nearest_enemy_dir(p_idx);
        let profile = self.players[p_idx].profile;

        let mut choice: Option<(BuildingKind, (usize, usize), String)> = None;

        if post_victory {
            let max_r = (6 + (total_buildings / 10) as i32).min(14);
            let want_door = doors == 0 || (walls + houses) >= doors * profile.door_wall_ratio;
            let want_house = houses <= walls;

            let order: [BuildingKind; 3] = if want_door {
                [BuildingKind::Door, BuildingKind::House, BuildingKind::Wall]
            } else if want_house {
                [BuildingKind::House, BuildingKind::Wall, BuildingKind::Door]
            } else {
                [BuildingKind::Wall, BuildingKind::House, BuildingKind::Door]
            };

            for kind in order {
                if spendable < kind.cost() {
                    continue;
                }
                if let Some(tile) =
                    self.pick_organic_tile(p_idx, kind, 2, max_r, enemy_dir, true)
                {
                    let msg = format!("Built {} at ({},{}) [expansion]", kind.name(), tile.0, tile.1);
                    choice = Some((kind, tile, msg));
                    break;
                }
            }
        } else {
            let _ = pers;
            let power_cap = reactors * REACTOR_POWER;
            let power_used = turrets * TURRET_POWER_COST;
            let target_turrets = profile.target_turrets;
            let target_reactors = ((target_turrets + REACTOR_POWER - 1) / REACTOR_POWER).max(1);
            let max_r = 5;

            if (power_used >= power_cap && (turrets < target_turrets || power_used > power_cap))
                && reactors < target_reactors
                && spendable >= REACTOR_COST
            {
                if let Some(tile) =
                    self.pick_organic_tile(p_idx, BuildingKind::Reactor, 2, 4, enemy_dir, false)
                {
                    choice = Some((
                        BuildingKind::Reactor,
                        tile,
                        format!(
                            "Built Reactor at ({},{}) [power {}->{}]",
                            tile.0,
                            tile.1,
                            power_cap,
                            power_cap + REACTOR_POWER
                        ),
                    ));
                }
            }

            if choice.is_none()
                && turrets < target_turrets
                && power_used + TURRET_POWER_COST <= power_cap
                && spendable >= TURRET_COST
            {
                if let Some(tile) =
                    self.pick_organic_tile(p_idx, BuildingKind::Turret, 2, 5, enemy_dir, false)
                {
                    choice = Some((
                        BuildingKind::Turret,
                        tile,
                        format!(
                            "Built Turret at ({},{}) [pwr {}/{}]",
                            tile.0,
                            tile.1,
                            power_used + TURRET_POWER_COST,
                            power_cap
                        ),
                    ));
                }
            }

            if choice.is_none()
                && (doors == 0 || walls >= doors * profile.door_wall_ratio)
                && (turrets >= 1 || soldiers >= profile.fort_early_soldiers || enemy_near_base)
                && spendable >= DOOR_COST
            {
                if let Some(tile) =
                    self.pick_organic_tile(p_idx, BuildingKind::Door, 2, max_r, enemy_dir, false)
                {
                    choice = Some((
                        BuildingKind::Door,
                        tile,
                        format!("Built Door at ({},{})", tile.0, tile.1),
                    ));
                }
            }

            if choice.is_none()
                && (doors >= 1 || turrets >= 1 || soldiers >= profile.fort_early_soldiers)
                && walls < profile.max_walls
                && spendable >= WALL_COST
            {
                if let Some(tile) =
                    self.pick_organic_tile(p_idx, BuildingKind::Wall, 2, max_r, enemy_dir, false)
                {
                    choice = Some((
                        BuildingKind::Wall,
                        tile,
                        format!("Built Wall at ({},{})", tile.0, tile.1),
                    ));
                }
            }
        }

        if let Some((kind, tile, msg)) = choice {
            let cost = kind.cost();
            if self.place_building(p_idx, kind, tile) {
                self.players[p_idx].resources -= cost;
                self.players[p_idx].fort_cooldown = if post_victory {
                    match kind {
                        BuildingKind::Wall => 0.85,
                        BuildingKind::House => 1.0,
                        BuildingKind::Door => 1.15,
                        _ => 1.5,
                    }
                } else {
                    match kind {
                        BuildingKind::Wall => 1.2,
                        BuildingKind::Door => 1.6,
                        BuildingKind::Turret | BuildingKind::Reactor => 2.5,
                        BuildingKind::House => 1.2,
                    }
                };
                self.push_decision(p_idx, DecisionCategory::Build, msg);
            }
        }
    }

    fn find_best_resource_tiles(
        &self,
        owner: usize,
        exclude_idx: usize,
        ux: f32,
        uy: f32,
        max_results: usize,
    ) -> Vec<(usize, usize)> {
        let total = self.grid.width * self.grid.height;
        let mut assigned = vec![0u8; total];
        for (j, u) in self.units.iter().enumerate() {
            if j == exclude_idx || !u.alive || u.owner != owner || u.kind != UnitKind::Worker {
                continue;
            }
            if let WorkerState::Mining(tx, ty) = u.worker_state {
                let idx = self.grid.idx(tx, ty);
                assigned[idx] = assigned[idx].saturating_add(1);
            }
        }

        let mut free_candidates: Vec<((usize, usize), f32)> = Vec::new();
        let mut fallback_candidates: Vec<((usize, usize), f32)> = Vec::new();

        for y in 0..self.grid.height {
            for x in 0..self.grid.width {
                let idx = self.grid.idx(x, y);
                if self.grid.rocks[idx] || self.grid.is_occupied(x, y) {
                    continue;
                }
                let res = self.grid.resources[idx];
                if res < 5.0 {
                    continue;
                }
                let dx = (x as f32 + 0.5) - ux;
                let dy = (y as f32 + 0.5) - uy;
                let dist = (dx * dx + dy * dy).sqrt();
                let count = assigned[idx];
                let base_score = res * 0.35 - dist * 2.1;

                if count == 0 {
                    free_candidates.push(((x, y), base_score));
                } else if count < 2 {
                    fallback_candidates.push(((x, y), base_score - (count as f32) * 40.0));
                }
            }
        }

        free_candidates.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        fallback_candidates
            .sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let mut out: Vec<(usize, usize)> = free_candidates
            .into_iter()
            .take(max_results)
            .map(|(t, _)| t)
            .collect();
        if out.len() < max_results {
            let need = max_results - out.len();
            out.extend(fallback_candidates.into_iter().take(need).map(|(t, _)| t));
        }
        out
    }

    fn pick_patrol_tile(&mut self, owner: usize, radius: i32) -> Option<(usize, usize)> {
        let (bx, by) = self.players[owner].base_tile;
        for _ in 0..10 {
            let dx = self.rng.range_usize(0, (radius * 2 + 1) as usize) as i32 - radius;
            let dy = self.rng.range_usize(0, (radius * 2 + 1) as usize) as i32 - radius;
            let nx = bx as i32 + dx;
            let ny = by as i32 + dy;
            if nx >= 0
                && ny >= 0
                && nx < self.grid.width as i32
                && ny < self.grid.height as i32
            {
                let tx = nx as usize;
                let ty = ny as usize;
                if self.grid.is_walkable_for(tx, ty, owner) {
                    return Some((tx, ty));
                }
            }
        }
        None
    }

    fn add_mining_danger_zone(&mut self, owner: usize, x: f32, y: f32, duration: f32) {
        if owner >= self.players.len() {
            return;
        }
        for z in &mut self.players[owner].mining_danger_zones {
            let d_sq = (z.0 - x).powi(2) + (z.1 - y).powi(2);
            if d_sq <= 3.5 * 3.5 {
                z.2 = z.2.max(duration);
                return;
            }
        }
        self.players[owner].mining_danger_zones.push((x, y, duration));
    }

    fn is_mining_zone_dangerous(&self, owner: usize, tx: f32, ty: f32) -> bool {
        let r_sq = MINING_DANGER_RADIUS * MINING_DANGER_RADIUS;
        if self.players[owner]
            .mining_danger_zones
            .iter()
            .any(|&(dx, dy, t)| t > 0.0 && (tx - dx).powi(2) + (ty - dy).powi(2) <= r_sq)
        {
            return true;
        }
        self.units.iter().any(|u| {
            u.alive
                && u.owner != owner
                && u.kind == UnitKind::Soldier
                && self.players[u.owner].alive
                && (u.x - tx).powi(2) + (u.y - ty).powi(2) <= r_sq
        })
    }

    fn find_distant_rich_tile(
        &self,
        owner: usize,
        bx: f32,
        by: f32,
        reserved: &[(f32, f32)],
    ) -> Option<(usize, usize)> {
        let mut best: Option<(usize, usize)> = None;
        let mut best_score = f32::NEG_INFINITY;
        let min_edge = 2usize;
        let reserve_r_sq = PLANE_RESERVE_RADIUS * PLANE_RESERVE_RADIUS;

        for y in min_edge..self.grid.height.saturating_sub(min_edge) {
            for x in min_edge..self.grid.width.saturating_sub(min_edge) {
                let idx = self.grid.idx(x, y);
                if self.grid.rocks[idx] || self.grid.is_occupied(x, y) {
                    continue;
                }
                let res = self.grid.resources[idx];
                if res < 65.0 {
                    continue;
                }
                let tx = x as f32 + 0.5;
                let ty = y as f32 + 0.5;
                let dx = tx - bx;
                let dy = ty - by;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < 10.0 {
                    continue;
                }
                if reserved
                    .iter()
                    .any(|&(rx, ry)| (tx - rx).powi(2) + (ty - ry).powi(2) < reserve_r_sq)
                {
                    continue;
                }
                if self.is_mining_zone_dangerous(owner, tx, ty) {
                    continue;
                }
                let score = res * 0.6 - dist * 1.4;
                if score > best_score {
                    best_score = score;
                    best = Some((x, y));
                }
            }
        }
        best
    }

    fn move_unit_along_path(&mut self, i: usize, speed: f32, dt: f32) {
        if let Some(&(nx, ny)) = self.units[i].path.last() {
            let tx = nx as f32 + 0.5;
            let ty = ny as f32 + 0.5;
            let dx = tx - self.units[i].x;
            let dy = ty - self.units[i].y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > 0.001 {
                self.units[i].heading = dy.atan2(dx);
            }
            let step = speed * dt;
            if dist <= step || dist < 0.08 {
                self.units[i].x = tx;
                self.units[i].y = ty;
                self.units[i].path.pop();
            } else {
                self.units[i].x += (dx / dist) * step;
                self.units[i].y += (dy / dist) * step;
            }
        }
    }

    fn fly_towards(&mut self, i: usize, tx: f32, ty: f32, speed: f32, dt: f32) -> f32 {
        let dx = tx - self.units[i].x;
        let dy = ty - self.units[i].y;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist > 0.01 {
            self.units[i].heading = dy.atan2(dx);
            let step = (speed * dt).min(dist);
            self.units[i].x += (dx / dist) * step;
            self.units[i].y += (dy / dist) * step;
        }
        dist
    }

    fn update_worker(&mut self, i: usize, dt: f32, actions: &mut Vec<SimAction>) {
        let owner = self.units[i].owner;
        let base_tile = self.players[owner].base_tile;
        let speed = 3.5 * self.players[owner].speed_mult;
        let mining_rate = 13.0 * self.players[owner].mining_mult;
        let max_carry = 22.0 * self.players[owner].carry_mult;

        self.units[i].repath_timer -= dt;
        self.units[i].decision_cooldown = (self.units[i].decision_cooldown - dt).max(0.0);
        let wx = self.units[i].x;
        let wy = self.units[i].y;
        let base_x = base_tile.0 as f32 + 0.5;
        let base_y = base_tile.1 as f32 + 0.5;
        let dist_home = ((wx - base_x).powi(2) + (wy - base_y).powi(2)).sqrt();

        if self.units[i].worker_state != WorkerState::Returning && dist_home > 2.2 {
            let threat = self.units.iter().find(|u| {
                u.alive
                    && u.owner != owner
                    && u.kind == UnitKind::Soldier
                    && self.players[u.owner].alive
                    && ((u.x - wx).powi(2) + (u.y - wy).powi(2)).sqrt() < 4.2
            });
            if let Some(enemy) = threat {
                let enemy_owner = enemy.owner;
                self.units[i].worker_state = WorkerState::Returning;
                self.units[i].path.clear();
                actions.push(SimAction::MarkDangerZone {
                    player_idx: owner,
                    x: wx,
                    y: wy,
                });
                if self.units[i].decision_cooldown <= 0.0 {
                    self.units[i].decision_cooldown = 6.0;
                    actions.push(SimAction::LogDecision {
                        player_idx: owner,
                        category: DecisionCategory::Mining,
                        message: format!(
                            "Worker retreating from {} soldier (danger zone {:.0}s)",
                            self.players[enemy_owner].short_name(),
                            MINING_DANGER_DURATION
                        ),
                    });
                }
            }
        }

        let cur_tile = (
            (wx as usize).min(self.grid.width - 1),
            (wy as usize).min(self.grid.height - 1),
        );

        match self.units[i].worker_state {
            WorkerState::Seeking => {
                if self.units[i].repath_timer <= 0.0 {
                    let candidates = self.find_best_resource_tiles(owner, i, wx, wy, 6);
                    let mut assigned_target = false;
                    for target in candidates {
                        if let Some(path) = self.grid.find_path_for(cur_tile, target, owner) {
                            let res = self.grid.resources[self.grid.idx(target.0, target.1)];
                            self.units[i].path = path;
                            self.units[i].worker_state = WorkerState::Mining(target.0, target.1);
                            if self.units[i].decision_cooldown <= 0.0 {
                                self.units[i].decision_cooldown = 8.0;
                                actions.push(SimAction::LogDecision {
                                    player_idx: owner,
                                    category: DecisionCategory::Mining,
                                    message: format!(
                                        "Worker -> tile ({},{}) res={:.0}",
                                        target.0, target.1, res
                                    ),
                                });
                            }
                            assigned_target = true;
                            break;
                        }
                    }
                    if !assigned_target {
                        if self.units[i].carrying > 0.5 {
                            self.units[i].worker_state = WorkerState::Returning;
                            self.units[i].path.clear();
                        } else {
                            self.units[i].repath_timer = 0.7 + self.rng.next_f32() * 0.4;
                            if self.units[i].path.is_empty() {
                                if let Some(pt) = self.pick_patrol_tile(owner, 6) {
                                    if let Some(path) = self.grid.find_path_for(cur_tile, pt, owner)
                                    {
                                        self.units[i].path = path;
                                    }
                                }
                            }
                        }
                    }
                }
                if self.units[i].worker_state == WorkerState::Seeking
                    && !self.units[i].path.is_empty()
                {
                    self.move_unit_along_path(i, speed * 0.75, dt);
                }
            }
            WorkerState::Mining(tx, ty) => {
                let idx = self.grid.idx(tx, ty);
                if self.grid.resources[idx] <= 0.2 {
                    if self.units[i].carrying > 2.0 {
                        self.units[i].worker_state = WorkerState::Returning;
                        self.units[i].path.clear();
                    } else {
                        self.units[i].worker_state = WorkerState::Seeking;
                        self.units[i].path.clear();
                    }
                    return;
                }

                let dx = (tx as f32 + 0.5) - self.units[i].x;
                let dy = (ty as f32 + 0.5) - self.units[i].y;
                let dist = (dx * dx + dy * dy).sqrt();

                if dist < 0.65 {
                    let space = (max_carry - self.units[i].carrying).max(0.0);
                    let mined = (mining_rate * dt)
                        .min(self.grid.resources[idx])
                        .min(space);
                    self.grid.resources[idx] -= mined;
                    self.units[i].carrying += mined;

                    if self.units[i].carrying >= max_carry - 0.1 || self.grid.resources[idx] <= 0.2
                    {
                        self.units[i].worker_state = WorkerState::Returning;
                        self.units[i].path.clear();
                    }
                } else {
                    if self.units[i].path.is_empty() && self.units[i].repath_timer <= 0.0 {
                        self.units[i].repath_timer = 0.7;
                        if let Some(path) = self.grid.find_path_for(cur_tile, (tx, ty), owner) {
                            self.units[i].path = path;
                        } else {
                            self.units[i].worker_state = WorkerState::Seeking;
                        }
                    }
                    self.move_unit_along_path(i, speed, dt);
                }
            }
            WorkerState::Returning => {
                let bx = base_tile.0 as f32 + 0.5;
                let by = base_tile.1 as f32 + 0.5;
                let dx = bx - self.units[i].x;
                let dy = by - self.units[i].y;
                let dist = (dx * dx + dy * dy).sqrt();

                if dist < 1.15 {
                    let amount = self.units[i].carrying;
                    self.units[i].carrying = 0.0;
                    if amount > 0.0 {
                        actions.push(SimAction::Deposit {
                            player_idx: owner,
                            amount,
                        });
                    }
                    self.units[i].worker_state = WorkerState::Seeking;
                    self.units[i].path.clear();
                } else {
                    if self.units[i].path.is_empty() && self.units[i].repath_timer <= 0.0 {
                        self.units[i].repath_timer = 0.7 + self.rng.next_f32() * 0.35;
                        if let Some(path) = self.grid.find_path_for(cur_tile, base_tile, owner) {
                            self.units[i].path = path;
                        } else if let Some(step_tile) =
                            self.find_adjacent_walkable_tile(cur_tile, owner, bx, by)
                        {
                            self.units[i].path = vec![step_tile];
                        }
                    }
                    self.move_unit_along_path(i, speed, dt);
                }
            }
        }
    }

    fn update_soldier(&mut self, i: usize, dt: f32, actions: &mut Vec<SimAction>) {
        let owner = self.units[i].owner;
        let ux = self.units[i].x;
        let uy = self.units[i].y;
        let own_base = self.players[owner].base_tile;
        let speed = 3.0 * self.players[owner].speed_mult;
        let dmg = 15.0 * self.players[owner].dmg_mult;
        let attack_range = if self.players[owner]
            .rewards
            .contains(&RewardKind::PlasmaRifles)
        {
            2.4
        } else {
            1.8
        };

        self.units[i].attack_cooldown = (self.units[i].attack_cooldown - dt).max(0.0);
        self.units[i].repath_timer -= dt;
        self.units[i].decision_cooldown = (self.units[i].decision_cooldown - dt).max(0.0);

        let mut best_unit: Option<(usize, f32, bool)> = None;
        for (j, other) in self.units.iter().enumerate() {
            if !other.alive || other.owner == owner || !self.players[other.owner].alive {
                continue;
            }
            let d = ((other.x - ux).powi(2) + (other.y - uy).powi(2)).sqrt();
            let d_to_own_base = ((other.x - (own_base.0 as f32 + 0.5)).powi(2)
                + (other.y - (own_base.1 as f32 + 0.5)).powi(2))
            .sqrt();

            let defending = d_to_own_base < 6.5;
            let effective_d = if defending {
                d * 0.45
            } else if other.kind == UnitKind::Plane {
                d * 1.15
            } else {
                d
            };

            if d < 12.0 || defending {
                if best_unit.map_or(true, |(_, bd, _)| effective_d < bd) {
                    best_unit = Some((j, effective_d, defending));
                }
            }
        }

        let mut best_base: Option<(usize, f32)> = None;
        for p in &self.players {
            if !p.alive || p.id == owner {
                continue;
            }
            let bx = p.base_tile.0 as f32 + 0.5;
            let by = p.base_tile.1 as f32 + 0.5;
            let d = ((bx - ux).powi(2) + (by - uy).powi(2)).sqrt();
            if best_base.map_or(true, |(_, bd)| d < bd) {
                best_base = Some((p.id, d));
            }
        }

        let mut move_goal: Option<(usize, usize)> = None;

        if let Some((target_u, _, defending)) = best_unit {
            let tag = if defending { 1 } else { 2 };
            let tx = self.units[target_u].x;
            let ty = self.units[target_u].y;
            let target_owner = self.units[target_u].owner;
            let target_kind = self.units[target_u].kind;
            let dist = ((tx - ux).powi(2) + (ty - uy).powi(2)).sqrt();

            if self.units[i].decision_cooldown <= 0.0 {
                self.units[i].last_target_tag = tag;
                self.units[i].decision_cooldown = 7.0;
                let tname = match target_kind {
                    UnitKind::Worker => "Worker",
                    UnitKind::Soldier => "Soldier",
                    UnitKind::Plane => "Plane",
                };
                let verb = if defending { "Defending vs" } else { "Engaging" };
                actions.push(SimAction::LogDecision {
                    player_idx: owner,
                    category: DecisionCategory::Combat,
                    message: format!(
                        "{} {} {} (d={:.1})",
                        verb,
                        self.players[target_owner].short_name(),
                        tname,
                        dist
                    ),
                });
            }

            let effective_range = if target_kind == UnitKind::Plane {
                attack_range + 0.65
            } else {
                attack_range
            };
            let has_los = target_kind == UnitKind::Plane
                || self.grid.has_line_of_sight_for(ux, uy, tx, ty, owner, None);

            if dist <= effective_range && has_los {
                if self.units[i].attack_cooldown <= 0.0 {
                    self.units[i].attack_cooldown = 0.72;
                    actions.push(SimAction::DamageUnit {
                        target_idx: target_u,
                        dmg,
                    });
                    actions.push(SimAction::SpawnLaser {
                        x1: ux,
                        y1: uy,
                        x2: tx,
                        y2: ty,
                        color: self.players[owner].color,
                        is_turret: false,
                    });
                }
                return;
            } else {
                let goal_tile = (
                    (tx as usize).min(self.grid.width - 1),
                    (ty as usize).min(self.grid.height - 1),
                );
                let cur_tile = (
                    (ux as usize).min(self.grid.width - 1),
                    (uy as usize).min(self.grid.height - 1),
                );
                if self.grid.find_path_for(cur_tile, goal_tile, owner).is_some() {
                    move_goal = Some(goal_tile);
                } else if let Some((b_idx, b_tile, b_dist)) =
                    self.find_nearest_enemy_building(owner, ux, uy, target_owner)
                {
                    let bfx = b_tile.0 as f32 + 0.5;
                    let bfy = b_tile.1 as f32 + 0.5;
                    if b_dist <= attack_range + 0.45
                        && self
                            .grid
                            .has_line_of_sight_for(ux, uy, bfx, bfy, owner, Some(b_tile))
                    {
                        if self.units[i].attack_cooldown <= 0.0 {
                            self.units[i].attack_cooldown = 0.72;
                            actions.push(SimAction::DamageBuilding {
                                building_idx: b_idx,
                                attacker_idx: owner,
                                dmg,
                            });
                            actions.push(SimAction::SpawnLaser {
                                x1: ux,
                                y1: uy,
                                x2: bfx,
                                y2: bfy,
                                color: self.players[owner].color,
                                is_turret: false,
                            });
                        }
                        return;
                    }
                    move_goal = self.find_adjacent_walkable_tile(b_tile, owner, ux, uy);
                } else {
                    move_goal = Some(goal_tile);
                }
            }
        } else if let Some((target_p, dist)) = best_base {
            let (bx, by) = self.players[target_p].base_tile;
            let own_workers: usize = self
                .units
                .iter()
                .filter(|u| u.alive && u.owner == owner)
                .map(|u| match u.kind {
                    UnitKind::Worker => 1,
                    UnitKind::Plane => u.cargo.iter().filter(|c| c.kind == UnitKind::Worker).count(),
                    UnitKind::Soldier => 0,
                })
                .sum();
            let hold_for_econ = self.sim_time < 12.0 || own_workers < 2;

            if hold_for_econ {
                let d_home = ((own_base.0 as f32 + 0.5 - ux).powi(2)
                    + (own_base.1 as f32 + 0.5 - uy).powi(2))
                .sqrt();
                if d_home > 3.2 {
                    move_goal = Some(own_base);
                }
            } else {
                let bfx = bx as f32 + 0.5;
                let bfy = by as f32 + 0.5;
                let has_los = self.grid.has_line_of_sight_for(ux, uy, bfx, bfy, owner, None);
                if dist <= attack_range + 0.45 && has_los {
                    if self.units[i].decision_cooldown <= 0.0 {
                        self.units[i].decision_cooldown = 6.5;
                        actions.push(SimAction::LogDecision {
                            player_idx: owner,
                            category: DecisionCategory::Combat,
                            message: format!(
                                "Attacking {} base (HP {:.0}/{:.0})",
                                self.players[target_p].short_name(),
                                self.players[target_p].base_hp,
                                self.players[target_p].base_max_hp
                            ),
                        });
                    }
                    if self.units[i].attack_cooldown <= 0.0 {
                        self.units[i].attack_cooldown = 0.72;
                        actions.push(SimAction::DamageBase {
                            player_idx: target_p,
                            attacker_idx: owner,
                            dmg,
                        });
                        actions.push(SimAction::SpawnLaser {
                            x1: ux,
                            y1: uy,
                            x2: bx as f32 + 0.5,
                            y2: by as f32 + 0.5,
                            color: self.players[owner].color,
                            is_turret: false,
                        });
                    }
                    return;
                } else {
                    let cur_tile = (
                        (ux as usize).min(self.grid.width - 1),
                        (uy as usize).min(self.grid.height - 1),
                    );
                    let blocked_by_fort = self
                        .grid
                        .find_path_for(cur_tile, (bx, by), owner)
                        .is_none();
                    let nearby_b = self.find_nearest_enemy_building(owner, ux, uy, target_p);

                    if let Some((b_idx, b_tile, b_dist)) = nearby_b {
                        let bfx = b_tile.0 as f32 + 0.5;
                        let bfy = b_tile.1 as f32 + 0.5;
                        if (blocked_by_fort || b_dist <= attack_range + 0.45)
                            && b_dist <= attack_range + 0.45
                            && self
                                .grid
                                .has_line_of_sight_for(ux, uy, bfx, bfy, owner, Some(b_tile))
                        {
                            if self.units[i].attack_cooldown <= 0.0 {
                                self.units[i].attack_cooldown = 0.72;
                                actions.push(SimAction::DamageBuilding {
                                    building_idx: b_idx,
                                    attacker_idx: owner,
                                    dmg,
                                });
                                actions.push(SimAction::SpawnLaser {
                                    x1: ux,
                                    y1: uy,
                                    x2: bfx,
                                    y2: bfy,
                                    color: self.players[owner].color,
                                    is_turret: false,
                                });
                            }
                            return;
                        } else if blocked_by_fort {
                            move_goal = self.find_adjacent_walkable_tile(b_tile, owner, ux, uy);
                        }
                    }

                    if move_goal.is_none() {
                        if self.units[i].last_target_tag != 3
                            && self.units[i].decision_cooldown <= 0.0
                        {
                            self.units[i].last_target_tag = 3;
                            self.units[i].decision_cooldown = 8.5;
                            actions.push(SimAction::LogDecision {
                                player_idx: owner,
                                category: DecisionCategory::Combat,
                                message: format!(
                                    "Assaulting {} base (d={:.1}, HP {:.0}/{:.0})",
                                    self.players[target_p].short_name(),
                                    dist,
                                    self.players[target_p].base_hp,
                                    self.players[target_p].base_max_hp
                                ),
                            });
                        }
                        move_goal = Some((bx, by));
                    }
                }
            }
        } else if self.units[i].path.is_empty() && self.units[i].repath_timer <= 0.0 {
            self.units[i].repath_timer = 1.2 + self.rng.next_f32() * 1.0;
            move_goal = self.pick_patrol_tile(owner, 7);
        }

        if let Some(goal) = move_goal {
            let cur_tile = (
                (ux as usize).min(self.grid.width - 1),
                (uy as usize).min(self.grid.height - 1),
            );
            if self.units[i].path.is_empty() || self.units[i].repath_timer <= 0.0 {
                self.units[i].repath_timer = 0.65;
                if let Some(path) = self.grid.find_path_for(cur_tile, goal, owner) {
                    self.units[i].path = path;
                }
            }
            self.move_unit_along_path(i, speed, dt);
        } else if !self.units[i].path.is_empty() {
            self.move_unit_along_path(i, speed * 0.65, dt);
        }
    }

    fn find_nearest_enemy_building(
        &self,
        attacker_owner: usize,
        ux: f32,
        uy: f32,
        preferred_owner: usize,
    ) -> Option<(usize, (usize, usize), f32)> {
        let mut best: Option<(usize, (usize, usize), f32, f32)> = None;
        for (idx, b) in self.buildings.iter().enumerate() {
            if !b.alive || b.owner == attacker_owner || !self.players[b.owner].alive {
                continue;
            }
            let bx = b.tile.0 as f32 + 0.5;
            let by = b.tile.1 as f32 + 0.5;
            let d = ((bx - ux).powi(2) + (by - uy).powi(2)).sqrt();
            let mut score = d;
            if b.owner == preferred_owner {
                score *= 0.85;
            }
            if matches!(b.kind, BuildingKind::Turret | BuildingKind::Reactor) {
                score -= 0.4;
            }
            if best.map_or(true, |(_, _, _, bs)| score < bs) {
                best = Some((idx, b.tile, d, score));
            }
        }
        best.map(|(i, t, d, _)| (i, t, d))
    }

    fn find_adjacent_walkable_tile(
        &self,
        target: (usize, usize),
        owner: usize,
        ux: f32,
        uy: f32,
    ) -> Option<(usize, usize)> {
        let mut best: Option<((usize, usize), f32)> = None;
        for dy in -1..=1i32 {
            for dx in -1..=1i32 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = target.0 as i32 + dx;
                let ny = target.1 as i32 + dy;
                if nx < 0 || ny < 0 || nx >= self.grid.width as i32 || ny >= self.grid.height as i32 {
                    continue;
                }
                let tx = nx as usize;
                let ty = ny as usize;
                if !self.grid.is_walkable_for(tx, ty, owner) {
                    continue;
                }
                let d = ((tx as f32 + 0.5 - ux).powi(2) + (ty as f32 + 0.5 - uy).powi(2)).sqrt();
                if best.map_or(true, |(_, bd)| d < bd) {
                    best = Some(((tx, ty), d));
                }
            }
        }
        best.map(|(t, _)| t)
    }

    fn update_plane(&mut self, i: usize, dt: f32, actions: &mut Vec<SimAction>) {
        let owner = self.units[i].owner;
        let ux = self.units[i].x;
        let uy = self.units[i].y;
        let own_base = self.players[owner].base_tile;
        let base_x = own_base.0 as f32 + 0.5;
        let base_y = own_base.1 as f32 + 0.5;
        let speed = 6.2 * self.players[owner].speed_mult;
        self.units[i].decision_cooldown = (self.units[i].decision_cooldown - dt).max(0.0);
        let dist_home = ((ux - base_x).powi(2) + (uy - base_y).powi(2)).sqrt();

        let res = self.units[i].hp < self.units[i].max_hp * PLANE_LOW_HP_RATIO;
        if res && !self.units[i].plane_retreating {
            self.units[i].plane_retreating = true;
            self.units[i].plane_repair_timer = PLANE_REPAIR_DURATION;
            if let PlaneState::Loading {
                mission: PlaneMission::Mining,
                target_x,
                target_y,
                ..
            }
            | PlaneState::InTransit {
                mission: PlaneMission::Mining,
                target_x,
                target_y,
            } = self.units[i].plane_state
            {
                actions.push(SimAction::MarkDangerZone {
                    player_idx: owner,
                    x: target_x,
                    y: target_y,
                });
            }
            if !self.units[i].cargo.is_empty() {
                let mission = match self.units[i].plane_state {
                    PlaneState::Loading { mission, .. }
                    | PlaneState::InTransit { mission, .. } => mission,
                    _ => PlaneMission::Assault,
                };
                let (drop_x, drop_y) = if dist_home <= 2.5 {
                    (base_x, base_y)
                } else {
                    (ux, uy)
                };
                actions.push(SimAction::UnloadPlane {
                    plane_idx: i,
                    tx: drop_x,
                    ty: drop_y,
                    mission,
                });
                actions.push(SimAction::LogDecision {
                    player_idx: owner,
                    category: DecisionCategory::Transport,
                    message: format!(
                        "Plane low HP, emergency drop & retreat/repair ({:.0}s)",
                        PLANE_REPAIR_DURATION
                    ),
                });
            } else {
                actions.push(SimAction::LogDecision {
                    player_idx: owner,
                    category: DecisionCategory::Transport,
                    message: format!(
                        "Plane low HP, retreating for repair ({:.0}s)",
                        PLANE_REPAIR_DURATION
                    ),
                });
            }
            self.units[i].plane_state = if dist_home <= 2.2 {
                PlaneState::Idle
            } else {
                PlaneState::Returning
            };
        }

        if self.units[i].plane_retreating {
            self.units[i].plane_repair_timer = (self.units[i].plane_repair_timer - dt).max(0.0);
            if dist_home <= 2.5 {
                let max_hp = self.units[i].max_hp;
                self.units[i].hp = (self.units[i].hp + max_hp * PLANE_REPAIR_RATE * dt).min(max_hp);
                if self.units[i].hp >= max_hp * PLANE_SAFE_HP_RATIO
                    && self.units[i].plane_repair_timer <= 0.0
                {
                    self.units[i].plane_retreating = false;
                    let pct = (self.units[i].hp / max_hp) * 100.0;
                    actions.push(SimAction::LogDecision {
                        player_idx: owner,
                        category: DecisionCategory::Transport,
                        message: format!("Plane repaired (HP {:.0}%), ready for missions", pct),
                    });
                }
            }
        }

        match self.units[i].plane_state {
            PlaneState::Idle => {
                if self.units[i].plane_retreating {
                    if dist_home > 2.2 {
                        self.units[i].plane_state = PlaneState::Returning;
                    }
                    return;
                }

                let mut near_soldiers = 0usize;
                let mut near_workers = 0usize;
                let mut total_workers = 0usize;
                for (j, other) in self.units.iter().enumerate() {
                    if j == i || !other.alive || other.owner != owner {
                        continue;
                    }
                    if other.kind == UnitKind::Worker {
                        total_workers += 1;
                    }
                    let d = ((other.x - base_x).powi(2) + (other.y - base_y).powi(2)).sqrt();
                    if d < 11.0 {
                        match other.kind {
                            UnitKind::Soldier => near_soldiers += 1,
                            UnitKind::Worker => near_workers += 1,
                            UnitKind::Plane => {}
                        }
                    }
                }

                let mut closest_enemy: Option<(usize, f32)> = None;
                for p in &self.players {
                    if !p.alive || p.id == owner {
                        continue;
                    }
                    let bx = p.base_tile.0 as f32 + 0.5;
                    let by = p.base_tile.1 as f32 + 0.5;
                    let d = ((bx - base_x).powi(2) + (by - base_y).powi(2)).sqrt();
                    if closest_enemy.map_or(true, |(_, bd)| d < bd) {
                        closest_enemy = Some((p.id, d));
                    }
                }

                let prefer_assault = match self.players[owner].custom_air_mode {
                    TppAirMode::Assault => near_soldiers >= 2 && closest_enemy.is_some(),
                    TppAirMode::Mining => false,
                    TppAirMode::Auto => {
                        self.cycle_timer >= 14.0
                            && near_soldiers >= self.players[owner].profile.assault_min_soldiers
                            && near_soldiers >= near_workers.saturating_sub(2)
                    }
                };

                // First check if distant returning/full workers need a ride back to base
                let max_carry = 22.0 * self.players[owner].carry_mult;
                let reserved_pickups: Vec<(f32, f32)> = self
                    .units
                    .iter()
                    .enumerate()
                    .filter_map(|(j, other)| {
                        if j == i
                            || !other.alive
                            || other.owner != owner
                            || other.kind != UnitKind::Plane
                        {
                            return None;
                        }
                        match other.plane_state {
                            PlaneState::Loading {
                                mission: PlaneMission::Pickup,
                                target_x,
                                target_y,
                                ..
                            }
                            | PlaneState::InTransit {
                                mission: PlaneMission::Pickup,
                                target_x,
                                target_y,
                            } => Some((target_x, target_y)),
                            _ => None,
                        }
                    })
                    .collect();
                let mut pickup_candidate: Option<(f32, f32, f32)> = None;
                let reserve_r_sq = PLANE_RESERVE_RADIUS * PLANE_RESERVE_RADIUS;
                for (j, other) in self.units.iter().enumerate() {
                    if j == i
                        || !other.alive
                        || other.owner != owner
                        || other.kind != UnitKind::Worker
                    {
                        continue;
                    }
                    let d_home =
                        ((other.x - base_x).powi(2) + (other.y - base_y).powi(2)).sqrt();
                    let needs_ride =
                        d_home >= 8.0 && (other.worker_state == WorkerState::Returning || other.carrying >= max_carry * 0.65);
                    if !needs_ride {
                        continue;
                    }
                    if reserved_pickups.iter().any(|&(rx, ry)| {
                        (other.x - rx).powi(2) + (other.y - ry).powi(2) < reserve_r_sq
                    }) {
                        continue;
                    }
                    let d_plane = ((other.x - ux).powi(2) + (other.y - uy).powi(2)).sqrt();
                    let score = other.carrying * 2.0 + d_home - d_plane * 0.4;
                    if pickup_candidate.map_or(true, |(_, _, bs)| score > bs) {
                        pickup_candidate = Some((other.x, other.y, score));
                    }
                }
                if !prefer_assault {
                    if let Some((px, py, _)) = pickup_candidate {
                        self.units[i].plane_state = PlaneState::InTransit {
                            mission: PlaneMission::Pickup,
                            target_x: px,
                            target_y: py,
                        };
                        if self.units[i].decision_cooldown <= 0.0 {
                            self.units[i].decision_cooldown = 5.0;
                            actions.push(SimAction::LogDecision {
                                player_idx: owner,
                                category: DecisionCategory::Transport,
                                message: format!(
                                    "Plane dispatched Pickup shuttle -> ({:.0},{:.0})",
                                    px, py
                                ),
                            });
                        }
                        return;
                    }
                }

                if prefer_assault {
                    if let Some((enemy_id, enemy_dist)) = closest_enemy {
                        if enemy_dist >= 9.0 {
                            let (ebx, eby) = self.players[enemy_id].base_tile;
                            let dx = ebx as f32 + 0.5 - base_x;
                            let dy = eby as f32 + 0.5 - base_y;
                            let len = (dx * dx + dy * dy).sqrt().max(1.0);
                            let drop_x = (ebx as f32 + 0.5) - (dx / len) * 4.2;
                            let drop_y = (eby as f32 + 0.5) - (dy / len) * 4.2;
                            self.units[i].plane_state = PlaneState::Loading {
                                mission: PlaneMission::Assault,
                                target_x: drop_x.clamp(2.0, self.grid.width as f32 - 2.0),
                                target_y: drop_y.clamp(2.0, self.grid.height as f32 - 2.0),
                                wait_timer: 9.0,
                            };
                            if self.units[i].decision_cooldown <= 0.0 {
                                self.units[i].decision_cooldown = 5.0;
                                actions.push(SimAction::LogDecision {
                                    player_idx: owner,
                                    category: DecisionCategory::Transport,
                                    message: format!(
                                        "Plane queued Assault airlift -> {}",
                                        self.players[enemy_id].short_name()
                                    ),
                                });
                            }
                            return;
                        }
                    }
                }

                if total_workers >= 3 && near_workers >= 2 && self.cycle_timer >= 5.0 {
                    let reserved: Vec<(f32, f32)> = self
                        .units
                        .iter()
                        .enumerate()
                        .filter_map(|(j, other)| {
                            if j == i
                                || !other.alive
                                || other.owner != owner
                                || other.kind != UnitKind::Plane
                            {
                                return None;
                            }
                            match other.plane_state {
                                PlaneState::Loading {
                                    mission: PlaneMission::Mining,
                                    target_x,
                                    target_y,
                                    ..
                                }
                                | PlaneState::InTransit {
                                    mission: PlaneMission::Mining,
                                    target_x,
                                    target_y,
                                } => Some((target_x, target_y)),
                                _ => None,
                            }
                        })
                        .collect();
                    if let Some((rx, ry)) =
                        self.find_distant_rich_tile(owner, base_x, base_y, &reserved)
                    {
                        let drop_x = rx as f32 + 0.5;
                        let drop_y = ry as f32 + 0.5;
                        self.units[i].plane_state = PlaneState::Loading {
                            mission: PlaneMission::Mining,
                            target_x: drop_x,
                            target_y: drop_y,
                            wait_timer: 8.5,
                        };
                        if self.units[i].decision_cooldown <= 0.0 {
                            self.units[i].decision_cooldown = 5.0;
                            actions.push(SimAction::LogDecision {
                                player_idx: owner,
                                category: DecisionCategory::Transport,
                                message: format!(
                                    "Plane queued Mining shuttle -> ({},{}) [reserved]",
                                    rx, ry
                                ),
                            });
                        }
                        return;
                    }
                }

                if dist_home > 2.5 {
                    self.units[i].plane_state = PlaneState::Returning;
                }
            }
            PlaneState::Loading {
                mission,
                target_x,
                target_y,
                wait_timer,
            } => {
                let new_timer = wait_timer - dt;
                let cargo_len = self.units[i].cargo.len();

                if mission == PlaneMission::Mining && self.cycle_timer < 5.0 {
                    if cargo_len > 0 {
                        actions.push(SimAction::UnloadPlane {
                            plane_idx: i,
                            tx: base_x,
                            ty: base_y,
                            mission: PlaneMission::Pickup,
                        });
                    }
                    self.units[i].plane_state = PlaneState::Idle;
                    return;
                }

                if cargo_len >= PLANE_CAPACITY {
                    self.units[i].plane_state = PlaneState::InTransit {
                        mission,
                        target_x,
                        target_y,
                    };
                    actions.push(SimAction::LogDecision {
                        player_idx: owner,
                        category: DecisionCategory::Transport,
                        message: format!(
                            "Plane full ({}/{}), launching to ({:.0},{:.0})",
                            cargo_len, PLANE_CAPACITY, target_x, target_y
                        ),
                    });
                    return;
                }

                let mut candidate: Option<(usize, f32, f32)> = None;
                for (j, other) in self.units.iter().enumerate() {
                    if j == i || !other.alive || other.owner != owner {
                        continue;
                    }
                    let matches = match (mission, other.kind) {
                        (PlaneMission::Assault, UnitKind::Soldier) => true,
                        (PlaneMission::Mining, UnitKind::Worker) => true,
                        (PlaneMission::Pickup, UnitKind::Worker) => true,
                        _ => false,
                    };
                    if !matches {
                        continue;
                    }
                    if mission == PlaneMission::Mining && other.carrying > 12.0 {
                        continue;
                    }
                    let d_plane = ((other.x - ux).powi(2) + (other.y - uy).powi(2)).sqrt();
                    let d_target =
                        ((other.x - target_x).powi(2) + (other.y - target_y).powi(2)).sqrt();
                    if mission == PlaneMission::Pickup {
                        let d_home =
                            ((other.x - base_x).powi(2) + (other.y - base_y).powi(2)).sqrt();
                        if d_home < 7.0 || d_plane > 8.0 {
                            continue;
                        }
                        let score = d_plane - other.carrying * 0.5;
                        if candidate.map_or(true, |(_, _, bs)| score < bs) {
                            candidate = Some((j, d_plane, score));
                        }
                    } else {
                        let score = d_plane
                            + if other.kind == UnitKind::Worker {
                                other.carrying * 0.35
                            } else {
                                0.0
                            };
                        if d_plane < 12.0 && d_target > 6.5 {
                            if candidate.map_or(true, |(_, _, bs)| score < bs) {
                                candidate = Some((j, d_plane, score));
                            }
                        }
                    }
                }

                if let Some((cand_idx, d_plane, _)) = candidate {
                    let cx = self.units[cand_idx].x;
                    let cy = self.units[cand_idx].y;
                    self.fly_towards(i, cx, cy, speed, dt);
                    if d_plane <= 1.25 {
                        actions.push(SimAction::BoardUnit {
                            plane_idx: i,
                            passenger_idx: cand_idx,
                        });
                    }
                    self.units[i].plane_state = PlaneState::Loading {
                        mission,
                        target_x,
                        target_y,
                        wait_timer: new_timer,
                    };
                } else if mission == PlaneMission::Pickup && cargo_len > 0 {
                    // Loaded returning workers -> fly straight home to unload & deposit
                    self.units[i].plane_state = PlaneState::InTransit {
                        mission: PlaneMission::Pickup,
                        target_x: base_x,
                        target_y: base_y,
                    };
                    actions.push(SimAction::LogDecision {
                        player_idx: owner,
                        category: DecisionCategory::Transport,
                        message: format!(
                            "Plane returning {}/{} workers to base",
                            cargo_len, PLANE_CAPACITY
                        ),
                    });
                } else if mission == PlaneMission::Pickup && new_timer <= 0.0 {
                    self.units[i].plane_state = PlaneState::Returning;
                } else if cargo_len >= 2 {
                    self.units[i].plane_state = PlaneState::InTransit {
                        mission,
                        target_x,
                        target_y,
                    };
                    actions.push(SimAction::LogDecision {
                        player_idx: owner,
                        category: DecisionCategory::Transport,
                        message: format!(
                            "Plane launching with {}/{} -> ({:.0},{:.0})",
                            cargo_len, PLANE_CAPACITY, target_x, target_y
                        ),
                    });
                } else if cargo_len == 1 && mission == PlaneMission::Assault && new_timer <= 0.0 {
                    self.units[i].plane_state = PlaneState::InTransit {
                        mission,
                        target_x,
                        target_y,
                    };
                    actions.push(SimAction::LogDecision {
                        player_idx: owner,
                        category: DecisionCategory::Transport,
                        message: format!(
                            "Plane urgent Assault 1/{} -> ({:.0},{:.0})",
                            PLANE_CAPACITY, target_x, target_y
                        ),
                    });
                } else if new_timer <= 0.0 {
                    if cargo_len > 0 {
                        actions.push(SimAction::UnloadPlane {
                            plane_idx: i,
                            tx: base_x,
                            ty: base_y,
                            mission,
                        });
                        actions.push(SimAction::LogDecision {
                            player_idx: owner,
                            category: DecisionCategory::Transport,
                            message: format!(
                                "Plane aborted {:?} ({}/{}), unloaded at base",
                                mission, cargo_len, PLANE_CAPACITY
                            ),
                        });
                    }
                    self.units[i].plane_state = PlaneState::Idle;
                } else {
                    self.fly_towards(i, base_x, base_y, speed * 0.7, dt);
                    self.units[i].plane_state = PlaneState::Loading {
                        mission,
                        target_x,
                        target_y,
                        wait_timer: new_timer,
                    };
                }
            }
            PlaneState::InTransit {
                mission,
                target_x,
                target_y,
            } => {
                let dist = self.fly_towards(i, target_x, target_y, speed, dt);
                let d_target_home =
                    ((target_x - base_x).powi(2) + (target_y - base_y).powi(2)).sqrt();
                if mission == PlaneMission::Pickup && d_target_home > 3.0 {
                    // Arrived at distant workers -> switch to Loading to pick them up
                    if dist < 2.5 {
                        self.units[i].plane_state = PlaneState::Loading {
                            mission: PlaneMission::Pickup,
                            target_x: base_x,
                            target_y: base_y,
                            wait_timer: 5.5,
                        };
                    }
                } else if dist < 1.0 {
                    actions.push(SimAction::UnloadPlane {
                        plane_idx: i,
                        tx: target_x,
                        ty: target_y,
                        mission,
                    });
                    self.units[i].plane_state = PlaneState::Returning;
                }
            }
            PlaneState::Returning => {
                if !self.units[i].plane_retreating
                    && self.units[i].cargo.len() < PLANE_CAPACITY
                    && dist_home >= 8.0
                {
                    let max_carry = 22.0 * self.players[owner].carry_mult;
                    if let Some((j, wx, wy, d_plane)) = self
                        .units
                        .iter()
                        .enumerate()
                        .filter_map(|(j, other)| {
                            if j == i
                                || !other.alive
                                || other.owner != owner
                                || other.kind != UnitKind::Worker
                            {
                                return None;
                            }
                            let d_h = ((other.x - base_x).powi(2) + (other.y - base_y).powi(2)).sqrt();
                            let d_p = ((other.x - ux).powi(2) + (other.y - uy).powi(2)).sqrt();
                            if d_h >= 8.0
                                && d_p < 5.0
                                && (other.worker_state == WorkerState::Returning
                                    || other.carrying >= max_carry * 0.7)
                            {
                                Some((j, other.x, other.y, d_p))
                            } else {
                                None
                            }
                        })
                        .min_by(|a, b| a.3.partial_cmp(&b.3).unwrap_or(std::cmp::Ordering::Equal))
                    {
                        self.fly_towards(i, wx, wy, speed, dt);
                        if d_plane <= 1.25 {
                            actions.push(SimAction::BoardUnit {
                                plane_idx: i,
                                passenger_idx: j,
                            });
                        }
                        return;
                    }
                }
                let dist = self.fly_towards(i, base_x, base_y, speed, dt);
                if dist < 2.2 {
                    if !self.units[i].cargo.is_empty() {
                        actions.push(SimAction::UnloadPlane {
                            plane_idx: i,
                            tx: base_x,
                            ty: base_y,
                            mission: PlaneMission::Pickup,
                        });
                    }
                    self.units[i].plane_state = PlaneState::Idle;
                }
            }
        }
    }

    fn resolve_cycle(&mut self) {
        let cycle = self.cycle_number;
        let quota = self.cycle_quota;
        let bonus_min = (quota * 0.5).max(40.0);

        self.push_log(
            format!("=== CYCLE {} TRIBUTE (Quota: {:.0}) ===", cycle, quota),
            Color::from_rgba(255, 225, 110, 255),
        );

        let mut to_eliminate = Vec::new();
        let mut to_reward: Vec<(usize, f32)> = Vec::new();
        let mut any_paid = false;

        for p_idx in 0..self.players.len() {
            if !self.players[p_idx].alive {
                continue;
            }

            if self.players[p_idx].resources < quota {
                let have = self.players[p_idx].resources;
                self.push_decision(
                    p_idx,
                    DecisionCategory::Tribute,
                    format!("Missed C{} quota ({:.0}/{:.0}) -> ELIMINATED", cycle, have, quota),
                );
                to_eliminate.push((p_idx, have));
            } else {
                self.players[p_idx].resources -= quota;
                self.players[p_idx].total_tribute_sent += quota;
                any_paid = true;

                let surplus = self.players[p_idx].resources;
                let threshold = bonus_min
                    + self.players[p_idx]
                        .custom_bonus_override
                        .unwrap_or(self.players[p_idx].profile.bonus_threshold_extra);

                if surplus >= threshold {
                    self.players[p_idx].resources -= bonus_min;
                    self.players[p_idx].total_tribute_sent += bonus_min;
                    self.push_decision(
                        p_idx,
                        DecisionCategory::Tribute,
                        format!(
                            "Paid C{} quota {:.0} + bonus {:.0} (surplus {:.0})",
                            cycle, quota, bonus_min, surplus
                        ),
                    );
                    to_reward.push((p_idx, bonus_min));
                } else {
                    self.push_decision(
                        p_idx,
                        DecisionCategory::Tribute,
                        format!(
                            "Paid C{} quota {:.0}, skipped bonus ({:.0}<{:.0})",
                            cycle, quota, surplus, threshold
                        ),
                    );
                }
            }
        }

        for (p_idx, had) in to_eliminate {
            let reason = format!("Missed C{} Quota ({:.0}/{:.0})", cycle, had, quota);
            self.eliminate_player(p_idx, &reason);
        }

        if any_paid && to_reward.is_empty() {
            self.queue_sfx(SfxKind::CyclePaid);
        }

        for (p_idx, extra_sent) in to_reward {
            self.grant_unique_reward(p_idx, extra_sent);
        }

        self.cycle_number += 1;
        self.cycle_timer = self.cycle_duration;
        self.cycle_quota += self.cycle_quota_step;

        self.check_winner();
    }

    fn grant_unique_reward(&mut self, p_idx: usize, extra_sent: f32) {
        let (w_counts, _, _) = self.count_units();
        let has_workers = w_counts[p_idx] > 0;
        let all = RewardKind::all();
        let unowned: Vec<RewardKind> = all
            .iter()
            .copied()
            .filter(|r| {
                !self.players[p_idx].rewards.contains(r)
                    && (has_workers || *r != RewardKind::TerraEnricher)
            })
            .collect();

        let reward = if !unowned.is_empty() {
            unowned[self.rng.range_usize(0, unowned.len())]
        } else if !has_workers || self.rng.next_f32() < 0.5 {
            RewardKind::OrbitalDrop
        } else {
            RewardKind::TerraEnricher
        };

        let (bx, by) = self.players[p_idx].base_tile;
        let pname = self.players[p_idx].name.clone();

        match reward {
            RewardKind::HyperDrills => {
                self.players[p_idx].mining_mult *= 1.45;
                self.players[p_idx].carry_mult *= 1.5;
            }
            RewardKind::AegisArmor => {
                self.players[p_idx].hp_mult *= 1.4;
                let old_base_max = self.players[p_idx].base_max_hp;
                self.players[p_idx].base_max_hp = old_base_max * 1.4;
                self.players[p_idx].base_hp = (self.players[p_idx].base_hp + old_base_max * 0.4)
                    .min(self.players[p_idx].base_max_hp);
                for u in &mut self.units {
                    if u.alive && u.owner == p_idx {
                        let old_max = u.max_hp;
                        u.max_hp = old_max * 1.4;
                        u.hp = (u.hp + old_max * 0.4).min(u.max_hp);
                    }
                }
            }
            RewardKind::PlasmaRifles => {
                self.players[p_idx].dmg_mult *= 1.5;
            }
            RewardKind::IonThrusters => {
                self.players[p_idx].speed_mult *= 1.35;
            }
            RewardKind::OrbitalDrop => {
                let hm = self.players[p_idx].hp_mult;
                for k in [UnitKind::Soldier, UnitKind::Soldier, UnitKind::Worker] {
                    let ox = (self.rng.next_f32() - 0.5) * 1.4;
                    let oy = (self.rng.next_f32() - 0.5) * 1.4;
                    self.units.push(Self::make_unit(
                        p_idx,
                        k,
                        (bx as f32 + 0.5 + ox).clamp(0.5, self.grid.width as f32 - 0.5),
                        (by as f32 + 0.5 + oy).clamp(0.5, self.grid.height as f32 - 0.5),
                        hm * 1.15,
                    ));
                }
            }
            RewardKind::TerraEnricher => {
                // Boost extraction efficiency instead of resetting depleted tiles to 100/100
                self.players[p_idx].mining_mult *= 1.15;
                self.players[p_idx].carry_mult *= 1.15;
            }
        }

        if !self.players[p_idx].rewards.contains(&reward) {
            self.players[p_idx].rewards.push(reward);
        }

        self.effects.push(VisualEffect::Ring {
            x: bx as f32 + 0.5,
            y: by as f32 + 0.5,
            max_radius: 4.5,
            color: GOLD,
            ttl: 0.9,
            max_ttl: 0.9,
        });

        self.push_log(
            format!("{} sent +{:.0} extra -> [{}]", pname, extra_sent, reward.name()),
            GOLD,
        );
        self.push_decision(
            p_idx,
            DecisionCategory::Tribute,
            format!("Unlocked reward [{}]", reward.name()),
        );
        self.queue_sfx(SfxKind::Reward);
    }

    fn eliminate_player(&mut self, p_idx: usize, reason: &str) {
        if !self.players[p_idx].alive {
            return;
        }
        self.players[p_idx].alive = false;
        self.players[p_idx].base_hp = 0.0;
        self.players[p_idx].eliminated_reason = reason.to_string();

        let (bx, by) = self.players[p_idx].base_tile;
        let col = self.players[p_idx].color;
        let name = self.players[p_idx].name.clone();

        self.effects.push(VisualEffect::Ring {
            x: bx as f32 + 0.5,
            y: by as f32 + 0.5,
            max_radius: 5.0,
            color: col,
            ttl: 1.0,
            max_ttl: 1.0,
        });

        for u in &mut self.units {
            if u.owner == p_idx && u.alive {
                u.alive = false;
            }
        }
        for b in &mut self.buildings {
            if b.owner == p_idx && b.alive {
                b.alive = false;
                self.grid.set_occupant(b.tile.0, b.tile.1, TileOccupant::Empty);
            }
        }

        self.push_log(format!("{} ELIMINATED ({})", name, reason), col);
        self.queue_sfx(SfxKind::Eliminated);
    }

    fn check_winner(&mut self) {
        let alive: Vec<usize> = self
            .players
            .iter()
            .filter(|p| p.alive)
            .map(|p| p.id)
            .collect();
        if alive.len() == 1 && !self.winner_announced {
            let winner_id = alive[0];
            let winner_name = self.players[winner_id].name.clone();
            self.winner_announced = true;
            self.winner = Some(format!("{} WINS THE ARENA!", winner_name));
            self.queue_sfx(SfxKind::Victory);

            let mut converted = 0usize;
            for b in &mut self.buildings {
                if b.alive
                    && b.owner == winner_id
                    && matches!(b.kind, BuildingKind::Reactor | BuildingKind::Turret)
                {
                    b.kind = BuildingKind::House;
                    b.max_hp = HOUSE_HP;
                    b.hp = HOUSE_HP;
                    b.powered = false;
                    b.attack_cooldown = 0.0;
                    self.grid.set_occupant(
                        b.tile.0,
                        b.tile.1,
                        TileOccupant::Building {
                            owner: winner_id,
                            kind: BuildingKind::House,
                        },
                    );
                    converted += 1;
                }
            }
            self.players[winner_id].power_produced = 0;
            self.players[winner_id].power_used = 0;

            self.push_log(
                format!(
                    "VICTORY: {} is the last AI standing! (continues)",
                    winner_name
                ),
                Color::from_rgba(120, 255, 140, 255),
            );
            if converted > 0 {
                self.push_decision(
                    winner_id,
                    DecisionCategory::Build,
                    format!(
                        "Peace era: converted {} Reactor(s)/Turret(s) into Houses",
                        converted
                    ),
                );
            }
        } else if alive.is_empty() && !self.winner_announced {
            self.winner_announced = true;
            self.winner = Some("MUTUAL ANNIHILATION (DRAW)".to_string());
            self.queue_sfx(SfxKind::Eliminated);
            self.push_log(
                "All AIs were eliminated simultaneously!".to_string(),
                Color::from_rgba(255, 120, 120, 255),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_state(map_size: usize, num_players: usize) -> GameState {
        let mut grid = Grid {
            width: map_size,
            height: map_size,
            resources: vec![MAX_TILE_RESOURCE; map_size * map_size],
            rocks: vec![false; map_size * map_size],
            occupants: vec![TileOccupant::Empty; map_size * map_size],
        };
        let _ = &mut grid;
        let mut players = Vec::new();
        for i in 0..num_players {
            let base_tile = if i == 0 { (4, 4) } else { (map_size - 5, map_size - 5) };
            let profile = faction_profile(i);
            players.push(Player {
                id: i,
                faction_id: i,
                profile,
                name: profile.name.to_string(),
                color: profile.color,
                personality: profile.personality,
                alive: true,
                eliminated_reason: String::new(),
                base_tile,
                base_hp: 500.0,
                base_max_hp: 500.0,
                base_damage_timer: 0.0,
                resources: 150.0,
                total_mined: 0.0,
                total_tribute_sent: 0.0,
                build_cooldown: 0.0,
                fort_cooldown: 0.0,
                emergency_worker_cooldown: 0.0,
                plane_rebuild_cooldown: 0.0,
                urgent_logged_cycle: 0,
                last_base_hp_alert: 100,
                rewards: Vec::new(),
                mining_mult: 1.0,
                carry_mult: 1.0,
                hp_mult: 1.0,
                dmg_mult: 1.0,
                speed_mult: 1.0,
                power_produced: 0,
                power_used: 0,
                house_income_rate: 0.0,
                mining_danger_zones: Vec::new(),
                custom_script: None,
                custom_air_mode: TppAirMode::Auto,
                custom_bonus_override: None,
            });
        }
        let (q, step) = quota_for_map(map_size);
        let initial_roster: Vec<(usize, Option<Arc<TppScript>>)> =
            (0..num_players).map(|i| (i, None)).collect();
        GameState {
            seed: 1,
            initial_roster,
            rng: SeededRng::new(1),
            grid,
            players,
            units: Vec::new(),
            buildings: Vec::new(),
            effects: Vec::new(),
            logs: VecDeque::new(),
            event_scroll: 0,
            event_scrollbar_drag: false,
            event_copy_timer: 0.0,
            sfx_queue: Vec::new(),
            emit_sfx: false,
            log_window: LogWindowHandle::detached(),
            sim_time: 20.0,
            last_combat_time: 20.0,
            sim_accumulator: 0.0,
            cycle_number: 2,
            cycle_timer: 5.0, // urgent_tribute = true
            cycle_duration: BASE_CYCLE_DURATION,
            cycle_quota: q,
            cycle_quota_step: step,
            sim_speed: 1.0,
            paused: false,
            winner: None,
            winner_announced: false,
            cam_x: 0.0,
            cam_y: 0.0,
            tile_px: 16.0,
            dragging: false,
            last_mouse: (0.0, 0.0),
        }
    }

    #[test]
    fn truncate_chars_handles_cyrillic() {
        let s = "Привет, мир! Это длинная строка";
        let t = truncate_chars(s, 10);
        assert_eq!(t.chars().count(), 10);
        assert!(t.ends_with("..."));
    }

    #[test]
    fn plane_low_hp_blocks_boarding_until_repaired_and_timer_expires() {
        let mut st = test_state(28, 2);
        let (bx, by) = st.players[0].base_tile;
        let mut plane = GameState::make_unit(0, UnitKind::Plane, bx as f32 + 0.5, by as f32 + 0.5, 1.0);
        plane.hp = plane.max_hp * 0.2;
        st.units.push(plane);
        st.units.push(GameState::make_unit(0, UnitKind::Soldier, bx as f32 + 0.6, by as f32 + 0.6, 1.0));
        st.units.push(GameState::make_unit(0, UnitKind::Soldier, bx as f32 + 0.7, by as f32 + 0.6, 1.0));

        // First step triggers retreat/repair and must NOT switch to Loading.
        st.step_simulation(0.1);
        assert!(st.units[0].plane_retreating);
        assert!(matches!(st.units[0].plane_state, PlaneState::Idle));
        assert!(st.units[0].cargo.is_empty());

        // Even after HP climbs above 75% early, flag stays set until repair timer expires.
        st.units[0].hp = st.units[0].max_hp * 0.9;
        st.step_simulation(1.0);
        assert!(st.units[0].plane_retreating);
        assert!(matches!(st.units[0].plane_state, PlaneState::Idle));

        // Once timer expires and HP >= 75%, retreat flag clears.
        st.units[0].plane_repair_timer = 0.05;
        st.step_simulation(0.1);
        assert!(!st.units[0].plane_retreating);
    }

    #[test]
    fn plane_mining_targets_are_reserved() {
        let mut st = test_state(38, 2);
        st.cycle_timer = 20.0; // outside last-5s quota lock
        let (bx, by) = st.players[0].base_tile;
        for _ in 0..2 {
            st.units.push(GameState::make_unit(0, UnitKind::Plane, bx as f32 + 0.5, by as f32 + 0.5, 1.0));
        }
        for _ in 0..4 {
            st.units.push(GameState::make_unit(0, UnitKind::Worker, bx as f32 + 0.7, by as f32 + 0.5, 1.0));
        }

        st.step_simulation(0.05);
        let t0 = match st.units[0].plane_state {
            PlaneState::Loading { mission: PlaneMission::Mining, target_x, target_y, .. } => (target_x, target_y),
            other => panic!("expected plane 0 mining loading, got {:?}", other),
        };
        let t1 = match st.units[1].plane_state {
            PlaneState::Loading { mission: PlaneMission::Mining, target_x, target_y, .. } => (target_x, target_y),
            other => panic!("expected plane 1 mining loading, got {:?}", other),
        };
        let d = ((t0.0 - t1.0).powi(2) + (t0.1 - t1.1).powi(2)).sqrt();
        assert!(d >= PLANE_RESERVE_RADIUS, "reserved mining targets too close: d={}", d);
    }

    #[test]
    fn emergency_defender_respects_urgent_reserve_unless_critical() {
        // 1v1 near base, base NOT losing HP, urgent reserve active -> must NOT spend below reserve.
        let mut st = test_state(28, 2);
        let (bx, by) = st.players[0].base_tile;
        st.players[0].resources = 110.0; // below quota=120 / urgent reserve=126
        for _ in 0..5 {
            st.units.push(GameState::make_unit(0, UnitKind::Worker, bx as f32 + 0.5, by as f32 + 0.5, 1.0));
        }
        st.units.push(GameState::make_unit(0, UnitKind::Soldier, bx as f32 + 1.5, by as f32 + 0.5, 1.0));
        st.units.push(GameState::make_unit(1, UnitKind::Soldier, bx as f32 + 5.5, by as f32 + 0.5, 1.0));

        st.update_ai_production(0.05);
        assert_eq!(st.count_units().1[0], 1, "should not buy emergency defender in 1v1");

        // Now heavily outnumbered (3v1 within <10 tiles) -> allowed to spend below Urgent reserve.
        let extra_enemy_idx = st.units.len();
        st.units.push(GameState::make_unit(1, UnitKind::Soldier, bx as f32 + 6.5, by as f32 + 0.5, 1.0));
        let extra_enemy_idx2 = st.units.len();
        st.units.push(GameState::make_unit(1, UnitKind::Soldier, bx as f32 + 6.0, by as f32 + 1.5, 1.0));
        st.update_ai_production(0.05);
        assert_eq!(st.count_units().1[0], 2, "should buy emergency defender when heavily outnumbered");

        // Remove the extra enemies (now 1v2 in our favor), reset cooldown, but base actively losing HP
        // -> still allowed to spend below Urgent reserve.
        st.units[extra_enemy_idx].alive = false;
        st.units[extra_enemy_idx2].alive = false;
        st.players[0].build_cooldown = 0.0;
        st.players[0].base_damage_timer = 3.0;
        st.update_ai_production(0.05);
        assert_eq!(st.count_units().1[0], 3, "should buy emergency defender when base loses HP");
    }

    #[test]
    fn aegis_armor_heals_40_percent_of_old_max_hp() {
        let mut st = test_state(28, 2);
        st.players[0].base_hp = 100.0;
        st.players[0].base_max_hp = 500.0;
        st.players[0].rewards = vec![
            RewardKind::HyperDrills,
            RewardKind::PlasmaRifles,
            RewardKind::OrbitalDrop,
            RewardKind::TerraEnricher,
            RewardKind::IonThrusters,
        ];
        st.grant_unique_reward(0, 60.0);
        assert!((st.players[0].base_max_hp - 700.0).abs() < 0.01);
        assert!((st.players[0].base_hp - 300.0).abs() < 0.01);
    }

    #[test]
    fn wall_blocks_enemy_projectiles_and_door_allows_owner_only() {
        let mut st = test_state(20, 2);
        assert!(st.place_building(0, BuildingKind::Wall, (5, 5)));
        assert!(st.place_building(0, BuildingKind::Door, (5, 6)));

        // Owner passes through own door, blocked by wall
        assert!(st.grid.is_walkable_for(5, 6, 0));
        assert!(!st.grid.is_walkable_for(5, 5, 0));
        // Enemy blocked by both wall and door
        assert!(!st.grid.is_walkable_for(5, 6, 1));
        assert!(!st.grid.is_walkable_for(5, 5, 1));

        // Enemy projectile blocked by wall, friendly projectile passes
        assert!(!st.grid.has_line_of_sight_for(3.5, 5.5, 7.5, 5.5, 1, None));
        assert!(st.grid.has_line_of_sight_for(3.5, 5.5, 7.5, 5.5, 0, None));
    }

    #[test]
    fn turret_requires_reactor_power_to_fire() {
        let mut st = test_state(20, 2);
        assert!(st.place_building(0, BuildingKind::Turret, (5, 5)));
        st.units.push(GameState::make_unit(1, UnitKind::Soldier, 7.5, 5.5, 1.0));
        let start_hp = st.units[0].hp;

        // No reactor -> turret stays offline and does not fire
        st.step_simulation(0.1);
        assert!(!st.buildings[0].powered);
        assert!((st.units[0].hp - start_hp).abs() < 0.01);

        // Add reactor -> turret powers on and damages enemy
        assert!(st.place_building(0, BuildingKind::Reactor, (4, 5)));
        st.step_simulation(0.1);
        assert!(st.buildings[0].powered);
        assert!(st.units[0].hp < start_hp);
    }

    #[test]
    fn simulation_continues_after_victory() {
        let mut st = test_state(20, 2);
        st.players[1].alive = false;
        st.check_winner();
        assert!(st.winner.is_some());
        let log_count = st.logs.len();
        let t0 = st.sim_time;

        // Simulation must keep advancing and not duplicate the victory log
        st.advance_simulation(0.05);
        assert!(st.sim_time > t0);
        assert_eq!(st.logs.len(), log_count);
    }

    #[test]
    fn mining_drop_workers_seek_resources_even_with_partial_cargo() {
        let mut st = test_state(28, 2);
        let mut plane = GameState::make_unit(0, UnitKind::Plane, 15.5, 15.5, 1.0);
        plane.cargo = vec![
            CargoUnit { kind: UnitKind::Worker, hp: 45.0, max_hp: 45.0, carrying: 0.0 },
            CargoUnit { kind: UnitKind::Worker, hp: 45.0, max_hp: 45.0, carrying: 5.0 },
            CargoUnit { kind: UnitKind::Worker, hp: 45.0, max_hp: 45.0, carrying: 11.0 },
        ];
        plane.plane_state = PlaneState::InTransit {
            mission: PlaneMission::Mining,
            target_x: 15.5,
            target_y: 15.5,
        };
        st.units.push(plane);

        st.step_simulation(0.05);
        let dropped_workers: Vec<&Unit> = st
            .units
            .iter()
            .filter(|u| u.alive && u.owner == 0 && u.kind == UnitKind::Worker)
            .collect();
        assert_eq!(dropped_workers.len(), 3);
        for w in dropped_workers {
            assert_eq!(
                w.worker_state,
                WorkerState::Seeking,
                "worker dropped for mining with carrying={} should seek, not walk home",
                w.carrying
            );
        }
    }

    #[test]
    fn ai_builds_fortifications_before_soldier_cap() {
        let mut st = test_state(28, 2);
        st.cycle_number = 2;
        st.cycle_timer = 30.0; // no urgent reserve
        st.players[0].resources = 250.0;
        let (bx, by) = st.players[0].base_tile;
        for _ in 0..5 {
            st.units.push(GameState::make_unit(0, UnitKind::Worker, bx as f32 + 0.5, by as f32 + 0.5, 1.0));
        }
        for _ in 0..3 {
            st.units.push(GameState::make_unit(0, UnitKind::Soldier, bx as f32 + 0.5, by as f32 + 0.5, 1.0));
        }

        st.update_ai_production(0.05);
        let built_forts = st.buildings.iter().filter(|b| b.alive && b.owner == 0).count();
        assert!(built_forts >= 1, "AI should build fortifications before hitting 18 soldiers");
    }

    #[test]
    fn post_victory_converts_turrets_reactors_and_builds_workers_and_houses() {
        let mut st = test_state(38, 2);
        st.players[1].alive = false;
        st.players[0].base_tile = (18, 18);
        assert!(st.place_building(0, BuildingKind::Reactor, (16, 17)));
        assert!(st.place_building(0, BuildingKind::Turret, (16, 16)));
        assert!(st.place_building(0, BuildingKind::Wall, (15, 16)));

        st.check_winner();
        assert!(st.winner_announced);
        assert_eq!(st.players[0].power_produced, 0);
        assert_eq!(st.players[0].power_used, 0);

        let reactors_after = st
            .buildings
            .iter()
            .filter(|b| b.alive && b.owner == 0 && b.kind == BuildingKind::Reactor)
            .count();
        let turrets_after = st
            .buildings
            .iter()
            .filter(|b| b.alive && b.owner == 0 && b.kind == BuildingKind::Turret)
            .count();
        let houses_after = st
            .buildings
            .iter()
            .filter(|b| b.alive && b.owner == 0 && b.kind == BuildingKind::House)
            .count();
        assert_eq!(reactors_after, 0);
        assert_eq!(turrets_after, 0);
        assert_eq!(houses_after, 2);

        // Even with 20 workers already, post-victory AI has NO worker cap and focuses on workers & planes.
        st.cycle_timer = 30.0;
        st.players[0].resources = 500.0;
        st.players[0].build_cooldown = 0.0;
        st.players[0].fort_cooldown = 0.0;
        for _ in 0..20 {
            st.units.push(GameState::make_unit(0, UnitKind::Worker, 18.5, 18.5, 1.0));
        }
        // Provide enough planes so the next post-victory unit chosen is a Worker
        for _ in 0..7 {
            st.units.push(GameState::make_unit(0, UnitKind::Plane, 18.5, 18.5, 1.0));
        }

        st.update_ai_production(0.05);
        assert_eq!(st.count_units().0[0], 21, "post-victory worker cap must be removed");
        assert_eq!(st.count_units().1[0], 0, "post-victory AI should focus on workers/planes, not soldiers");

        // Must only build Houses, Walls, or Doors — never Reactors or Turrets.
        let new_r = st
            .buildings
            .iter()
            .filter(|b| b.alive && b.owner == 0 && b.kind == BuildingKind::Reactor)
            .count();
        let new_t = st
            .buildings
            .iter()
            .filter(|b| b.alive && b.owner == 0 && b.kind == BuildingKind::Turret)
            .count();
        let total_peace = st
            .buildings
            .iter()
            .filter(|b| {
                b.alive
                    && b.owner == 0
                    && matches!(
                        b.kind,
                        BuildingKind::House | BuildingKind::Wall | BuildingKind::Door
                    )
            })
            .count();
        assert_eq!(new_r, 0);
        assert_eq!(new_t, 0);
        assert!(total_peace >= 4, "winner should actively build houses/walls/doors");
    }

    #[test]
    fn door_only_placed_in_pass_through_gaps_never_inside_walls() {
        let mut st = test_state(20, 2);
        // Valid horizontal gate: walls above and below (5,4) and (5,6), open left (4,5) and right (6,5)
        assert!(st.place_building(0, BuildingKind::Wall, (5, 4)));
        assert!(st.place_building(0, BuildingKind::Wall, (5, 6)));
        assert!(st.is_valid_door_tile((5, 5), 0));

        // Dead-end alcove (3 walls around (9,5)) -> NOT valid for a door
        assert!(st.place_building(0, BuildingKind::Wall, (9, 4)));
        assert!(st.place_building(0, BuildingKind::Wall, (9, 6)));
        assert!(st.place_building(0, BuildingKind::Wall, (10, 5)));
        assert!(!st.is_valid_door_tile((9, 5), 0));

        // Open field with 0 walls -> NOT valid for a door
        assert!(!st.is_valid_door_tile((14, 14), 0));

        // Building a wall next to an existing Door must be blocked
        assert!(st.place_building(0, BuildingKind::Door, (5, 5)));
        assert!(st.would_block_existing_door((4, 5), 0));
        assert!(st.would_block_existing_door((6, 5), 0));
    }

    #[test]
    fn houses_generate_passive_income() {
        let mut st = test_state(20, 2);
        st.players[0].resources = 100.0;
        st.players[0].build_cooldown = 10.0;
        st.players[0].fort_cooldown = 10.0;
        assert!(st.place_building(0, BuildingKind::House, (7, 7)));
        assert!(st.place_building(0, BuildingKind::House, (9, 7)));

        st.step_simulation(1.0);
        assert!(
            (st.players[0].house_income_rate - 2.0 * HOUSE_INCOME_PER_SEC).abs() < 0.01,
            "expected house_income_rate = {}",
            2.0 * HOUSE_INCOME_PER_SEC
        );
        assert!(
            (st.players[0].resources - (100.0 + 2.0 * HOUSE_INCOME_PER_SEC)).abs() < 0.01,
            "expected passive income to be added to resources, got {}",
            st.players[0].resources
        );
    }

    #[test]
    fn workers_skip_unreachable_resource_and_stay_active() {
        let mut st = test_state(20, 2);
        // Deplete everything except an unreachable rock-boxed tile (10,10) and a reachable tile (6,4)
        for v in &mut st.grid.resources {
            *v = 0.0;
        }
        let r_unreach = st.grid.idx(10, 10);
        st.grid.resources[r_unreach] = 100.0;
        for (rx, ry) in [(9, 10), (11, 10), (10, 9), (10, 11)] {
            let i = st.grid.idx(rx, ry);
            st.grid.rocks[i] = true;
        }
        let r_reach = st.grid.idx(6, 4);
        st.grid.resources[r_reach] = 80.0;

        // Place worker right next to the boxed-in tile so Euclidean score favors (10,10) first
        let w = GameState::make_unit(0, UnitKind::Worker, 8.5, 10.5, 1.0);
        st.units.push(w);

        st.step_simulation(0.05);
        assert_eq!(
            st.units[0].worker_state,
            WorkerState::Mining(6, 4),
            "worker should skip unreachable tile (10,10) and pick reachable (6,4)"
        );
    }

    #[test]
    fn terra_enricher_does_not_reset_tiles_to_max() {
        let mut st = test_state(20, 2);
        let (bx, by) = st.players[0].base_tile;
        let idx = st.grid.idx(bx + 1, by);
        st.grid.resources[idx] = 12.0;
        st.players[0].rewards = vec![
            RewardKind::HyperDrills,
            RewardKind::AegisArmor,
            RewardKind::PlasmaRifles,
            RewardKind::OrbitalDrop,
            RewardKind::IonThrusters,
        ];
        st.units.push(GameState::make_unit(0, UnitKind::Worker, bx as f32 + 0.5, by as f32 + 0.5, 1.0));
        let old_mult = st.players[0].mining_mult;

        st.grant_unique_reward(0, 60.0);
        assert!(
            (st.grid.resources[idx] - 12.0).abs() < 0.01,
            "Terra-Enricher must not snap depleted tiles back to 100/100"
        );
        assert!(st.players[0].mining_mult > old_mult);
    }

    #[test]
    fn post_victory_builds_planes_and_workers_without_cap() {
        let mut st = test_state(28, 2);
        st.players[1].alive = false;
        st.check_winner();
        assert!(st.winner_announced);
        st.cycle_timer = 30.0;
        st.players[0].resources = 500.0;
        st.players[0].build_cooldown = 0.0;
        st.players[0].plane_rebuild_cooldown = 0.0;

        for _ in 0..20 {
            st.units.push(GameState::make_unit(0, UnitKind::Worker, 4.5, 4.5, 1.0));
        }
        for _ in 0..5 {
            st.units.push(GameState::make_unit(0, UnitKind::Plane, 4.5, 4.5, 1.0));
        }

        // With 20 workers and 5 planes (20 >= 5*3 + 2), AI must build Plane #6 (no cap!)
        st.update_ai_production(0.05);
        assert_eq!(st.count_units().2[0], 6, "post-victory plane cap must be removed");
    }

    #[test]
    fn plane_picks_up_distant_returning_workers_and_brings_them_home() {
        let mut st = test_state(32, 2);
        let (bx, by) = st.players[0].base_tile;
        let plane = GameState::make_unit(0, UnitKind::Plane, bx as f32 + 0.5, by as f32 + 0.5, 1.0);
        st.units.push(plane);

        let mut worker = GameState::make_unit(0, UnitKind::Worker, 20.5, 20.5, 1.0);
        worker.carrying = 20.0;
        worker.worker_state = WorkerState::Returning;
        st.units.push(worker);

        st.step_simulation(0.05);
        assert!(
            matches!(
                st.units[0].plane_state,
                PlaneState::InTransit {
                    mission: PlaneMission::Pickup,
                    ..
                }
            ),
            "idle plane should fly out to pick up distant returning worker, got {:?}",
            st.units[0].plane_state
        );
    }

    #[test]
    fn faction_profiles_have_distinct_scripts() {
        let crimson = faction_profile(0);
        let cobalt = faction_profile(1);
        let emerald = faction_profile(2);
        let solar = faction_profile(3);
        let amethyst = faction_profile(4);
        assert_ne!(crimson.archetype, cobalt.archetype);
        assert!(emerald.target_workers > crimson.target_workers);
        assert!(cobalt.max_walls > crimson.max_walls);
        assert_eq!(solar.bonus_threshold_extra, 0.0);
        assert_eq!(amethyst.target_planes, 3);
    }

    #[test]
    fn mining_danger_zone_blocks_ambush_tile_until_cooldown_expires() {
        let mut st = test_state(32, 2);
        let (bx, by) = st.players[0].base_tile;
        let base_x = bx as f32 + 0.5;
        let base_y = by as f32 + 0.5;

        // Deplete everything except two distant deposits: (20,20) and (28,6)
        for v in &mut st.grid.resources {
            *v = 0.0;
        }
        let i_ambush = st.grid.idx(20, 20);
        let i_safe = st.grid.idx(28, 6);
        st.grid.resources[i_ambush] = 100.0;
        st.grid.resources[i_safe] = 100.0;

        assert_eq!(
            st.find_distant_rich_tile(0, base_x, base_y, &[]),
            Some((20, 20))
        );

        // Blacklist (20,20) -> shuttle must choose (28,6) instead
        st.add_mining_danger_zone(0, 20.5, 20.5, MINING_DANGER_DURATION);
        assert_eq!(
            st.find_distant_rich_tile(0, base_x, base_y, &[]),
            Some((28, 6))
        );

        // After danger timer expires, (20,20) becomes eligible again
        st.players[0].mining_danger_zones[0].2 = 0.05;
        st.update_ai_production(0.1);
        assert!(st.players[0].mining_danger_zones.is_empty());
        assert_eq!(
            st.find_distant_rich_tile(0, base_x, base_y, &[]),
            Some((20, 20))
        );
    }

    #[test]
    fn urgent_reserve_skips_minor_3v2_outnumber_without_base_damage() {
        let mut st = test_state(28, 2);
        let (bx, by) = st.players[0].base_tile;
        st.cycle_timer = 6.0; // urgent_tribute = true
        st.players[0].resources = 110.0; // below quota=120 / urgent reserve=126
        st.players[0].base_damage_timer = 0.0;
        for _ in 0..5 {
            st.units.push(GameState::make_unit(0, UnitKind::Worker, bx as f32 + 0.5, by as f32 + 0.5, 1.0));
        }
        for _ in 0..2 {
            st.units.push(GameState::make_unit(0, UnitKind::Soldier, bx as f32 + 1.5, by as f32 + 0.5, 1.0));
        }
        for k in 0..3 {
            st.units.push(GameState::make_unit(1, UnitKind::Soldier, bx as f32 + 5.0 + k as f32 * 0.5, by as f32 + 0.5, 1.0));
        }

        // 3v2 with base NOT losing HP -> must preserve Urgent reserve
        st.update_ai_production(0.05);
        assert_eq!(st.count_units().1[0], 2, "must not buy extra soldier in 3v2 during urgent reserve");

        // 4v2 -> severe threat, allowed to spend below Urgent reserve
        st.units.push(GameState::make_unit(1, UnitKind::Soldier, bx as f32 + 7.0, by as f32 + 0.5, 1.0));
        st.update_ai_production(0.05);
        assert_eq!(st.count_units().1[0], 3, "should buy emergency defender in 4v2 during urgent reserve");
    }

    #[test]
    fn mining_plane_does_not_lift_workers_within_5s_of_quota() {
        let mut st = test_state(38, 2);
        let (bx, by) = st.players[0].base_tile;
        st.cycle_timer = 4.0; // < 5s before quota
        st.units.push(GameState::make_unit(0, UnitKind::Plane, bx as f32 + 0.5, by as f32 + 0.5, 1.0));
        for _ in 0..4 {
            st.units.push(GameState::make_unit(0, UnitKind::Worker, bx as f32 + 0.6, by as f32 + 0.6, 1.0));
        }

        st.step_simulation(0.05);
        assert!(
            !matches!(
                st.units[0].plane_state,
                PlaneState::Loading { mission: PlaneMission::Mining, .. }
            ),
            "must not queue new Mining pickup within 5s of quota"
        );
    }

    #[test]
    fn balanced_and_aggressive_scale_workers_when_quiet_or_high_quota() {
        let mut st = test_state(48, 2);
        st.cycle_number = 3;
        st.cycle_timer = 30.0; // no urgent reserve
        st.cycle_quota = 550.0; // > 500
        st.sim_time = 60.0;
        st.last_combat_time = 10.0; // quiet map (>= 15s)
        st.players[0].resources = 500.0;
        let (bx, by) = st.players[0].base_tile;

        // Player 0 is Crimson (Aggressive, base target_workers = 4).
        // With high quota + 1 plane -> target_workers scales up to 6.
        st.units.push(GameState::make_unit(0, UnitKind::Plane, bx as f32 + 0.5, by as f32 + 0.5, 1.0));
        for _ in 0..4 {
            st.units.push(GameState::make_unit(0, UnitKind::Worker, bx as f32 + 0.5, by as f32 + 0.5, 1.0));
        }
        for _ in 0..4 {
            st.units.push(GameState::make_unit(0, UnitKind::Soldier, bx as f32 + 0.5, by as f32 + 0.5, 1.0));
        }

        st.update_ai_production(0.05);
        assert_eq!(st.count_units().0[0], 5, "Aggressive should build bonus worker when quota > 500 & quiet");
    }
}
