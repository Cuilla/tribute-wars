use crate::game::GameState;
use crate::types::{faction_profile, quota_for_map, GameConfig};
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

pub fn draw_setup_menu(cfg: &mut GameConfig) -> MenuAction {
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
    let panel_w = 560.0;
    let panel_h = 468.0;
    let px = (sw - panel_w) * 0.5;
    let py = (sh - panel_h) * 0.5;

    draw_rectangle(px, py, panel_w, panel_h, Color::from_rgba(22, 27, 39, 255));
    draw_rectangle_lines(px, py, panel_w, panel_h, 2.0, Color::from_rgba(70, 90, 125, 255));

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
        }
    }
    y += 68.0;

    draw_text(
        &format!("AI FACTIONS ({}/8 selected, min 2):", cfg.selected_factions.len()),
        left,
        y,
        17.0,
        WHITE,
    );
    y += 10.0;
    let (mx, my) = mouse_position();
    let chip_w = 116.0;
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
                if cfg.selected_factions.len() > 2 {
                    cfg.selected_factions.retain(|&id| id != fid);
                }
            } else {
                cfg.selected_factions.push(fid);
                cfg.selected_factions.sort_unstable();
            }
        }
    }
    y += 108.0;

    if ui_button(left + 12.0, y, 250.0, 44.0, "LAUNCH SIMULATION", true)
        || is_key_pressed(KeyCode::Enter)
    {
        let seed = cfg.seed_input.parse::<u64>().unwrap_or(0);
        return MenuAction::StartSimulation(GameState::new_with_factions(
            seed,
            cfg.map_size,
            &cfg.selected_factions,
        ));
    }
    if ui_button(left + 276.0, y, 200.0, 44.0, "BENCHMARK (T++)", false) {
        return MenuAction::OpenBenchmark;
    }

    MenuAction::None
}
