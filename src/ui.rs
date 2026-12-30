use crate::audio::{AudioEngine, SfxKind};
use crate::game::GameState;
use crate::tpp::load_scripts_from_dir;
use crate::types::{faction_profile, quota_for_map, truncate_chars, GameConfig};
use macroquad::prelude::*;

pub fn ui_button(x: f32, y: f32, w: f32, h: f32, label: &str, active: bool) -> bool {
    let (mx, my) = mouse_position();
    let hovered = mx >= x && mx <= x + w && my >= y && my <= y + h;
    let bg = if active {
        Color::from_rgba(52, 128, 215, 255)
    } else if hovered {
        Color::from_rgba(58, 68, 92, 255)
    } else {
        Color::from_rgba(38, 45, 62, 255)
    };

    draw_rectangle(x, y, w, h, bg);
    draw_rectangle_lines(
        x,
        y,
        w,
        h,
        1.2,
        if active {
            WHITE
        } else {
            Color::from_rgba(95, 110, 140, 255)
        },
    );

    let font_size = 15.0;
    let dims = measure_text(label, None, font_size as u16, 1.0);
    draw_text(
        label,
        x + (w - dims.width) * 0.5,
        y + (h + dims.height) * 0.5 - 2.0,
        font_size,
        WHITE,
    );

    hovered && is_mouse_button_pressed(MouseButton::Left)
}

pub enum MenuAction {
    None,
    StartSimulation(GameState),
    OpenBenchmark,
}

pub fn draw_setup_menu(cfg: &mut GameConfig, audio: &mut AudioEngine) -> MenuAction {
    clear_background(Color::from_rgba(14, 17, 25, 255));

    while let Some(c) = get_char_pressed() {
        if c.is_ascii_digit() && cfg.seed_input.len() < 12 {
            cfg.seed_input.push(c);
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        cfg.seed_input.pop();
    }

    let sw = screen_width();
    let sh = screen_height();
    let panel_w = 580.0;
    let panel_h = 626.0;
    let px = (sw - panel_w) * 0.5;
    let py = ((sh - panel_h) * 0.5).max(8.0);

    draw_rectangle(px, py, panel_w, panel_h, Color::from_rgba(22, 27, 39, 255));
    draw_rectangle_lines(px, py, panel_w, panel_h, 2.0, Color::from_rgba(70, 90, 125, 255));

    let sfx_lbl = if audio.muted || audio.volume <= 0.001 {
        "MUTED"
    } else {
        "SFX ON"
    };
    if ui_button(
        px + panel_w - 86.0,
        py + 12.0,
        72.0,
        24.0,
        sfx_lbl,
        !audio.muted && audio.volume > 0.001,
    ) {
        audio.toggle_mute();
        if !audio.muted {
            audio.play(SfxKind::UiClick);
        }
    }

    let title = "TRIBUTE WARS : AI SPECTATOR";
    let tdim = measure_text(title, None, 32, 1.0);
    draw_text(title, px + (panel_w - tdim.width) * 0.5, py + 48.0, 32.0, GOLD);

    let sub = "Configure simulation parameters and launch arena";
    let sdim = measure_text(sub, None, 15, 1.0);
    draw_text(
        sub,
        px + (panel_w - sdim.width) * 0.5,
        py + 72.0,
        15.0,
        Color::from_rgba(160, 175, 200, 255),
    );

    let left = px + 36.0;
    let mut y = py + 115.0;

    draw_text("WORLD SEED:", left, y, 17.0, WHITE);
    y += 10.0;
    draw_rectangle(left, y, 330.0, 36.0, Color::from_rgba(12, 15, 22, 255));
    draw_rectangle_lines(left, y, 330.0, 36.0, 1.5, Color::from_rgba(100, 130, 180, 255));
    let display_seed = if cfg.seed_input.is_empty() {
        "0"
    } else {
        &cfg.seed_input
    };
    draw_text(
        display_seed,
        left + 12.0,
        y + 24.0,
        20.0,
        Color::from_rgba(130, 230, 255, 255),
    );

    if ui_button(left + 344.0, y, 124.0, 36.0, "Randomize", false) {
        let r = (get_time() * 1_000_000.0) as u64 ^ 0x517CC1B727220A95;
        cfg.seed_input = format!("{}", r % 999_999_999);
        audio.play(SfxKind::UiClick);
    }
    y += 68.0;

    let (q_init, q_step) = quota_for_map(cfg.map_size);
    draw_text(
        &format!(
            "MAP SIZE: {} x {} | Quota: {:.0} (+{:.0}/cycle)",
            cfg.map_size, cfg.map_size, q_init, q_step
        ),
        left,
        y,
        17.0,
        WHITE,
    );
    y += 10.0;
    let sizes = [
        (28, "Tiny (28)"),
        (38, "Small (38)"),
        (48, "Medium (48)"),
        (60, "Large (60)"),
    ];
    for (idx, &(sz, lbl)) in sizes.iter().enumerate() {
        if ui_button(left + idx as f32 * 119.0, y, 111.0, 34.0, lbl, cfg.map_size == sz) {
            cfg.map_size = sz;
            audio.play(SfxKind::UiClick);
        }
    }
    y += 68.0;

    let total_sel = cfg.total_selected();
    draw_text(
        &format!("BUILT-IN AIs (Total: {}/8, min 2, max 8):", total_sel),
        left,
        y,
        17.0,
        WHITE,
    );
    y += 10.0;
    let (mx, my) = mouse_position();
    let chip_w = 121.0;
    let chip_h = 42.0;
    let chip_gap = 8.0;
    for fid in 0..8usize {
        let prof = faction_profile(fid);
        let col_idx = fid % 4;
        let row_idx = fid / 4;
        let cx = left + col_idx as f32 * (chip_w + chip_gap);
        let cy = y + row_idx as f32 * (chip_h + chip_gap);
        let selected = cfg.selected_factions.contains(&fid);
        let hovered = mx >= cx && mx <= cx + chip_w && my >= cy && my <= cy + chip_h;
        let bg = if selected {
            Color::new(prof.color.r * 0.42, prof.color.g * 0.42, prof.color.b * 0.42, 1.0)
        } else if hovered {
            Color::from_rgba(44, 52, 70, 255)
        } else {
            Color::from_rgba(24, 29, 42, 255)
        };
        draw_rectangle(cx, cy, chip_w, chip_h, bg);
        draw_rectangle(cx, cy, 5.0, chip_h, prof.color);
        draw_rectangle_lines(
            cx,
            cy,
            chip_w,
            chip_h,
            if selected { 1.8 } else { 1.0 },
            if selected { prof.color } else { Color::from_rgba(70, 82, 108, 255) },
        );
        draw_text(
            prof.short_name,
            cx + 11.0,
            cy + 18.0,
            15.0,
            if selected { WHITE } else { Color::from_rgba(165, 175, 195, 255) },
        );
        draw_text(
            prof.archetype,
            cx + 11.0,
            cy + 34.0,
            12.0,
            if selected {
                Color::from_rgba(225, 232, 245, 255)
            } else {
                Color::from_rgba(115, 125, 145, 255)
            },
        );
        if hovered && is_mouse_button_pressed(MouseButton::Left) {
            if selected {
                if cfg.total_selected() > 2 {
                    cfg.selected_factions.retain(|&id| id != fid);
                    audio.play(SfxKind::UiClick);
                }
            } else if cfg.total_selected() < 8 {
                cfg.selected_factions.push(fid);
                cfg.selected_factions.sort_unstable();
                audio.play(SfxKind::UiClick);
            }
        }
    }
    y += 108.0;

    let list_w = 508.0;
    draw_text(
        &format!("CUSTOM T++ BOTS ({} found in scripts/):", cfg.available_tpp.len()),
        left,
        y + 12.0,
        15.0,
        Color::from_rgba(165, 225, 255, 255),
    );
    if ui_button(left + list_w - 66.0, y - 3.0, 66.0, 22.0, "Scan", false) {
        audio.play(SfxKind::UiClick);
        let (scripts, errs) = load_scripts_from_dir();
        cfg.available_tpp = scripts;
        cfg.selected_tpp
            .retain(|name| cfg.available_tpp.iter().any(|s| &s.name == name));
        cfg.tpp_status = if !errs.is_empty() {
            errs[0].clone()
        } else {
            format!("Loaded {} T++ script(s).", cfg.available_tpp.len())
        };
    }
    y += 24.0;

    let list_h = 104.0;
    draw_rectangle(left, y, list_w, list_h, Color::from_rgba(11, 14, 22, 255));
    draw_rectangle_lines(left, y, list_w, list_h, 1.0, Color::from_rgba(65, 82, 110, 255));

    let row_h = 24.0;
    let vis_rows = ((list_h - 6.0) / row_h).floor().max(1.0) as usize;
    let total_tpp = cfg.available_tpp.len();
    let max_scroll = total_tpp.saturating_sub(vis_rows);
    let over_tpp = mx >= left && mx <= left + list_w && my >= y && my <= y + list_h;
    if over_tpp {
        let (_, wy) = mouse_wheel();
        if wy > 0.01 {
            cfg.tpp_scroll = cfg.tpp_scroll.saturating_sub(1);
        } else if wy < -0.01 {
            cfg.tpp_scroll = (cfg.tpp_scroll + 1).min(max_scroll);
        }
    }
    if total_tpp > vis_rows {
        let track_x = left + list_w - 7.0;
        let track_y = y + 3.0;
        let track_h = (list_h - 6.0).max(12.0);
        let over_track = mx >= track_x - 3.0
            && mx <= track_x + 8.0
            && my >= track_y
            && my <= track_y + track_h;
        if over_track && is_mouse_button_pressed(MouseButton::Left) {
            cfg.tpp_scrollbar_drag = true;
        }
        if !is_mouse_button_down(MouseButton::Left) {
            cfg.tpp_scrollbar_drag = false;
        }
        if cfg.tpp_scrollbar_drag {
            let ratio = ((my - track_y) / track_h).clamp(0.0, 1.0);
            cfg.tpp_scroll = (ratio * max_scroll as f32).round() as usize;
        }
        cfg.tpp_scroll = cfg.tpp_scroll.min(max_scroll);

        draw_rectangle(track_x, track_y, 5.0, track_h, Color::from_rgba(24, 30, 44, 255));
        let thumb_ratio = (vis_rows as f32 / total_tpp as f32).clamp(0.15, 1.0);
        let thumb_h = track_h * thumb_ratio;
        let pos_ratio = cfg.tpp_scroll as f32 / max_scroll.max(1) as f32;
        let thumb_y = track_y + pos_ratio * (track_h - thumb_h);
        draw_rectangle(
            track_x,
            thumb_y,
            5.0,
            thumb_h,
            if cfg.tpp_scrollbar_drag || over_track {
                Color::from_rgba(140, 175, 225, 255)
            } else {
                Color::from_rgba(95, 125, 175, 255)
            },
        );
    } else {
        cfg.tpp_scroll = 0;
        cfg.tpp_scrollbar_drag = false;
    }

    if cfg.available_tpp.is_empty() {
        draw_text(
            "No .tpp scripts in ./scripts/ — create one in BENCHMARK (T++).",
            left + 12.0,
            y + 28.0,
            13.5,
            Color::from_rgba(130, 145, 170, 255),
        );
    } else {
        let start = cfg.tpp_scroll.min(max_scroll);
        let end = (start + vis_rows).min(total_tpp);
        let right_pad = if total_tpp > vis_rows { 10.0 } else { 2.0 };
        for (row, idx) in (start..end).enumerate() {
            let sc = &cfg.available_tpp[idx];
            let ry = y + 3.0 + row as f32 * row_h;
            let selected = cfg.selected_tpp.iter().any(|n| n == &sc.name);
            let hovered = mx >= left + 2.0
                && mx <= left + list_w - right_pad
                && my >= ry
                && my <= ry + 22.0;
            let bg = if selected {
                Color::new(sc.color.r * 0.42, sc.color.g * 0.42, sc.color.b * 0.42, 1.0)
            } else if hovered {
                Color::from_rgba(34, 42, 60, 255)
            } else {
                Color::from_rgba(18, 22, 32, 255)
            };
            draw_rectangle(left + 2.0, ry, list_w - right_pad - 2.0, 22.0, bg);
            draw_rectangle(left + 2.0, ry, 5.0, 22.0, sc.color);
            let badge = if selected { "[ON]" } else { "[  ]" };
            draw_text(
                badge,
                left + 13.0,
                ry + 15.5,
                12.5,
                if selected { GOLD } else { Color::from_rgba(110, 125, 150, 255) },
            );
            draw_text(
                &truncate_chars(&sc.name, 26),
                left + 52.0,
                ry + 15.5,
                14.0,
                if selected { WHITE } else { Color::from_rgba(180, 190, 210, 255) },
            );
            let meta = format!("T++ | {} | {}r", truncate_chars(&sc.archetype, 10), sc.rules.len());
            draw_text(
                &meta,
                left + list_w - right_pad - 165.0,
                ry + 15.5,
                12.0,
                Color::from_rgba(160, 185, 215, 255),
            );
            if hovered && is_mouse_button_pressed(MouseButton::Left) {
                if selected {
                    if cfg.total_selected() > 2 {
                        cfg.selected_tpp.retain(|n| n != &sc.name);
                        audio.play(SfxKind::UiClick);
                    }
                } else if cfg.total_selected() < 8 {
                    cfg.selected_tpp.push(sc.name.clone());
                    audio.play(SfxKind::UiClick);
                }
            }
        }
    }
    y += list_h + 14.0;

    if !cfg.tpp_status.is_empty() {
        draw_text(
            &truncate_chars(&cfg.tpp_status, 68),
            left,
            y - 2.0,
            12.0,
            Color::from_rgba(135, 170, 200, 255),
        );
    }
    y += 12.0;

    if ui_button(left + 12.0, y, 260.0, 44.0, "LAUNCH SIMULATION", true)
        || is_key_pressed(KeyCode::Enter)
    {
        let seed = cfg.seed_input.parse::<u64>().unwrap_or(0);
        let roster = cfg.build_roster();
        return MenuAction::StartSimulation(GameState::new_with_roster(
            seed,
            cfg.map_size,
            &roster,
        ));
    }
    if ui_button(left + 286.0, y, 210.0, 44.0, "BENCHMARK (T++)", false) {
        audio.play(SfxKind::UiClick);
        return MenuAction::OpenBenchmark;
    }

    MenuAction::None
}
