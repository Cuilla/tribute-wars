use crate::types::{
    faction_short_name, player_palette, truncate_chars, AiDecisionEntry, DecisionCategory,
};
use crate::ui::ui_button;
use macroquad::miniquad::window::clipboard_set;
use macroquad::prelude::*;
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

pub struct LogWindowHandle {
    path: PathBuf,
    writer: Option<BufWriter<File>>,
    child: Option<Child>,
    keepalive: Option<ChildStdin>,
}

impl LogWindowHandle {
    pub fn new() -> Self {
        let filename = format!("tribute_wars_ai_log_{}.tsv", std::process::id());
        let path = std::env::temp_dir().join(filename);
        Self {
            path,
            writer: None,
            child: None,
            keepalive: None,
        }
    }

    pub fn detached() -> Self {
        Self {
            path: PathBuf::new(),
            writer: None,
            child: None,
            keepalive: None,
        }
    }

    pub fn reset(
        &mut self,
        seed: u64,
        map_size: usize,
        selected_factions: &[usize],
        participants: &[(String, Color)],
    ) {
        self.writer = None;
        if let Ok(file) = File::create(&self.path) {
            let mut writer = BufWriter::new(file);
            let roster: Vec<String> = selected_factions.iter().map(|id| id.to_string()).collect();
            let display: Vec<String> = participants
                .iter()
                .map(|(name, col)| {
                    let clean: String = name
                        .chars()
                        .map(|c| {
                            if matches!(c, '\t' | '\r' | '\n' | '|' | ':') {
                                ' '
                            } else {
                                c
                            }
                        })
                        .collect();
                    let r = (col.r.clamp(0.0, 1.0) * 255.0).round() as u8;
                    let g = (col.g.clamp(0.0, 1.0) * 255.0).round() as u8;
                    let b = (col.b.clamp(0.0, 1.0) * 255.0).round() as u8;
                    format!("{}:#{:02X}{:02X}{:02X}", clean, r, g, b)
                })
                .collect();
            let _ = writeln!(
                writer,
                "META\t{}\t{}\t{}\t{}\t{}",
                seed,
                map_size,
                selected_factions.len(),
                roster.join(","),
                display.join("|")
            );
            let _ = writer.flush();
            self.writer = Some(writer);
        }
    }

    pub fn append(&mut self, entry: &AiDecisionEntry) {
        if self.writer.is_none() {
            if let Ok(file) = OpenOptions::new().create(true).append(true).open(&self.path) {
                self.writer = Some(BufWriter::new(file));
            }
        }
        if let Some(ref mut writer) = self.writer {
            let clean = entry
                .message
                .replace('\t', " ")
                .replace('\r', " ")
                .replace('\n', " ");
            let _ = writeln!(
                writer,
                "ENTRY\t{}\t{:.2}\t{}\t{}\t{}",
                entry.cycle,
                entry.time_in_sim,
                entry.player_id,
                entry.category.tag(),
                clean
            );
            let _ = writer.flush();
        }
    }

    pub fn is_open(&mut self) -> bool {
        if let Some(ref mut child) = self.child {
            match child.try_wait() {
                Ok(None) => return true,
                _ => {
                    self.child = None;
                    self.keepalive = None;
                    return false;
                }
            }
        }
        false
    }

    pub fn open(&mut self) {
        if self.is_open() {
            return;
        }
        if let Ok(exe) = std::env::current_exe() {
            let mut cmd = Command::new(exe);
            cmd.arg("--log-window")
                .arg(&self.path)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if let Ok(mut child) = cmd.spawn() {
                self.keepalive = child.stdin.take();
                self.child = Some(child);
            }
        }
    }

    pub fn close(&mut self) {
        self.keepalive = None;
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    pub fn toggle(&mut self) {
        if self.is_open() {
            self.close();
        } else {
            self.open();
        }
    }
}

impl Drop for LogWindowHandle {
    fn drop(&mut self) {
        self.writer = None;
        self.close();
        if !self.path.as_os_str().is_empty() {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn format_entry_line(entry: &AiDecisionEntry) -> String {
    let mins = (entry.time_in_sim / 60.0).floor() as u32;
    let secs = (entry.time_in_sim % 60.0).floor() as u32;
    format!(
        "[C{} {:02}:{:02}] [{}] {}: {}",
        entry.cycle,
        mins,
        secs,
        entry.category.tag(),
        entry.player_name,
        entry.message
    )
}

fn parse_hex_rgb(hex: &str) -> Option<Color> {
    let digits = hex.trim_start_matches('#');
    if digits.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&digits[0..2], 16).ok()?;
    let g = u8::from_str_radix(&digits[2..4], 16).ok()?;
    let b = u8::from_str_radix(&digits[4..6], 16).ok()?;
    Some(Color::from_rgba(r, g, b, 255))
}

fn poll_ipc_file(
    path: &str,
    last_pos: &mut u64,
    partial: &mut String,
    entries: &mut Vec<AiDecisionEntry>,
    meta: &mut (u64, usize, usize),
    roster: &mut Vec<usize>,
    display_profiles: &mut Vec<(String, Color)>,
    cleared_count: &mut usize,
) {
    let Ok(metadata) = fs::metadata(path) else {
        return;
    };
    let len = metadata.len();
    if len < *last_pos {
        *last_pos = 0;
        partial.clear();
        entries.clear();
        *cleared_count = 0;
    }
    if len == *last_pos {
        return;
    }

    let Ok(mut file) = File::open(path) else {
        return;
    };
    if file.seek(SeekFrom::Start(*last_pos)).is_err() {
        return;
    }

    let mut chunk = String::new();
    if file.read_to_string(&mut chunk).is_err() {
        return;
    }
    *last_pos = len;
    partial.push_str(&chunk);

    while let Some(pos) = partial.find('\n') {
        let line: String = partial.drain(..=pos).collect();
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if trimmed.is_empty() {
            continue;
        }
        let parts: Vec<&str> = trimmed.split('\t').collect();
        if parts.first() == Some(&"META") && parts.len() >= 4 {
            let seed = parts[1].parse::<u64>().unwrap_or(0);
            let map_size = parts[2].parse::<usize>().unwrap_or(0);
            let num_players = parts[3].parse::<usize>().unwrap_or(4);
            *meta = (seed, map_size, num_players);
            roster.clear();
            if parts.len() >= 5 && !parts[4].is_empty() {
                for tok in parts[4].split(',') {
                    if let Ok(fid) = tok.parse::<usize>() {
                        roster.push(fid);
                    }
                }
            }
            if roster.is_empty() {
                *roster = (0..num_players.min(8)).collect();
            }
            display_profiles.clear();
            if parts.len() >= 6 && !parts[5].is_empty() {
                for item in parts[5].split('|') {
                    if let Some((nm, hx)) = item.rsplit_once(':') {
                        let col = parse_hex_rgb(hx).unwrap_or(WHITE);
                        display_profiles.push((nm.to_string(), col));
                    }
                }
            }
        } else if parts.first() == Some(&"ENTRY") && parts.len() >= 6 {
            let cycle = parts[1].parse::<u32>().unwrap_or(1);
            let time_in_sim = parts[2].parse::<f32>().unwrap_or(0.0);
            let player_id = parts[3].parse::<usize>().unwrap_or(0);
            let Some(category) = DecisionCategory::from_tag(parts[4]) else {
                continue;
            };
            let (player_name, player_color) =
                if let Some((nm, col)) = display_profiles.get(player_id) {
                    (nm.clone(), *col)
                } else {
                    let faction_id = roster.get(player_id).copied().unwrap_or(player_id);
                    (
                        faction_short_name(faction_id).to_string(),
                        player_palette(faction_id),
                    )
                };
            let message = parts[5..].join("\t");
            entries.push(AiDecisionEntry {
                cycle,
                time_in_sim,
                player_id,
                player_name,
                player_color,
                category,
                message,
            });
        }
    }
}

pub async fn run_log_window(ipc_path: String) {
    let parent_alive = Arc::new(AtomicBool::new(true));
    let flag = Arc::clone(&parent_alive);
    thread::spawn(move || {
        let mut stdin = std::io::stdin();
        let mut buf = [0u8; 16];
        loop {
            match stdin.read(&mut buf) {
                Ok(0) | Err(_) => {
                    flag.store(false, Ordering::Relaxed);
                    break;
                }
                Ok(_) => {}
            }
        }
    });

    let mut entries: Vec<AiDecisionEntry> = Vec::new();
    let mut last_pos = 0u64;
    let mut partial = String::new();
    let mut meta = (0u64, 0usize, 4usize);
    let mut roster: Vec<usize> = (0..4).collect();
    let mut display_profiles: Vec<(String, Color)> = Vec::new();
    let mut cleared_count = 0usize;
    let mut scroll = 0usize;
    let mut auto_scroll = true;
    let mut dragging_scrollbar = false;
    let mut faction_filter: Option<usize> = None;
    let mut category_filter: Option<DecisionCategory> = None;
    let mut copy_feedback = 0.0f32;
    let mut poll_timer = 0.0f32;

    loop {
        if !parent_alive.load(Ordering::Relaxed) {
            break;
        }

        let dt = get_frame_time().min(0.1);
        copy_feedback = (copy_feedback - dt).max(0.0);
        poll_timer -= dt;
        if poll_timer <= 0.0 {
            poll_timer = 0.1;
            poll_ipc_file(
                &ipc_path,
                &mut last_pos,
                &mut partial,
                &mut entries,
                &mut meta,
                &mut roster,
                &mut display_profiles,
                &mut cleared_count,
            );
        }

        clear_background(Color::from_rgba(14, 18, 28, 255));

        let w = screen_width();
        let h = screen_height();
        let header_h = 34.0;

        draw_rectangle(0.0, 0.0, w, header_h, Color::from_rgba(24, 31, 46, 255));
        draw_line(0.0, header_h, w, header_h, 1.5, Color::from_rgba(70, 92, 128, 255));
        draw_text("AI DECISION LOG", 12.0, 22.0, 20.0, WHITE);

        let info = if meta.1 > 0 {
            format!(
                "Seed: {} | Map: {}x{} | {} AIs | Entries: {}",
                meta.0,
                meta.1,
                meta.1,
                meta.2,
                entries.len().saturating_sub(cleared_count)
            )
        } else {
            format!("Waiting for simulation... | Entries: {}", entries.len())
        };
        draw_text(
            &info,
            190.0,
            22.0,
            14.0,
            Color::from_rgba(160, 180, 210, 255),
        );

        let mut cy = header_h + 8.0;
        let mut cx = 10.0;

        if ui_button(cx, cy, 42.0, 24.0, "ALL", category_filter.is_none()) {
            category_filter = None;
            scroll = 0;
        }
        cx += 46.0;

        for cat in DecisionCategory::all() {
            let active = category_filter == Some(cat);
            if ui_button(cx, cy, 52.0, 24.0, cat.tag(), active) {
                category_filter = if active { None } else { Some(cat) };
                scroll = 0;
            }
            cx += 56.0;
        }

        let visible_slice = if cleared_count <= entries.len() {
            &entries[cleared_count..]
        } else {
            &entries[..]
        };

        let filtered: Vec<&AiDecisionEntry> = visible_slice
            .iter()
            .filter(|e| {
                faction_filter.map_or(true, |fid| e.player_id == fid)
                    && category_filter.map_or(true, |cat| e.category == cat)
            })
            .collect();

        let ctrl_c = (is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl))
            && is_key_pressed(KeyCode::C);

        let copy_lbl = if copy_feedback > 0.0 { "Copied!" } else { "Copy" };
        let copy_clicked = ui_button(w - 208.0, cy, 66.0, 24.0, copy_lbl, copy_feedback > 0.0);
        if copy_clicked || ctrl_c {
            let mut text = String::new();
            for entry in &filtered {
                text.push_str(&format_entry_line(entry));
                text.push_str("\r\n");
            }
            clipboard_set(&text);
            copy_feedback = 1.6;
        }

        let follow_lbl = if auto_scroll { "Follow" } else { "Hold" };
        if ui_button(w - 136.0, cy, 64.0, 24.0, follow_lbl, auto_scroll) {
            auto_scroll = !auto_scroll;
        }
        if ui_button(w - 66.0, cy, 56.0, 24.0, "Clear", false) {
            cleared_count = entries.len();
            scroll = 0;
        }

        cy += 30.0;
        cx = 10.0;
        if ui_button(cx, cy, 42.0, 22.0, "ALL", faction_filter.is_none()) {
            faction_filter = None;
            scroll = 0;
        }
        cx += 46.0;

        let (mx, my) = mouse_position();
        for pid in 0..meta.2.min(8) {
            let active = faction_filter == Some(pid);
            let (full_name, col) = if let Some((nm, c)) = display_profiles.get(pid) {
                (nm.as_str(), *c)
            } else {
                let faction_id = roster.get(pid).copied().unwrap_or(pid);
                (faction_short_name(faction_id), player_palette(faction_id))
            };
            let sname = truncate_chars(full_name, 8);
            let bw = 68.0;
            if cx + bw > w - 10.0 {
                break;
            }
            let hovered = mx >= cx && mx <= cx + bw && my >= cy && my <= cy + 22.0;
            let bg = if active {
                col
            } else if hovered {
                Color::from_rgba(62, 72, 95, 255)
            } else {
                Color::from_rgba(32, 38, 52, 255)
            };
            draw_rectangle(cx, cy, bw, 22.0, bg);
            draw_rectangle_lines(cx, cy, bw, 22.0, 1.0, col);
            let dims = measure_text(&sname, None, 13, 1.0);
            draw_text(
                &sname,
                cx + (bw - dims.width) * 0.5,
                cy + 15.0,
                13.0,
                if active { BLACK } else { WHITE },
            );
            if hovered && is_mouse_button_pressed(MouseButton::Left) {
                faction_filter = if active { None } else { Some(pid) };
                scroll = 0;
            }
            cx += bw + 5.0;
        }

        cy += 30.0;
        let list_x = 10.0;
        let list_y = cy;
        let list_w = (w - 20.0).max(100.0);
        let list_h = (h - list_y - 10.0).max(60.0);

        draw_rectangle(list_x, list_y, list_w, list_h, Color::from_rgba(9, 12, 19, 255));
        draw_rectangle_lines(
            list_x,
            list_y,
            list_w,
            list_h,
            1.0,
            Color::from_rgba(50, 62, 85, 255),
        );

        let line_h = 18.0;
        let visible_rows = (list_h / line_h).floor().max(1.0) as usize;
        let total = filtered.len();
        let max_scroll = total.saturating_sub(visible_rows);

        if is_key_pressed(KeyCode::Up) {
            auto_scroll = false;
            scroll = scroll.saturating_sub(3);
        }
        if is_key_pressed(KeyCode::Down) {
            let next = (scroll + 3).min(max_scroll);
            scroll = next;
            if next >= max_scroll {
                auto_scroll = true;
            }
        }
        if is_key_pressed(KeyCode::PageUp) {
            auto_scroll = false;
            scroll = scroll.saturating_sub(visible_rows);
        }
        if is_key_pressed(KeyCode::PageDown) {
            let next = (scroll + visible_rows).min(max_scroll);
            scroll = next;
            if next >= max_scroll {
                auto_scroll = true;
            }
        }
        if is_key_pressed(KeyCode::Home) {
            auto_scroll = false;
            scroll = 0;
        }
        if is_key_pressed(KeyCode::End) {
            scroll = max_scroll;
            auto_scroll = true;
        }

        if mx >= list_x && mx <= list_x + list_w && my >= list_y && my <= list_y + list_h {
            let (_, wy) = mouse_wheel();
            if wy > 0.01 {
                auto_scroll = false;
                scroll = scroll.saturating_sub(4);
            } else if wy < -0.01 {
                let next = (scroll + 4).min(max_scroll);
                scroll = next;
                if next >= max_scroll {
                    auto_scroll = true;
                }
            }
        }

        let track_x = list_x + list_w - 8.0;
        let track_y = list_y + 2.0;
        let track_h = (list_h - 4.0).max(16.0);
        let over_track = total > visible_rows
            && mx >= track_x - 3.0
            && mx <= track_x + 10.0
            && my >= track_y
            && my <= track_y + track_h;
        if over_track && is_mouse_button_pressed(MouseButton::Left) {
            dragging_scrollbar = true;
        }
        if !is_mouse_button_down(MouseButton::Left) {
            dragging_scrollbar = false;
        }
        if dragging_scrollbar && total > visible_rows {
            let ratio = ((my - track_y) / track_h).clamp(0.0, 1.0);
            let next = (ratio * max_scroll as f32).round() as usize;
            scroll = next;
            auto_scroll = next >= max_scroll;
        } else if auto_scroll {
            scroll = max_scroll;
        } else {
            scroll = scroll.min(max_scroll);
        }

        if filtered.is_empty() {
            draw_text(
                "No AI decisions match current filters.",
                list_x + 14.0,
                list_y + 26.0,
                15.0,
                Color::from_rgba(130, 145, 170, 255),
            );
        } else {
            let start = scroll;
            let end = (start + visible_rows).min(total);
            let max_msg_chars = ((list_w - 208.0) / 7.1).max(20.0) as usize;

            for (row, entry) in filtered[start..end].iter().enumerate() {
                let ry = list_y + row as f32 * line_h;
                if row % 2 == 1 {
                    draw_rectangle(
                        list_x + 1.0,
                        ry + 1.0,
                        list_w - 11.0,
                        line_h,
                        Color::from_rgba(18, 22, 32, 165),
                    );
                }

                let mins = (entry.time_in_sim / 60.0).floor() as u32;
                let secs = (entry.time_in_sim % 60.0).floor() as u32;
                let stamp = format!("C{} {:02}:{:02}", entry.cycle, mins, secs);
                draw_text(
                    &stamp,
                    list_x + 8.0,
                    ry + 13.0,
                    13.5,
                    Color::from_rgba(135, 150, 175, 255),
                );
                draw_text(
                    &format!("[{}]", entry.category.tag()),
                    list_x + 76.0,
                    ry + 13.0,
                    13.5,
                    entry.category.color(),
                );
                draw_text(
                    &entry.player_name,
                    list_x + 128.0,
                    ry + 13.0,
                    13.5,
                    entry.player_color,
                );

                let msg = truncate_chars(&entry.message, max_msg_chars);
                draw_text(&msg, list_x + 200.0, ry + 13.0, 13.5, LIGHTGRAY);
            }

            if total > visible_rows {
                draw_rectangle(
                    track_x,
                    track_y,
                    6.0,
                    track_h,
                    Color::from_rgba(25, 32, 46, 255),
                );
                let thumb_ratio = (visible_rows as f32 / total as f32).clamp(0.08, 1.0);
                let thumb_h = track_h * thumb_ratio;
                let pos_ratio = scroll as f32 / max_scroll.max(1) as f32;
                let thumb_y = track_y + pos_ratio * (track_h - thumb_h);
                draw_rectangle(
                    track_x,
                    thumb_y,
                    6.0,
                    thumb_h,
                    if dragging_scrollbar || over_track {
                        Color::from_rgba(145, 180, 230, 255)
                    } else {
                        Color::from_rgba(105, 135, 185, 255)
                    },
                );
            }
        }

        next_frame().await;
    }
}
