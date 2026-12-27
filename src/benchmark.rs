use crate::game::GameState;
use crate::rng::SeededRng;
use crate::tpp::{parse_tpp, starter_template, TppScript};
use crate::types::{faction_profile, truncate_chars, BuildingKind};
use crate::ui::ui_button;
use macroquad::miniquad::window::{clipboard_get, clipboard_set};
use macroquad::prelude::*;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

#[derive(Clone, Debug)]
struct ParticipantStat {
    name: String,
    is_custom: bool,
    color: Color,
    games: usize,
    wins: usize,
    elim_quota: usize,
    elim_combat: usize,
    sum_cycles: f64,
    sum_rewards: f64,
    sum_mined: f64,
    sum_peak_buildings: f64,
}

#[derive(Clone, Debug, Default)]
struct BenchmarkSnapshot {
    running: bool,
    completed: usize,
    total: usize,
    draws: usize,
    elapsed_secs: f32,
    stats: Vec<ParticipantStat>,
}

pub struct BenchmarkState {
    scripts: Vec<Arc<TppScript>>,
    selected_script: Option<usize>,
    scripts_scroll: usize,
    scripts_scrollbar_drag: bool,
    include_builtins: [bool; 8],
    map_size: usize,
    num_matches: usize,
    seed_input: String,

    editor_text: String,
    editor_focused: bool,
    editor_scroll: usize,
    status_msg: String,
    status_is_err: bool,
    copy_timer: f32,

    snapshot: Arc<Mutex<BenchmarkSnapshot>>,
    cancel_flag: Arc<AtomicBool>,
    worker_thread: Option<thread::JoinHandle<()>>,
}

impl BenchmarkState {
    pub fn new() -> Self {
        let mut state = Self {
            scripts: Vec::new(),
            selected_script: None,
            scripts_scroll: 0,
            scripts_scrollbar_drag: false,
            include_builtins: [false; 8],
            map_size: 48,
            num_matches: 25,
            seed_input: "202607".to_string(),
            editor_text: starter_template("My Bot"),
            editor_focused: false,
            editor_scroll: 0,
            status_msg: "Load .tpp files from ./scripts/ or write a script below.".to_string(),
            status_is_err: false,
            copy_timer: 0.0,
            snapshot: Arc::new(Mutex::new(BenchmarkSnapshot::default())),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            worker_thread: None,
        };
        state.scan_scripts_dir();
        if !state.scripts.is_empty() {
            state.selected_script = Some(0);
            state.editor_text = state.scripts[0].source.clone();
        }
        state
    }

    pub fn scan_scripts_dir(&mut self) {
        let dir = Path::new("scripts");
        let _ = fs::create_dir_all(dir);
        let Ok(read_dir) = fs::read_dir(dir) else {
            return;
        };
        let mut paths = Vec::new();
        for entry in read_dir.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("tpp") {
                paths.push(p);
            }
        }
        paths.sort();

        let mut loaded = 0usize;
        let mut errors = Vec::new();
        for (idx, path) in paths.iter().enumerate() {
            let Ok(src) = fs::read_to_string(path) else {
                continue;
            };
            match parse_tpp(&src, idx) {
                Ok(script) => {
                    let arc = Arc::new(script);
                    if let Some(pos) = self.scripts.iter().position(|s| s.name == arc.name) {
                        self.scripts[pos] = arc;
                    } else {
                        self.scripts.push(arc);
                    }
                    loaded += 1;
                }
                Err(e) => {
                    let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
                    errors.push(format!("{}: {}", fname, e));
                }
            }
        }
        if !errors.is_empty() {
            self.status_msg = format!("Loaded {}, error: {}", loaded, errors[0]);
            self.status_is_err = true;
        } else {
            self.status_msg = format!("Loaded {} T++ script(s) from ./scripts/", loaded);
            self.status_is_err = false;
        }
    }

    fn save_and_add_editor_script(&mut self) {
        let color_idx = self.scripts.len();
        match parse_tpp(&self.editor_text, color_idx) {
            Ok(script) => {
                let name = script.name.clone();
                let safe_name: String = name
                    .chars()
                    .map(|c| {
                        if c.is_ascii_alphanumeric() {
                            c.to_ascii_lowercase()
                        } else {
                            '_'
                        }
                    })
                    .collect();
                let safe_name = safe_name.trim_matches('_');
                let fname = if safe_name.is_empty() {
                    "custom_ai".to_string()
                } else {
                    safe_name.to_string()
                };
                let _ = fs::create_dir_all("scripts");
                let path = Path::new("scripts").join(format!("{}.tpp", fname));
                let _ = fs::write(&path, &self.editor_text);

                let arc = Arc::new(script);
                let target_idx = if let Some(pos) = self.scripts.iter().position(|s| s.name == name)
                {
                    self.scripts[pos] = arc;
                    pos
                } else {
                    self.scripts.push(arc);
                    self.scripts.len() - 1
                };
                self.selected_script = Some(target_idx);
                let vis = 5usize;
                if target_idx < self.scripts_scroll {
                    self.scripts_scroll = target_idx;
                } else if target_idx >= self.scripts_scroll + vis {
                    self.scripts_scroll = target_idx + 1 - vis;
                }
                self.status_msg = format!("Saved & added \"{}\" -> scripts/{}.tpp", name, fname);
                self.status_is_err = false;
            }
            Err(err) => {
                self.status_msg = err;
                self.status_is_err = true;
            }
        }
    }

    fn stop_running(&mut self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
        if let Some(handle) = self.worker_thread.take() {
            let _ = handle.join();
        }
        if let Ok(mut snap) = self.snapshot.lock() {
            snap.running = false;
        }
    }

    fn start_benchmark(&mut self) {
        self.stop_running();

        let mut participants: Vec<(String, bool, Color, usize, Option<Arc<TppScript>>)> =
            Vec::new();
        for s in &self.scripts {
            participants.push((s.name.clone(), true, s.color, 0, Some(Arc::clone(s))));
        }
        for fid in 0..8usize {
            if self.include_builtins[fid] {
                let p = faction_profile(fid);
                participants.push((p.short_name.to_string(), false, p.color, fid, None));
            }
        }

        if participants.len() < 2 {
            self.status_msg = "Add at least 2 scripts (or enable built-in AIs) to benchmark!".to_string();
            self.status_is_err = true;
            return;
        }

        let total = self.num_matches;
        let map_size = self.map_size;
        let base_seed = self.seed_input.parse::<u64>().unwrap_or(202607);
        let roster_size = participants.len().min(8);
        let dt = 1.0 / 30.0;
        let max_sim_time = 35.0 * 14.0;

        let init_stats: Vec<ParticipantStat> = participants
            .iter()
            .map(|(name, is_custom, color, _, _)| ParticipantStat {
                name: name.clone(),
                is_custom: *is_custom,
                color: *color,
                games: 0,
                wins: 0,
                elim_quota: 0,
                elim_combat: 0,
                sum_cycles: 0.0,
                sum_rewards: 0.0,
                sum_mined: 0.0,
                sum_peak_buildings: 0.0,
            })
            .collect();

        if let Ok(mut snap) = self.snapshot.lock() {
            *snap = BenchmarkSnapshot {
                running: true,
                completed: 0,
                total,
                draws: 0,
                elapsed_secs: 0.0,
                stats: init_stats,
            };
        }

        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel_flag = Arc::clone(&cancel);
        let snap_arc = Arc::clone(&self.snapshot);
        self.status_msg = format!("Running {} matches ({} participants)...", total, participants.len());
        self.status_is_err = false;

        let handle = thread::spawn(move || {
            let start = Instant::now();
            let mut shuffle_rng = SeededRng::new(base_seed ^ 0xA24B_AED4_963E_E407);
            let n_part = participants.len();

            // Pre-assign match rosters so every participant gets balanced appearances
            let mut jobs: Vec<(u64, Vec<usize>)> = Vec::with_capacity(total);
            for m in 0..total {
                let mut pool: Vec<usize> = (0..n_part).collect();
                for k in (1..pool.len()).rev() {
                    let j = shuffle_rng.range_usize(0, k + 1);
                    pool.swap(k, j);
                }
                let roster = pool[..roster_size].to_vec();
                let seed = base_seed.wrapping_add(m as u64 * 7919);
                jobs.push((seed, roster));
            }

            let threads = 4usize.min(total.max(1));
            let queue = Arc::new(Mutex::new(jobs.into_iter()));

            std::thread::scope(|s| {
                let mut workers = Vec::new();
                for _ in 0..threads {
                    let q = Arc::clone(&queue);
                    let c = Arc::clone(&cancel);
                    let sn = Arc::clone(&snap_arc);
                    let parts = &participants;
                    workers.push(s.spawn(move || loop {
                        if c.load(Ordering::Relaxed) {
                            break;
                        }
                        let next_job = {
                            let Ok(mut lock) = q.lock() else { break };
                            lock.next()
                        };
                        let Some((seed, roster_indices)) = next_job else {
                            break;
                        };

                        let entries: Vec<(usize, Option<Arc<TppScript>>)> = roster_indices
                            .iter()
                            .map(|&pidx| (parts[pidx].3, parts[pidx].4.clone()))
                            .collect();
                        let mut st = GameState::new_for_benchmark(seed, map_size, &entries);
                        let mut elim_cycle = vec![0u32; roster_indices.len()];
                        let mut peak_bld = vec![0usize; roster_indices.len()];
                        let mut tick = 0usize;

                        while !st.winner_announced && st.sim_time < max_sim_time {
                            if tick % 30 == 0 && c.load(Ordering::Relaxed) {
                                return;
                            }
                            st.step_headless(dt);
                            tick += 1;
                            for (idx, p) in st.players.iter().enumerate() {
                                if !p.alive && elim_cycle[idx] == 0 {
                                    elim_cycle[idx] = st.cycle_number;
                                }
                            }
                            if tick % 30 == 0 {
                                let mut bc = vec![0usize; roster_indices.len()];
                                for b in &st.buildings {
                                    if b.alive
                                        && matches!(
                                            b.kind,
                                            BuildingKind::Wall
                                                | BuildingKind::Door
                                                | BuildingKind::Turret
                                                | BuildingKind::Reactor
                                                | BuildingKind::House
                                        )
                                    {
                                        bc[b.owner] += 1;
                                    }
                                }
                                for idx in 0..roster_indices.len() {
                                    if bc[idx] > peak_bld[idx] {
                                        peak_bld[idx] = bc[idx];
                                    }
                                }
                            }
                        }

                        let alive: Vec<usize> = st
                            .players
                            .iter()
                            .filter(|p| p.alive)
                            .map(|p| p.id)
                            .collect();

                        if let Ok(mut snap) = sn.lock() {
                            snap.completed += 1;
                            snap.elapsed_secs = start.elapsed().as_secs_f32();
                            if alive.len() == 1 {
                                let w_part = roster_indices[alive[0]];
                                snap.stats[w_part].wins += 1;
                            } else {
                                snap.draws += 1;
                            }
                            for (idx, &pidx) in roster_indices.iter().enumerate() {
                                let p = &st.players[idx];
                                let stat = &mut snap.stats[pidx];
                                stat.games += 1;
                                if p.alive {
                                    stat.sum_cycles += st.cycle_number as f64;
                                } else {
                                    stat.sum_cycles += elim_cycle[idx].max(1) as f64;
                                    if p.eliminated_reason.contains("Quota") {
                                        stat.elim_quota += 1;
                                    } else {
                                        stat.elim_combat += 1;
                                    }
                                }
                                stat.sum_rewards += p.rewards.len() as f64;
                                stat.sum_mined += p.total_mined as f64;
                                stat.sum_peak_buildings += peak_bld[idx] as f64;
                            }
                        }
                    }));
                }
                for w in workers {
                    let _ = w.join();
                }
            });

            if let Ok(mut snap) = snap_arc.lock() {
                snap.running = false;
                snap.elapsed_secs = start.elapsed().as_secs_f32();
            }
        });

        self.worker_thread = Some(handle);
    }

    fn copy_results_table(&mut self) {
        let Ok(snap) = self.snapshot.lock() else { return };
        let mut sorted = snap.stats.clone();
        sorted.sort_by(|a, b| {
            let wa = if a.games > 0 { a.wins as f64 / a.games as f64 } else { 0.0 };
            let wb = if b.games > 0 { b.wins as f64 / b.games as f64 } else { 0.0 };
            wb.partial_cmp(&wa)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    let ca = if a.games > 0 { a.sum_cycles / a.games as f64 } else { 0.0 };
                    let cb = if b.games > 0 { b.sum_cycles / b.games as f64 } else { 0.0 };
                    cb.partial_cmp(&ca).unwrap_or(std::cmp::Ordering::Equal)
                })
        });
        let mut out = format!(
            "| # | AI | Type | Games | Wins | Win% | AvgCyc | QuotaE | CmbtE | AvgRw | AvgMin | PkBld |\r\n"
        );
        out.push_str("|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|\r\n");
        for (i, s) in sorted.iter().enumerate() {
            let g = s.games.max(1) as f64;
            let wp = 100.0 * s.wins as f64 / g;
            let tag = if s.is_custom { "T++" } else { "AI" };
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} | {:.1}% | {:.2} | {} | {} | {:.2} | {:.0} | {:.1} |\r\n",
                i + 1,
                s.name,
                tag,
                s.games,
                s.wins,
                wp,
                s.sum_cycles / g,
                s.elim_quota,
                s.elim_combat,
                s.sum_rewards / g,
                s.sum_mined / g,
                s.sum_peak_buildings / g,
            ));
        }
        clipboard_set(&out);
        self.copy_timer = 1.6;
    }

    pub fn draw(&mut self, dt: f32) -> bool {
        self.copy_timer = (self.copy_timer - dt).max(0.0);
        clear_background(Color::from_rgba(14, 17, 25, 255));

        let sw = screen_width();
        let sh = screen_height();
        let left_w = 470.0_f32.min(sw * 0.44);
        let right_x = left_w + 10.0;
        let right_w = (sw - right_x - 10.0).max(300.0);
        let mut go_menu = false;

        // Top header bar
        draw_rectangle(0.0, 0.0, sw, 42.0, Color::from_rgba(22, 27, 40, 255));
        draw_line(0.0, 42.0, sw, 42.0, 1.5, Color::from_rgba(70, 90, 125, 255));
        draw_text("BENCHMARK MODE : T++ ARENA", 16.0, 27.0, 22.0, GOLD);
        if ui_button(sw - 110.0, 8.0, 96.0, 26.0, "Back Menu", false) {
            self.stop_running();
            go_menu = true;
        }

        // ============ LEFT PANEL: SCRIPTS & T++ EDITOR ============
        let lx = 10.0;
        let lw = left_w - 10.0;
        let mut ly = 54.0;

        draw_text("T++ SCRIPTS", lx, ly + 12.0, 16.0, Color::from_rgba(195, 210, 235, 255));
        if ui_button(lx + lw - 196.0, ly - 3.0, 62.0, 22.0, "+ New", false) {
            let num = self.scripts.len() + 1;
            self.editor_text = starter_template(&format!("Custom {}", num));
            self.editor_focused = true;
            self.editor_scroll = 0;
            self.status_msg = "Editing new T++ script. Click 'Save & Add' when ready.".to_string();
            self.status_is_err = false;
        }
        if ui_button(lx + lw - 130.0, ly - 3.0, 64.0, 22.0, "Scan", false) {
            self.scan_scripts_dir();
        }
        if ui_button(lx + lw - 62.0, ly - 3.0, 62.0, 22.0, "Remove", false) {
            if let Some(sel) = self.selected_script {
                if sel < self.scripts.len() {
                    let removed = self.scripts.remove(sel);
                    self.selected_script = if self.scripts.is_empty() {
                        None
                    } else {
                        Some(sel.min(self.scripts.len() - 1))
                    };
                    self.status_msg = format!("Removed \"{}\"", removed.name);
                    self.status_is_err = false;
                }
            }
        }
        ly += 24.0;

        let list_h = 124.0;
        draw_rectangle(lx, ly, lw, list_h, Color::from_rgba(10, 13, 20, 255));
        draw_rectangle_lines(lx, ly, lw, list_h, 1.0, Color::from_rgba(55, 68, 92, 255));
        let (mx, my) = mouse_position();
        let row_h = 23.0;
        let vis_scripts = ((list_h - 6.0) / row_h).floor().max(1.0) as usize;
        let total_scripts = self.scripts.len();
        let max_scripts_scroll = total_scripts.saturating_sub(vis_scripts);
        let over_scripts = mx >= lx && mx <= lx + lw && my >= ly && my <= ly + list_h;
        if over_scripts {
            let (_, wy) = mouse_wheel();
            if wy > 0.01 {
                self.scripts_scroll = self.scripts_scroll.saturating_sub(1);
            } else if wy < -0.01 {
                self.scripts_scroll = (self.scripts_scroll + 1).min(max_scripts_scroll);
            }
        }
        if total_scripts > vis_scripts {
            let track_x = lx + lw - 7.0;
            let track_y = ly + 3.0;
            let track_h = (list_h - 6.0).max(12.0);
            let over_track = mx >= track_x - 3.0
                && mx <= track_x + 8.0
                && my >= track_y
                && my <= track_y + track_h;
            if over_track && is_mouse_button_pressed(MouseButton::Left) {
                self.scripts_scrollbar_drag = true;
            }
            if !is_mouse_button_down(MouseButton::Left) {
                self.scripts_scrollbar_drag = false;
            }
            if self.scripts_scrollbar_drag {
                let ratio = ((my - track_y) / track_h).clamp(0.0, 1.0);
                self.scripts_scroll = (ratio * max_scripts_scroll as f32).round() as usize;
            }
            self.scripts_scroll = self.scripts_scroll.min(max_scripts_scroll);

            draw_rectangle(track_x, track_y, 5.0, track_h, Color::from_rgba(24, 30, 44, 255));
            let thumb_ratio = (vis_scripts as f32 / total_scripts as f32).clamp(0.15, 1.0);
            let thumb_h = track_h * thumb_ratio;
            let pos_ratio = self.scripts_scroll as f32 / max_scripts_scroll.max(1) as f32;
            let thumb_y = track_y + pos_ratio * (track_h - thumb_h);
            draw_rectangle(
                track_x,
                thumb_y,
                5.0,
                thumb_h,
                if self.scripts_scrollbar_drag || over_track {
                    Color::from_rgba(140, 175, 225, 255)
                } else {
                    Color::from_rgba(95, 125, 175, 255)
                },
            );
        } else {
            self.scripts_scroll = 0;
            self.scripts_scrollbar_drag = false;
        }

        if self.scripts.is_empty() {
            draw_text(
                "No T++ scripts added yet.",
                lx + 10.0,
                ly + 24.0,
                14.0,
                Color::from_rgba(130, 145, 170, 255),
            );
        } else {
            let start = self.scripts_scroll.min(max_scripts_scroll);
            let end = (start + vis_scripts).min(total_scripts);
            let right_pad = if total_scripts > vis_scripts { 10.0 } else { 2.0 };
            for (row, idx) in (start..end).enumerate() {
                let sc = &self.scripts[idx];
                let ry = ly + 4.0 + row as f32 * row_h;
                let selected = self.selected_script == Some(idx);
                let hovered = mx >= lx + 2.0
                    && mx <= lx + lw - right_pad
                    && my >= ry
                    && my <= ry + 21.0;
                let bg = if selected {
                    Color::from_rgba(44, 62, 92, 255)
                } else if hovered {
                    Color::from_rgba(28, 36, 52, 255)
                } else {
                    Color::from_rgba(18, 22, 32, 255)
                };
                draw_rectangle(lx + 2.0, ry, lw - right_pad - 2.0, 21.0, bg);
                draw_rectangle(lx + 2.0, ry, 5.0, 21.0, sc.color);
                draw_text(&truncate_chars(&sc.name, 20), lx + 14.0, ry + 15.0, 14.0, WHITE);
                let rinfo = format!("{} | {}r", truncate_chars(&sc.archetype, 9), sc.rules.len());
                draw_text(
                    &rinfo,
                    lx + lw - right_pad - 116.0,
                    ry + 15.0,
                    12.0,
                    Color::from_rgba(150, 170, 200, 255),
                );
                if hovered && is_mouse_button_pressed(MouseButton::Left) {
                    self.selected_script = Some(idx);
                    self.editor_text = sc.source.clone();
                    self.editor_scroll = 0;
                    self.editor_focused = true;
                }
            }
        }
        ly += list_h + 10.0;

        // Built-in opponents toggle strip
        draw_text(
            "BUILT-IN OPPONENTS:",
            lx,
            ly + 11.0,
            13.0,
            Color::from_rgba(170, 185, 210, 255),
        );
        ly += 18.0;
        let bw = (lw - 7.0 * 4.0) / 8.0;
        for fid in 0..8usize {
            let p = faction_profile(fid);
            let bx = lx + fid as f32 * (bw + 4.0);
            let active = self.include_builtins[fid];
            let hovered = mx >= bx && mx <= bx + bw && my >= ly && my <= ly + 22.0;
            let bg = if active {
                Color::new(p.color.r * 0.55, p.color.g * 0.55, p.color.b * 0.55, 1.0)
            } else if hovered {
                Color::from_rgba(44, 52, 70, 255)
            } else {
                Color::from_rgba(24, 29, 42, 255)
            };
            draw_rectangle(bx, ly, bw, 22.0, bg);
            draw_rectangle_lines(
                bx,
                ly,
                bw,
                22.0,
                1.0,
                if active { p.color } else { Color::from_rgba(65, 78, 102, 255) },
            );
            let short = &p.short_name[..3];
            let dims = measure_text(short, None, 12, 1.0);
            draw_text(short, bx + (bw - dims.width) * 0.5, ly + 15.0, 12.0, WHITE);
            if hovered && is_mouse_button_pressed(MouseButton::Left) {
                self.include_builtins[fid] = !self.include_builtins[fid];
            }
        }
        ly += 30.0;

        // T++ Editor header
        draw_text(
            "T++ SCRIPT EDITOR",
            lx,
            ly + 12.0,
            15.0,
            Color::from_rgba(195, 210, 235, 255),
        );
        if ui_button(lx + lw - 166.0, ly - 3.0, 68.0, 22.0, "Paste", false) {
            if let Some(clip) = clipboard_get() {
                self.editor_text = clip;
                self.editor_scroll = 0;
                self.editor_focused = true;
                self.status_msg = "Pasted script from clipboard.".to_string();
                self.status_is_err = false;
            }
        }
        if ui_button(lx + lw - 94.0, ly - 3.0, 94.0, 22.0, "Save & Add", true) {
            self.save_and_add_editor_script();
        }
        ly += 24.0;

        let status_h = 28.0;
        let ed_h = (sh - ly - status_h - 14.0).max(160.0);
        let ed_hovered = mx >= lx && mx <= lx + lw && my >= ly && my <= ly + ed_h;
        if is_mouse_button_pressed(MouseButton::Left) {
            self.editor_focused = ed_hovered;
        }
        draw_rectangle(lx, ly, lw, ed_h, Color::from_rgba(9, 12, 18, 255));
        draw_rectangle_lines(
            lx,
            ly,
            lw,
            ed_h,
            if self.editor_focused { 1.6 } else { 1.0 },
            if self.editor_focused {
                Color::from_rgba(100, 180, 255, 255)
            } else {
                Color::from_rgba(55, 68, 92, 255)
            },
        );

        if self.editor_focused {
            let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
            if ctrl && is_key_pressed(KeyCode::V) {
                if let Some(clip) = clipboard_get() {
                    self.editor_text.push_str(&clip);
                }
            } else {
                while let Some(c) = get_char_pressed() {
                    if c.is_ascii_graphic() || c == ' ' {
                        self.editor_text.push(c);
                    }
                }
                if is_key_pressed(KeyCode::Enter) {
                    self.editor_text.push('\n');
                }
                if is_key_pressed(KeyCode::Tab) {
                    self.editor_text.push_str("    ");
                }
                if is_key_pressed(KeyCode::Backspace) {
                    self.editor_text.pop();
                }
            }
        }

        let lines: Vec<&str> = self.editor_text.split('\n').collect();
        let line_h = 15.5;
        let vis_lines = (ed_h / line_h).floor().max(1.0) as usize;
        let max_scroll = lines.len().saturating_sub(vis_lines);
        if ed_hovered {
            let (_, wy) = mouse_wheel();
            if wy > 0.01 {
                self.editor_scroll = self.editor_scroll.saturating_sub(3);
            } else if wy < -0.01 {
                self.editor_scroll = (self.editor_scroll + 3).min(max_scroll);
            }
        }
        self.editor_scroll = self.editor_scroll.min(max_scroll);

        let end = (self.editor_scroll + vis_lines).min(lines.len());
        let max_chars = ((lw - 42.0) / 6.7).max(20.0) as usize;
        for (row, l_idx) in (self.editor_scroll..end).enumerate() {
            let ry = ly + 13.0 + row as f32 * line_h;
            let lnum = format!("{:>2}", l_idx + 1);
            draw_text(&lnum, lx + 6.0, ry, 12.0, Color::from_rgba(90, 105, 130, 255));
            let line_txt = lines[l_idx];
            let lcol = if line_txt.trim_start().starts_with("//") {
                Color::from_rgba(110, 135, 120, 255)
            } else if line_txt.trim_start().starts_with("when ")
                || line_txt.trim_start().starts_with("if ")
                || line_txt.trim_start().starts_with("ai ")
            {
                Color::from_rgba(130, 200, 255, 255)
            } else {
                Color::from_rgba(220, 226, 238, 255)
            };
            draw_text(&truncate_chars(line_txt, max_chars), lx + 28.0, ry, 12.5, lcol);
        }

        // Status line
        let sy = ly + ed_h + 6.0;
        let scol = if self.status_is_err {
            Color::from_rgba(255, 110, 100, 255)
        } else {
            Color::from_rgba(130, 235, 165, 255)
        };
        draw_text(
            &truncate_chars(&self.status_msg, ((lw / 6.6) as usize).max(30)),
            lx + 2.0,
            sy + 14.0,
            13.0,
            scol,
        );

        // ============ RIGHT PANEL: CONTROLS & RESULTS TABLE ============
        let mut ry = 54.0;
        draw_rectangle(right_x, ry, right_w, 72.0, Color::from_rgba(22, 27, 40, 255));
        draw_rectangle_lines(right_x, ry, right_w, 72.0, 1.0, Color::from_rgba(60, 75, 102, 255));

        let mut cx = right_x + 12.0;
        draw_text("MAP:", cx, ry + 22.0, 13.0, LIGHTGRAY);
        cx += 40.0;
        for sz in [28usize, 38, 48, 60] {
            if ui_button(cx, ry + 6.0, 34.0, 24.0, &sz.to_string(), self.map_size == sz) {
                self.map_size = sz;
            }
            cx += 38.0;
        }

        cx += 10.0;
        draw_text("MATCHES:", cx, ry + 22.0, 13.0, LIGHTGRAY);
        cx += 72.0;
        for n in [10usize, 25, 50, 100] {
            if ui_button(cx, ry + 6.0, 38.0, 24.0, &n.to_string(), self.num_matches == n) {
                self.num_matches = n;
            }
            cx += 42.0;
        }

        let snap = self.snapshot.lock().map(|s| s.clone()).unwrap_or_default();
        if snap.running {
            if ui_button(right_x + right_w - 150.0, ry + 6.0, 138.0, 28.0, "STOP", true) {
                self.stop_running();
            }
        } else if ui_button(
            right_x + right_w - 150.0,
            ry + 6.0,
            138.0,
            28.0,
            "RUN BENCHMARK",
            true,
        ) {
            self.start_benchmark();
        }

        // Progress bar
        let prog_w = (right_w - 170.0).max(120.0);
        let prog = if snap.total > 0 {
            (snap.completed as f32 / snap.total as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        draw_rectangle(right_x + 12.0, ry + 42.0, prog_w, 18.0, Color::from_rgba(12, 15, 22, 255));
        draw_rectangle(
            right_x + 12.0,
            ry + 42.0,
            prog_w * prog,
            18.0,
            if snap.running {
                Color::from_rgba(70, 175, 255, 255)
            } else {
                Color::from_rgba(70, 210, 125, 255)
            },
        );
        let ptxt = format!(
            "Matches: {}/{} | Draws: {} | {:.1}s",
            snap.completed, snap.total, snap.draws, snap.elapsed_secs
        );
        draw_text(&ptxt, right_x + 20.0, ry + 55.0, 13.0, WHITE);

        let copy_lbl = if self.copy_timer > 0.0 {
            "Copied!"
        } else {
            "Copy Table"
        };
        if ui_button(
            right_x + right_w - 150.0,
            ry + 40.0,
            138.0,
            22.0,
            copy_lbl,
            self.copy_timer > 0.0,
        ) {
            self.copy_results_table();
        }

        ry += 84.0;
        let tbl_h = (sh - ry - 14.0).max(180.0);
        draw_rectangle(right_x, ry, right_w, tbl_h, Color::from_rgba(10, 13, 20, 255));
        draw_rectangle_lines(right_x, ry, right_w, tbl_h, 1.0, Color::from_rgba(55, 68, 92, 255));

        // Table header
        draw_rectangle(right_x + 1.0, ry + 1.0, right_w - 2.0, 26.0, Color::from_rgba(28, 35, 50, 255));
        let cols = [
            ("#", 10.0),
            ("AI Name", 36.0),
            ("Type", 180.0),
            ("G", 224.0),
            ("W", 258.0),
            ("Win%", 296.0),
            ("AvgCyc", 386.0),
            ("QuotaE", 448.0),
            ("CmbtE", 506.0),
            ("AvgRw", 560.0),
            ("AvgMin", 616.0),
            ("PkBld", 678.0),
        ];
        for (lbl, ox) in cols {
            if ox + 30.0 < right_w {
                draw_text(lbl, right_x + ox, ry + 18.0, 13.0, Color::from_rgba(195, 210, 235, 255));
            }
        }

        let mut sorted = snap.stats.clone();
        sorted.sort_by(|a, b| {
            let wa = if a.games > 0 { a.wins as f64 / a.games as f64 } else { 0.0 };
            let wb = if b.games > 0 { b.wins as f64 / b.games as f64 } else { 0.0 };
            wb.partial_cmp(&wa)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    let ca = if a.games > 0 { a.sum_cycles / a.games as f64 } else { 0.0 };
                    let cb = if b.games > 0 { b.sum_cycles / b.games as f64 } else { 0.0 };
                    cb.partial_cmp(&ca).unwrap_or(std::cmp::Ordering::Equal)
                })
        });

        if sorted.is_empty() {
            draw_text(
                "Add T++ scripts (or toggle built-in AIs) and click RUN BENCHMARK.",
                right_x + 16.0,
                ry + 54.0,
                14.5,
                Color::from_rgba(140, 155, 180, 255),
            );
        } else {
            for (rank, st) in sorted.iter().enumerate() {
                let row_y = ry + 30.0 + rank as f32 * 28.0;
                if row_y + 24.0 > ry + tbl_h {
                    break;
                }
                if rank % 2 == 1 {
                    draw_rectangle(
                        right_x + 1.0,
                        row_y,
                        right_w - 2.0,
                        26.0,
                        Color::from_rgba(18, 22, 32, 200),
                    );
                }
                let g = st.games.max(1) as f64;
                let wp = if st.games > 0 { 100.0 * st.wins as f64 / g } else { 0.0 };

                draw_text(&format!("{}", rank + 1), right_x + 10.0, row_y + 18.0, 13.5, GOLD);
                draw_rectangle(right_x + 36.0, row_y + 5.0, 5.0, 16.0, st.color);
                draw_text(
                    &truncate_chars(&st.name, 18),
                    right_x + 46.0,
                    row_y + 18.0,
                    13.5,
                    WHITE,
                );
                draw_text(
                    if st.is_custom { "T++" } else { "AI" },
                    right_x + 180.0,
                    row_y + 18.0,
                    12.5,
                    if st.is_custom {
                        Color::from_rgba(120, 235, 255, 255)
                    } else {
                        Color::from_rgba(170, 180, 200, 255)
                    },
                );
                draw_text(&format!("{}", st.games), right_x + 224.0, row_y + 18.0, 13.0, LIGHTGRAY);
                draw_text(&format!("{}", st.wins), right_x + 258.0, row_y + 18.0, 13.0, WHITE);

                let bar_w = 78.0;
                draw_rectangle(
                    right_x + 296.0,
                    row_y + 6.0,
                    bar_w,
                    14.0,
                    Color::from_rgba(24, 30, 44, 255),
                );
                draw_rectangle(
                    right_x + 296.0,
                    row_y + 6.0,
                    bar_w * (wp as f32 / 100.0).clamp(0.0, 1.0),
                    14.0,
                    st.color,
                );
                draw_text(
                    &format!("{:.1}%", wp),
                    right_x + 302.0,
                    row_y + 17.5,
                    12.5,
                    WHITE,
                );

                if 386.0 + 30.0 < right_w {
                    draw_text(
                        &format!("{:.2}", st.sum_cycles / g),
                        right_x + 386.0,
                        row_y + 18.0,
                        13.0,
                        LIGHTGRAY,
                    );
                }
                if 448.0 + 30.0 < right_w {
                    draw_text(
                        &format!("{}", st.elim_quota),
                        right_x + 448.0,
                        row_y + 18.0,
                        13.0,
                        Color::from_rgba(255, 165, 120, 255),
                    );
                }
                if 506.0 + 30.0 < right_w {
                    draw_text(
                        &format!("{}", st.elim_combat),
                        right_x + 506.0,
                        row_y + 18.0,
                        13.0,
                        Color::from_rgba(255, 115, 115, 255),
                    );
                }
                if 560.0 + 30.0 < right_w {
                    draw_text(
                        &format!("{:.2}", st.sum_rewards / g),
                        right_x + 560.0,
                        row_y + 18.0,
                        13.0,
                        GOLD,
                    );
                }
                if 616.0 + 30.0 < right_w {
                    draw_text(
                        &format!("{:.0}", st.sum_mined / g),
                        right_x + 616.0,
                        row_y + 18.0,
                        13.0,
                        Color::from_rgba(140, 235, 165, 255),
                    );
                }
                if 678.0 + 30.0 < right_w {
                    draw_text(
                        &format!("{:.1}", st.sum_peak_buildings / g),
                        right_x + 678.0,
                        row_y + 18.0,
                        13.0,
                        Color::from_rgba(165, 210, 255, 255),
                    );
                }
            }
        }

        go_menu
    }
}

impl Drop for BenchmarkState {
    fn drop(&mut self) {
        self.stop_running();
    }
}
