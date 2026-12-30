use crate::audio::SfxKind;
use crate::game::GameState;
use crate::types::*;
use crate::ui::ui_button;
use macroquad::prelude::*;

impl GameState {
    pub fn draw(&mut self, audio_muted: bool, audio_volume: f32) -> SidebarAction {
        clear_background(Color::from_rgba(14, 16, 22, 255));

        let view_w = screen_width() - SIDEBAR_WIDTH;
        let view_h = screen_height();
        let tp = self.tile_px;

        let min_x = ((-self.cam_x) / tp).floor().max(0.0) as usize;
        let min_y = ((-self.cam_y) / tp).floor().max(0.0) as usize;
        let max_x = (((view_w - self.cam_x) / tp).ceil() as usize).min(self.grid.width);
        let max_y = (((view_h - self.cam_y) / tp).ceil() as usize).min(self.grid.height);

        for y in min_y..max_y {
            for x in min_x..max_x {
                let sx = self.cam_x + x as f32 * tp;
                let sy = self.cam_y + y as f32 * tp;
                let idx = self.grid.idx(x, y);

                if self.grid.rocks[idx] {
                    draw_rectangle(sx, sy, tp, tp, Color::from_rgba(58, 52, 48, 255));
                    draw_rectangle(
                        sx + tp * 0.12,
                        sy + tp * 0.12,
                        tp * 0.76,
                        tp * 0.76,
                        Color::from_rgba(88, 78, 70, 255),
                    );
                    if tp >= 10.0 {
                        draw_line(
                            sx + tp * 0.2,
                            sy + tp * 0.25,
                            sx + tp * 0.75,
                            sy + tp * 0.72,
                            1.2,
                            Color::from_rgba(40, 35, 32, 255),
                        );
                    }
                } else if let TileOccupant::Building { owner, .. } = self.grid.occupants[idx] {
                    let fc = self.players[owner].color;
                    let tile_col = Color::new(fc.r * 0.45, fc.g * 0.45, fc.b * 0.45, 1.0);
                    draw_rectangle(sx, sy, tp, tp, tile_col);
                } else {
                    let ratio = (self.grid.resources[idx] / MAX_TILE_RESOURCE).clamp(0.0, 1.0);
                    let shade = (14.0 + ratio * 241.0) as u8;
                    draw_rectangle(sx, sy, tp, tp, Color::from_rgba(shade, shade, shade, 255));
                }

                if tp >= 11.0 {
                    draw_rectangle_lines(
                        sx,
                        sy,
                        tp,
                        tp,
                        1.0,
                        Color::from_rgba(28, 32, 40, 90),
                    );
                }
            }
        }

        draw_rectangle_lines(
            self.cam_x - 1.0,
            self.cam_y - 1.0,
            self.grid.width as f32 * tp + 2.0,
            self.grid.height as f32 * tp + 2.0,
            2.0,
            Color::from_rgba(90, 105, 130, 255),
        );

        for b in &self.buildings {
            if !b.alive {
                continue;
            }
            let sx = self.cam_x + b.tile.0 as f32 * tp;
            let sy = self.cam_y + b.tile.1 as f32 * tp;
            let cx = sx + tp * 0.5;
            let cy = sy + tp * 0.5;
            let col = self.players[b.owner].color;

            match b.kind {
                BuildingKind::Wall => {
                    draw_rectangle(sx + 0.5, sy + 0.5, tp - 1.0, tp - 1.0, Color::from_rgba(40, 46, 58, 255));
                    draw_rectangle(
                        sx + tp * 0.14,
                        sy + tp * 0.14,
                        tp * 0.72,
                        tp * 0.72,
                        Color::from_rgba(72, 82, 100, 255),
                    );
                    draw_rectangle_lines(sx + 1.0, sy + 1.0, tp - 2.0, tp - 2.0, 1.8, col);
                }
                BuildingKind::Door => {
                    draw_rectangle(sx + 1.0, sy + 1.0, tp - 2.0, tp - 2.0, Color::from_rgba(26, 30, 40, 225));
                    draw_rectangle_lines(sx + 1.0, sy + 1.0, tp - 2.0, tp - 2.0, 2.0, col);
                    let bar_w = (tp * 0.18).max(2.0);
                    draw_rectangle(cx - bar_w * 1.4, sy + tp * 0.2, bar_w, tp * 0.6, col);
                    draw_rectangle(cx + bar_w * 0.4, sy + tp * 0.2, bar_w, tp * 0.6, col);
                }
                BuildingKind::Turret => {
                    let r = (tp * 0.42).max(4.5);
                    draw_circle(cx, cy, r + 1.0, BLACK);
                    draw_circle(cx, cy, r, Color::from_rgba(44, 52, 66, 255));
                    draw_circle_lines(cx, cy, r, 1.8, col);
                    let core_col = if b.powered {
                        Color::from_rgba(110, 240, 255, 255)
                    } else {
                        Color::from_rgba(180, 65, 65, 255)
                    };
                    draw_circle(cx, cy, (r * 0.42).max(2.0), core_col);
                    if b.powered {
                        draw_circle_lines(
                            cx,
                            cy,
                            (r * 0.72).max(3.0),
                            1.2,
                            Color::from_rgba(120, 240, 255, 180),
                        );
                    }
                }
                BuildingKind::Reactor => {
                    let pad = tp * 0.1;
                    draw_rectangle(
                        sx + pad,
                        sy + pad,
                        tp - pad * 2.0,
                        tp - pad * 2.0,
                        Color::from_rgba(24, 34, 52, 255),
                    );
                    draw_rectangle_lines(
                        sx + pad,
                        sy + pad,
                        tp - pad * 2.0,
                        tp - pad * 2.0,
                        1.8,
                        col,
                    );
                    let pulse = 0.8 + 0.2 * (self.sim_time * 4.5).sin();
                    draw_circle(
                        cx,
                        cy,
                        (tp * 0.28 * pulse).max(2.5),
                        Color::from_rgba(80, 215, 255, 235),
                    );
                    draw_circle(cx, cy, (tp * 0.14).max(1.5), WHITE);
                }
                BuildingKind::House => {
                    let pad = tp * 0.14;
                    let w = tp - pad * 2.0;
                    let h = tp - pad * 2.0;
                    // House walls
                    draw_rectangle(
                        sx + pad,
                        sy + pad + h * 0.32,
                        w,
                        h * 0.68,
                        Color::from_rgba(198, 182, 152, 255),
                    );
                    draw_rectangle_lines(
                        sx + pad,
                        sy + pad + h * 0.32,
                        w,
                        h * 0.68,
                        1.4,
                        col,
                    );
                    // Pitched roof
                    draw_triangle(
                        Vec2::new(cx, sy + tp * 0.08),
                        Vec2::new(sx + pad - 1.0, sy + pad + h * 0.38),
                        Vec2::new(sx + pad + w + 1.0, sy + pad + h * 0.38),
                        col,
                    );
                    // Warm lit window
                    let win = (tp * 0.16).max(2.0);
                    draw_rectangle(
                        cx - win * 0.5,
                        sy + pad + h * 0.52,
                        win,
                        win,
                        Color::from_rgba(255, 232, 140, 255),
                    );
                }
            }

            if b.hp < b.max_hp - 0.5 {
                let bw = (tp * 0.85).max(10.0);
                let ratio = (b.hp / b.max_hp).clamp(0.0, 1.0);
                draw_rectangle(cx - bw * 0.5, sy - 4.0, bw, 3.0, BLACK);
                draw_rectangle(
                    cx - bw * 0.5,
                    sy - 4.0,
                    bw * ratio,
                    3.0,
                    Color::from_rgba(245, 200, 90, 255),
                );
            }
        }

        for p in &self.players {
            if !p.alive {
                continue;
            }
            let bx = self.cam_x + (p.base_tile.0 as f32 + 0.5) * tp;
            let by = self.cam_y + (p.base_tile.1 as f32 + 0.5) * tp;
            let half = tp * 0.62;

            draw_rectangle(
                bx - half - 2.0,
                by - half - 2.0,
                half * 2.0 + 4.0,
                half * 2.0 + 4.0,
                Color::from_rgba(12, 14, 18, 230),
            );
            draw_rectangle(bx - half, by - half, half * 2.0, half * 2.0, p.color);
            draw_rectangle_lines(bx - half, by - half, half * 2.0, half * 2.0, 2.0, WHITE);

            draw_circle(bx, by, tp * 0.24, Color::from_rgba(20, 22, 30, 220));
            draw_circle(bx, by, tp * 0.12, WHITE);

            let bar_w = (tp * 1.6).max(26.0);
            let bar_h = 5.0;
            let hp_ratio = (p.base_hp / p.base_max_hp).clamp(0.0, 1.0);
            draw_rectangle(bx - bar_w * 0.5, by - half - 10.0, bar_w, bar_h, BLACK);
            draw_rectangle(
                bx - bar_w * 0.5,
                by - half - 10.0,
                bar_w * hp_ratio,
                bar_h,
                Color::from_rgba(80, 235, 110, 255),
            );
        }

        for u in &self.units {
            if !u.alive || u.kind == UnitKind::Plane {
                continue;
            }
            let sx = self.cam_x + u.x * tp;
            let sy = self.cam_y + u.y * tp;
            let col = self.players[u.owner].color;

            match u.kind {
                UnitKind::Worker => {
                    let r = (tp * 0.30).max(3.5);
                    draw_poly(sx, sy, 4, r + 1.2, 45.0, BLACK);
                    draw_poly(sx, sy, 4, r, 45.0, col);
                    if u.carrying > 1.0 {
                        draw_circle(sx, sy, (r * 0.45).max(1.8), WHITE);
                    }
                }
                UnitKind::Soldier => {
                    let r = (tp * 0.34).max(4.0);
                    draw_circle(sx, sy, r + 1.3, BLACK);
                    draw_circle(sx, sy, r, col);
                    draw_circle_lines(sx, sy, r * 0.58, 1.5, WHITE);
                }
                UnitKind::Plane => {}
            }

            if u.hp < u.max_hp - 0.5 {
                let bw = (tp * 0.7).max(10.0);
                let ratio = (u.hp / u.max_hp).clamp(0.0, 1.0);
                draw_rectangle(sx - bw * 0.5, sy - tp * 0.48 - 4.0, bw, 3.0, BLACK);
                draw_rectangle(
                    sx - bw * 0.5,
                    sy - tp * 0.48 - 4.0,
                    bw * ratio,
                    3.0,
                    Color::from_rgba(255, 95, 95, 255),
                );
            }
        }

        for u in &self.units {
            if !u.alive || u.kind != UnitKind::Plane {
                continue;
            }
            let sx = self.cam_x + u.x * tp;
            let sy = self.cam_y + u.y * tp;
            let col = self.players[u.owner].color;

            if let PlaneState::InTransit {
                target_x, target_y, ..
            } = u.plane_state
            {
                let tx = self.cam_x + target_x * tp;
                let ty = self.cam_y + target_y * tp;
                let mut lc = col;
                lc.a = 0.35;
                draw_line(sx, sy, tx, ty, 1.2, lc);
                draw_circle_lines(tx, ty, (tp * 0.42).max(5.0), 1.2, lc);
            }

            let size = (tp * 0.56).max(7.0);
            draw_plane_shape(
                sx + (tp * 0.16).max(3.0),
                sy + (tp * 0.22).max(4.0),
                u.heading,
                size * 0.96,
                Color::from_rgba(0, 0, 0, 95),
                Color::from_rgba(0, 0, 0, 0),
            );
            draw_plane_shape(sx, sy, u.heading, size, col, WHITE);

            let pip_spacing = (size * 0.58).max(4.5);
            let pip_y = sy + size * 0.95;
            for slot in 0..PLANE_CAPACITY {
                let px = sx + (slot as f32 - 1.0) * pip_spacing;
                let pr = (size * 0.18).max(1.8);
                if let Some(c) = u.cargo.get(slot) {
                    let pip_col = match c.kind {
                        UnitKind::Worker => Color::from_rgba(120, 240, 145, 255),
                        UnitKind::Soldier => WHITE,
                        UnitKind::Plane => col,
                    };
                    draw_circle(px, pip_y, pr + 0.8, BLACK);
                    draw_circle(px, pip_y, pr, pip_col);
                } else {
                    draw_circle_lines(px, pip_y, pr, 1.0, Color::from_rgba(20, 24, 32, 170));
                }
            }

            if u.hp < u.max_hp - 0.5 {
                let bw = (tp * 0.95).max(14.0);
                let ratio = (u.hp / u.max_hp).clamp(0.0, 1.0);
                draw_rectangle(sx - bw * 0.5, sy - size - 6.0, bw, 3.0, BLACK);
                let hp_col = if u.plane_retreating {
                    Color::from_rgba(255, 190, 75, 255)
                } else {
                    Color::from_rgba(110, 210, 255, 255)
                };
                draw_rectangle(sx - bw * 0.5, sy - size - 6.0, bw * ratio, 3.0, hp_col);
            }
        }

        for eff in &self.effects {
            match eff {
                VisualEffect::Laser {
                    x1,
                    y1,
                    x2,
                    y2,
                    color,
                    ttl,
                    max_ttl,
                } => {
                    let alpha = (*ttl / *max_ttl).clamp(0.0, 1.0);
                    let mut c = *color;
                    c.a = alpha;
                    draw_line(
                        self.cam_x + x1 * tp,
                        self.cam_y + y1 * tp,
                        self.cam_x + x2 * tp,
                        self.cam_y + y2 * tp,
                        2.2,
                        c,
                    );
                }
                VisualEffect::Ring {
                    x,
                    y,
                    max_radius,
                    color,
                    ttl,
                    max_ttl,
                } => {
                    let progress = 1.0 - (*ttl / *max_ttl).clamp(0.0, 1.0);
                    let mut c = *color;
                    c.a = 1.0 - progress;
                    draw_circle_lines(
                        self.cam_x + x * tp,
                        self.cam_y + y * tp,
                        (0.3 + progress * max_radius) * tp,
                        2.5,
                        c,
                    );
                }
            }
        }

        let (mx, my) = mouse_position();
        if mx < view_w {
            let tx = ((mx - self.cam_x) / tp).floor() as i32;
            let ty = ((my - self.cam_y) / tp).floor() as i32;
            if tx >= 0
                && ty >= 0
                && (tx as usize) < self.grid.width
                && (ty as usize) < self.grid.height
            {
                let idx = self.grid.idx(tx as usize, ty as usize);
                let info = if self.grid.rocks[idx] {
                    format!("Tile ({}, {}) | Impassable Rock", tx, ty)
                } else if let Some(b) = self
                    .buildings
                    .iter()
                    .find(|b| b.alive && b.tile == (tx as usize, ty as usize))
                {
                    let extra = match b.kind {
                        BuildingKind::Turret => {
                            if b.powered { " [ON]" } else { " [NO PWR]" }
                        }
                        BuildingKind::Reactor => " [+2 Pwr]",
                        BuildingKind::Door => " [Own Pass]",
                        BuildingKind::Wall => " [Blocks Enemy]",
                        BuildingKind::House => " [+1.5/s]",
                    };
                    format!(
                        "({}, {}) | {} {}{} {:.0}/{:.0}",
                        tx,
                        ty,
                        faction_short_name(self.players[b.owner].faction_id),
                        b.kind.name(),
                        extra,
                        b.hp,
                        b.max_hp
                    )
                } else {
                    format!(
                        "Tile ({}, {}) | Resources: {:.0}/100",
                        tx, ty, self.grid.resources[idx]
                    )
                };
                let tip_w = (info.len() as f32 * 7.6 + 20.0).max(290.0);
                draw_rectangle(10.0, view_h - 34.0, tip_w, 24.0, Color::from_rgba(12, 15, 22, 215));
                draw_text(&info, 18.0, view_h - 17.0, 16.0, LIGHTGRAY);
            }
        }

        if let Some(ref banner) = self.winner {
            let bw = 480.0;
            let bh = 84.0;
            let bx = (view_w - bw) * 0.5;
            let by = 24.0;
            draw_rectangle(bx, by, bw, bh, Color::from_rgba(16, 20, 30, 235));
            draw_rectangle_lines(bx, by, bw, bh, 2.5, GOLD);
            let dims = measure_text(banner, None, 28, 1.0);
            draw_text(banner, bx + (bw - dims.width) * 0.5, by + 38.0, 28.0, GOLD);
            let sub = format!(
                "Cycle {} | Simulation continues — Restart or Menu to reset",
                self.cycle_number
            );
            let sdims = measure_text(&sub, None, 16, 1.0);
            draw_text(&sub, bx + (bw - sdims.width) * 0.5, by + 66.0, 16.0, LIGHTGRAY);
        }

        self.draw_sidebar(audio_muted, audio_volume)
    }

    fn draw_sidebar(&mut self, audio_muted: bool, audio_volume: f32) -> SidebarAction {
        let sx = screen_width() - SIDEBAR_WIDTH;
        let sh = screen_height();
        let mut action = SidebarAction::None;

        draw_rectangle(sx, 0.0, SIDEBAR_WIDTH, sh, Color::from_rgba(20, 24, 34, 255));
        draw_line(sx, 0.0, sx, sh, 2.0, Color::from_rgba(55, 65, 85, 255));

        let px = sx + 14.0;
        let pw = SIDEBAR_WIDTH - 28.0;
        let mut y = 26.0;

        draw_text("TRIBUTE WARS : AI ARENA", px, y, 22.0, WHITE);
        y += 18.0;
        draw_text(
            &format!(
                "Seed: {} | Map: {}x{}",
                self.seed, self.grid.width, self.grid.height
            ),
            px,
            y,
            15.0,
            Color::from_rgba(150, 165, 190, 255),
        );
        y += 14.0;

        draw_rectangle(px, y, pw, 72.0, Color::from_rgba(30, 36, 50, 255));
        draw_rectangle_lines(px, y, pw, 72.0, 1.0, Color::from_rgba(70, 82, 108, 255));
        draw_text(
            &format!("CYCLE #{}", self.cycle_number),
            px + 10.0,
            y + 22.0,
            20.0,
            GOLD,
        );
        draw_text(
            &format!("Quota: {:.0} (+{:.0})", self.cycle_quota, self.cycle_quota_step),
            px + 120.0,
            y + 22.0,
            17.0,
            Color::from_rgba(255, 180, 120, 255),
        );
        draw_text(
            &format!("Bonus Reward: +{:.0} extra", (self.cycle_quota * 0.5).max(40.0)),
            px + 10.0,
            y + 42.0,
            14.0,
            Color::from_rgba(180, 210, 255, 255),
        );

        let prog = (self.cycle_timer / self.cycle_duration).clamp(0.0, 1.0);
        draw_rectangle(px + 10.0, y + 50.0, pw - 20.0, 12.0, Color::from_rgba(14, 18, 26, 255));
        let bar_col = if self.cycle_timer < 8.0 {
            Color::from_rgba(235, 80, 80, 255)
        } else {
            Color::from_rgba(80, 185, 245, 255)
        };
        draw_rectangle(px + 10.0, y + 50.0, (pw - 20.0) * prog, 12.0, bar_col);
        draw_text(
            &format!("{:.1}s", self.cycle_timer.max(0.0)),
            px + pw * 0.5 - 14.0,
            y + 60.0,
            13.0,
            WHITE,
        );
        y += 82.0;

        let pause_label = if self.paused { "Resume" } else { "Pause" };
        if ui_button(px, y, 60.0, 26.0, pause_label, self.paused) {
            self.paused = !self.paused;
            self.queue_sfx(SfxKind::UiClick);
        }
        let speeds = [(1.0, "1x"), (2.0, "2x"), (4.0, "4x"), (8.0, "8x")];
        for (idx, &(spd, lbl)) in speeds.iter().enumerate() {
            let bx = px + 63.0 + idx as f32 * 31.0;
            if ui_button(bx, y, 28.0, 26.0, lbl, (self.sim_speed - spd).abs() < 0.1) {
                self.sim_speed = spd;
                self.queue_sfx(SfxKind::UiClick);
            }
        }
        if ui_button(px + 188.0, y, 60.0, 26.0, "Restart", false) {
            action = SidebarAction::Restart;
        }
        if ui_button(px + 252.0, y, 50.0, 26.0, "Menu", false) {
            action = SidebarAction::Menu;
        }
        y += 32.0;

        let log_open = self.log_window.is_open();
        let log_label = if log_open {
            "Close Log Window (L)"
        } else {
            "Decision Log (L)"
        };
        if ui_button(px, y, 166.0, 26.0, log_label, log_open) {
            self.log_window.toggle();
            self.queue_sfx(SfxKind::UiClick);
        }
        let sfx_lbl = if audio_muted || audio_volume <= 0.001 {
            "MUTED".to_string()
        } else {
            format!("SFX {}%", (audio_volume * 100.0).round() as u32)
        };
        if ui_button(px + 170.0, y, 70.0, 26.0, &sfx_lbl, !audio_muted && audio_volume > 0.001) {
            action = SidebarAction::ToggleMute;
        }
        if ui_button(px + 244.0, y, 27.0, 26.0, "-", false) {
            action = SidebarAction::VolumeDown;
        }
        if ui_button(px + 275.0, y, 27.0, 26.0, "+", false) {
            action = SidebarAction::VolumeUp;
        }
        y += 32.0;

        draw_text(
            "WASD/RMB Pan | Wheel Zoom | R Reset | M Mute",
            px,
            y + 10.0,
            12.5,
            Color::from_rgba(130, 145, 170, 255),
        );
        y += 22.0;

        let (w_counts, s_counts, p_counts) = self.count_units();

        draw_text(
            "AI FACTIONS",
            px,
            y + 10.0,
            16.0,
            Color::from_rgba(190, 205, 230, 255),
        );
        y += 18.0;

        for p in &self.players {
            let card_h = if p.alive { 54.0 } else { 32.0 };
            let bg = if p.alive {
                Color::from_rgba(28, 33, 46, 255)
            } else {
                Color::from_rgba(24, 22, 28, 255)
            };
            draw_rectangle(px, y, pw, card_h, bg);
            draw_rectangle(px, y, 5.0, card_h, p.color);

            if p.alive {
                draw_text(&p.name, px + 11.0, y + 16.0, 16.0, WHITE);
                draw_text(
                    p.profile.archetype,
                    px + 125.0,
                    y + 16.0,
                    13.0,
                    Color::from_rgba(150, 165, 195, 255),
                );
                let res_col = if p.resources >= self.cycle_quota {
                    Color::from_rgba(100, 240, 130, 255)
                } else {
                    Color::from_rgba(255, 120, 110, 255)
                };
                draw_text(
                    &format!("Res: {:.0}", p.resources),
                    px + 225.0,
                    y + 16.0,
                    16.0,
                    res_col,
                );

                draw_text(
                    &format!(
                        "W:{} S:{} P:{} E:{}/{} HP:{:.0}/{:.0}",
                        w_counts[p.id],
                        s_counts[p.id],
                        p_counts[p.id],
                        p.power_used,
                        p.power_produced,
                        p.base_hp,
                        p.base_max_hp
                    ),
                    px + 11.0,
                    y + 34.0,
                    13.0,
                    Color::from_rgba(195, 205, 220, 255),
                );

                let stats = if p.house_income_rate > 0.0 {
                    format!(
                        "M:{:.0} T:{:.0} +{:.1}/s",
                        p.total_mined, p.total_tribute_sent, p.house_income_rate
                    )
                } else {
                    format!("M:{:.0} T:{:.0}", p.total_mined, p.total_tribute_sent)
                };
                if !p.rewards.is_empty() {
                    let tags: Vec<&str> = p.rewards.iter().map(|r| r.short_tag()).collect();
                    draw_text(
                        &format!("Buffs: {} | {}", tags.join(" "), stats),
                        px + 11.0,
                        y + 49.0,
                        12.0,
                        GOLD,
                    );
                } else {
                    draw_text(
                        &format!("Buffs: None | {}", stats),
                        px + 11.0,
                        y + 49.0,
                        12.0,
                        Color::from_rgba(120, 132, 152, 255),
                    );
                }
            } else {
                draw_text(
                    &format!("{} - {}", p.name, p.eliminated_reason),
                    px + 11.0,
                    y + 21.0,
                    14.0,
                    Color::from_rgba(140, 110, 115, 255),
                );
            }

            y += card_h + 5.0;
        }

        if y + 36.0 < sh {
            y += 6.0;
            draw_text(
                "EVENT LOG",
                px,
                y + 12.0,
                15.0,
                Color::from_rgba(190, 205, 230, 255),
            );
            let copy_lbl = if self.event_copy_timer > 0.0 {
                "Copied!"
            } else {
                "Copy"
            };
            if ui_button(px + pw - 62.0, y - 3.0, 62.0, 20.0, copy_lbl, self.event_copy_timer > 0.0) {
                self.copy_event_log();
                self.queue_sfx(SfxKind::UiClick);
            }
            y += 22.0;

            let list_x = px;
            let list_y = y;
            let list_w = pw;
            let list_h = (sh - list_y - 8.0).max(20.0);
            draw_rectangle(list_x, list_y, list_w, list_h, Color::from_rgba(12, 15, 22, 255));
            draw_rectangle_lines(
                list_x,
                list_y,
                list_w,
                list_h,
                1.0,
                Color::from_rgba(45, 56, 78, 255),
            );

            let line_h = 16.0;
            let visible_rows = ((list_h - 4.0) / line_h).floor().max(1.0) as usize;
            let total = self.logs.len();
            let max_scroll = total.saturating_sub(visible_rows);

            let (mx, my) = mouse_position();
            let over_list =
                mx >= list_x && mx <= list_x + list_w && my >= list_y && my <= list_y + list_h;
            if over_list {
                let (_, wy) = mouse_wheel();
                if wy > 0.01 {
                    self.event_scroll = self.event_scroll.saturating_sub(3);
                } else if wy < -0.01 {
                    self.event_scroll = (self.event_scroll + 3).min(max_scroll);
                }
            }

            if total > visible_rows {
                let track_x = list_x + list_w - 7.0;
                let track_y = list_y + 2.0;
                let track_h = (list_h - 4.0).max(12.0);
                let over_track = mx >= track_x - 3.0
                    && mx <= track_x + 8.0
                    && my >= track_y
                    && my <= track_y + track_h;
                if over_track && is_mouse_button_pressed(MouseButton::Left) {
                    self.event_scrollbar_drag = true;
                }
                if !is_mouse_button_down(MouseButton::Left) {
                    self.event_scrollbar_drag = false;
                }
                if self.event_scrollbar_drag {
                    let ratio = ((my - track_y) / track_h).clamp(0.0, 1.0);
                    self.event_scroll = (ratio * max_scroll as f32).round() as usize;
                }
                self.event_scroll = self.event_scroll.min(max_scroll);

                draw_rectangle(track_x, track_y, 5.0, track_h, Color::from_rgba(24, 30, 44, 255));
                let thumb_ratio = (visible_rows as f32 / total as f32).clamp(0.12, 1.0);
                let thumb_h = track_h * thumb_ratio;
                let pos_ratio = self.event_scroll as f32 / max_scroll.max(1) as f32;
                let thumb_y = track_y + pos_ratio * (track_h - thumb_h);
                draw_rectangle(
                    track_x,
                    thumb_y,
                    5.0,
                    thumb_h,
                    if self.event_scrollbar_drag || over_track {
                        Color::from_rgba(140, 175, 225, 255)
                    } else {
                        Color::from_rgba(95, 125, 175, 255)
                    },
                );
            } else {
                self.event_scroll = 0;
                self.event_scrollbar_drag = false;
            }

            let start = self.event_scroll.min(max_scroll);
            let end = (start + visible_rows).min(total);
            let max_chars = if total > visible_rows { 39 } else { 41 };
            let mut ry = list_y + 3.0;
            for idx in start..end {
                if let Some((msg, col)) = self.logs.get(idx) {
                    let clipped = truncate_chars(msg, max_chars);
                    draw_text(&clipped, list_x + 5.0, ry + 11.0, 13.0, *col);
                    ry += line_h;
                }
            }
        }

        action
    }
}

fn draw_plane_shape(x: f32, y: f32, angle: f32, size: f32, fill: Color, outline: Color) {
    let cos = angle.cos();
    let sin = angle.sin();
    let rot = |lx: f32, ly: f32| Vec2::new(x + lx * cos - ly * sin, y + lx * sin + ly * cos);

    let nose = rot(size * 1.15, 0.0);
    let left_wing = rot(-size * 0.25, -size * 0.95);
    let right_wing = rot(-size * 0.25, size * 0.95);
    let tail_mid = rot(-size * 0.45, 0.0);
    let tail_left = rot(-size * 0.95, -size * 0.42);
    let tail_right = rot(-size * 0.95, size * 0.42);

    draw_triangle(nose, left_wing, tail_mid, fill);
    draw_triangle(nose, tail_mid, right_wing, fill);
    draw_triangle(tail_mid, tail_left, tail_right, fill);

    if outline.a > 0.0 {
        draw_line(nose.x, nose.y, left_wing.x, left_wing.y, 1.3, outline);
        draw_line(nose.x, nose.y, right_wing.x, right_wing.y, 1.3, outline);
        draw_line(left_wing.x, left_wing.y, tail_mid.x, tail_mid.y, 1.1, outline);
        draw_line(right_wing.x, right_wing.y, tail_mid.x, tail_mid.y, 1.1, outline);
        draw_line(tail_mid.x, tail_mid.y, tail_left.x, tail_left.y, 1.0, outline);
        draw_line(tail_mid.x, tail_mid.y, tail_right.x, tail_right.y, 1.0, outline);
        draw_line(tail_left.x, tail_left.y, tail_right.x, tail_right.y, 1.0, outline);
    }
}
