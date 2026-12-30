mod audio;
mod benchmark;
mod game;
mod grid;
mod log_window;
mod render;
mod rng;
mod tpp;
mod types;
mod ui;

use audio::{AudioEngine, SfxKind};
use benchmark::BenchmarkState;
use game::GameState;
use macroquad::prelude::*;
use types::{AppScreen, GameConfig, SidebarAction};
use ui::{draw_setup_menu, MenuAction};

fn game_window_conf() -> Conf {
    Conf {
        window_title: "Tribute Wars: AI Spectator Arena".to_string(),
        window_width: 1280,
        window_height: 820,
        window_resizable: true,
        ..Default::default()
    }
}

fn log_window_conf() -> Conf {
    Conf {
        window_title: "Tribute Wars: AI Decision Log".to_string(),
        window_width: 780,
        window_height: 540,
        window_resizable: true,
        ..Default::default()
    }
}

async fn run_game() {
    let mut audio = AudioEngine::load().await;
    let mut screen = AppScreen::Menu;
    let (available_tpp, tpp_errs) = tpp::load_scripts_from_dir();
    let tpp_status = if !tpp_errs.is_empty() {
        tpp_errs[0].clone()
    } else if available_tpp.is_empty() {
        String::new()
    } else {
        format!("Loaded {} T++ script(s).", available_tpp.len())
    };
    let mut cfg = GameConfig {
        seed_input: "202607".to_string(),
        map_size: 48,
        selected_factions: vec![0, 1, 2, 3],
        available_tpp,
        selected_tpp: Vec::new(),
        tpp_scroll: 0,
        tpp_scrollbar_drag: false,
        tpp_status,
    };
    let mut game: Option<GameState> = None;
    let mut bench: Option<BenchmarkState> = None;

    loop {
        match screen {
            AppScreen::Menu => match draw_setup_menu(&mut cfg, &mut audio) {
                MenuAction::StartSimulation(new_game) => {
                    audio.play(SfxKind::StartSim);
                    game = Some(new_game);
                    screen = AppScreen::Simulation;
                }
                MenuAction::OpenBenchmark => {
                    bench = Some(BenchmarkState::new());
                    screen = AppScreen::Benchmark;
                }
                MenuAction::None => {}
            },
            AppScreen::Simulation => {
                if is_key_pressed(KeyCode::M) {
                    audio.toggle_mute();
                    if !audio.muted {
                        audio.play(SfxKind::UiClick);
                    }
                }
                if let Some(ref mut g) = game {
                    let dt = get_frame_time().min(0.05);
                    g.update(dt);
                    audio.play_queue(&mut g.sfx_queue);
                    let action = g.draw(audio.muted, audio.volume);
                    audio.play_queue(&mut g.sfx_queue);
                    match action {
                        SidebarAction::Menu => {
                            audio.play(SfxKind::UiClick);
                            game = None;
                            screen = AppScreen::Menu;
                        }
                        SidebarAction::Restart => {
                            g.restart();
                            audio.play(SfxKind::StartSim);
                        }
                        SidebarAction::ToggleMute => {
                            audio.toggle_mute();
                            if !audio.muted {
                                audio.play(SfxKind::UiClick);
                            }
                        }
                        SidebarAction::VolumeDown => {
                            audio.adjust_volume(-0.10);
                            audio.play(SfxKind::UiClick);
                        }
                        SidebarAction::VolumeUp => {
                            audio.adjust_volume(0.10);
                            audio.play(SfxKind::UiClick);
                        }
                        SidebarAction::None => {}
                    }
                }
            }
            AppScreen::Benchmark => {
                if is_key_pressed(KeyCode::M) {
                    audio.toggle_mute();
                    if !audio.muted {
                        audio.play(SfxKind::UiClick);
                    }
                }
                if let Some(ref mut b) = bench {
                    let dt = get_frame_time().min(0.05);
                    if b.draw(dt) {
                        audio.play(SfxKind::UiClick);
                        bench = None;
                        let (scripts, errs) = tpp::load_scripts_from_dir();
                        cfg.available_tpp = scripts;
                        cfg.selected_tpp
                            .retain(|name| cfg.available_tpp.iter().any(|s| &s.name == name));
                        cfg.tpp_status = if !errs.is_empty() {
                            errs[0].clone()
                        } else {
                            format!("Loaded {} T++ script(s).", cfg.available_tpp.len())
                        };
                        screen = AppScreen::Menu;
                    }
                }
            }
        }

        next_frame().await;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 3 && args[1] == "--log-window" {
        let ipc_path = args[2].clone();
        macroquad::Window::from_config(log_window_conf(), log_window::run_log_window(ipc_path));
    } else {
        macroquad::Window::from_config(game_window_conf(), run_game());
    }
}
