use crate::rng::fbm_noise;
use crate::types::{AStarNode, MAX_TILE_RESOURCE};
use std::collections::{BinaryHeap, VecDeque};

pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub resources: Vec<f32>,
    pub rocks: Vec<bool>,
}

impl Grid {
    pub fn new(width: usize, height: usize, seed: u64) -> Self {
        let len = width * height;
        let mut resources = vec![MAX_TILE_RESOURCE; len];
        let mut rocks = vec![false; len];

        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                let rock_n =
                    fbm_noise(seed.wrapping_add(99991), x as f32 * 0.16, y as f32 * 0.16, 2);
                if rock_n > 0.67 {
                    rocks[idx] = true;
                    resources[idx] = 0.0;
                }
            }
        }

        Self {
            width,
            height,
            resources,
            rocks,
        }
    }

    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    #[inline]
    pub fn is_passable(&self, x: usize, y: usize) -> bool {
        !self.rocks[self.idx(x, y)]
    }

    pub fn clear_area(&mut self, cx: usize, cy: usize, radius: i32, enrich_ring: bool) {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let nx = cx as i32 + dx;
                let ny = cy as i32 + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < self.width && (ny as usize) < self.height {
                    let ux = nx as usize;
                    let uy = ny as usize;
                    let idx = self.idx(ux, uy);
                    if self.rocks[idx] {
                        self.rocks[idx] = false;
                        self.resources[idx] = MAX_TILE_RESOURCE;
                    }
                    let dist_sq = dx * dx + dy * dy;
                    if enrich_ring && dist_sq >= 2 && dist_sq <= radius * radius {
                        self.resources[idx] = self.resources[idx].max(MAX_TILE_RESOURCE);
                    }
                }
            }
        }
    }

    pub fn find_nearest_passable(&self, fx: f32, fy: f32, max_radius: i32) -> Option<(usize, usize)> {
        let cx = (fx.floor() as i32).clamp(0, self.width as i32 - 1);
        let cy = (fy.floor() as i32).clamp(0, self.height as i32 - 1);
        if self.is_passable(cx as usize, cy as usize) {
            return Some((cx as usize, cy as usize));
        }

        for r in 1..=max_radius {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs() != r && dy.abs() != r {
                        continue;
                    }
                    let nx = cx + dx;
                    let ny = cy + dy;
                    if nx >= 0 && ny >= 0 && (nx as usize) < self.width && (ny as usize) < self.height
                    {
                        if self.is_passable(nx as usize, ny as usize) {
                            return Some((nx as usize, ny as usize));
                        }
                    }
                }
            }
        }
        None
    }

    pub fn ensure_connectivity(&mut self, bases: &[(usize, usize)]) {
        if bases.len() < 2 {
            return;
        }
        let origin = bases[0];
        let mut visited = vec![false; self.width * self.height];
        let mut queue = VecDeque::new();
        visited[self.idx(origin.0, origin.1)] = true;
        queue.push_back(origin);

        let dirs = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)];
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in dirs {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < self.width && (ny as usize) < self.height {
                    let ux = nx as usize;
                    let uy = ny as usize;
                    let idx = self.idx(ux, uy);
                    if !visited[idx] && !self.rocks[idx] {
                        visited[idx] = true;
                        queue.push_back((ux, uy));
                    }
                }
            }
        }

        for &(bx, by) in bases.iter().skip(1) {
            if !visited[self.idx(bx, by)] {
                let mut cx = bx as i32;
                let mut cy = by as i32;
                let tx = origin.0 as i32;
                let ty = origin.1 as i32;
                while cx != tx || cy != ty {
                    self.clear_area(cx as usize, cy as usize, 1, false);
                    if cx < tx {
                        cx += 1;
                    } else if cx > tx {
                        cx -= 1;
                    }
                    if cy < ty {
                        cy += 1;
                    } else if cy > ty {
                        cy -= 1;
                    }
                }
            }
        }
    }

    pub fn find_path(&self, start: (usize, usize), goal: (usize, usize)) -> Option<Vec<(usize, usize)>> {
        if start == goal {
            return Some(Vec::new());
        }
        if !self.is_passable(goal.0, goal.1) {
            return None;
        }

        let total = self.width * self.height;
        let start_idx = self.idx(start.0, start.1);
        let goal_idx = self.idx(goal.0, goal.1);

        let mut g_score = vec![i32::MAX; total];
        let mut came_from = vec![usize::MAX; total];
        let mut heap = BinaryHeap::new();

        g_score[start_idx] = 0;
        let h0 = ((start.0 as i32 - goal.0 as i32).abs() + (start.1 as i32 - goal.1 as i32).abs())
            * 10;
        heap.push(AStarNode {
            f_score: h0,
            pos: start_idx,
        });

        let neighbors: [(i32, i32, i32); 8] = [
            (1, 0, 10),
            (-1, 0, 10),
            (0, 1, 10),
            (0, -1, 10),
            (1, 1, 14),
            (1, -1, 14),
            (-1, 1, 14),
            (-1, -1, 14),
        ];

        let mut expanded = 0usize;
        let max_expand = (total * 2).min(4500);

        while let Some(AStarNode { pos, .. }) = heap.pop() {
            if pos == goal_idx {
                let mut path = Vec::new();
                let mut cur = goal_idx;
                while cur != start_idx {
                    path.push((cur % self.width, cur / self.width));
                    cur = came_from[cur];
                    if cur == usize::MAX {
                        return None;
                    }
                }
                return Some(path);
            }

            expanded += 1;
            if expanded > max_expand {
                break;
            }

            let cx = (pos % self.width) as i32;
            let cy = (pos / self.width) as i32;
            let cur_g = g_score[pos];

            for (dx, dy, step_cost) in neighbors {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx < 0 || ny < 0 || nx >= self.width as i32 || ny >= self.height as i32 {
                    continue;
                }
                let ux = nx as usize;
                let uy = ny as usize;
                if !self.is_passable(ux, uy) {
                    continue;
                }
                if dx != 0 && dy != 0 {
                    if !self.is_passable(ux, cy as usize) || !self.is_passable(cx as usize, uy) {
                        continue;
                    }
                }

                let n_idx = self.idx(ux, uy);
                let tentative_g = cur_g + step_cost;
                if tentative_g < g_score[n_idx] {
                    came_from[n_idx] = pos;
                    g_score[n_idx] = tentative_g;
                    let h = ((ux as i32 - goal.0 as i32).abs()
                        + (uy as i32 - goal.1 as i32).abs())
                        * 10;
                    heap.push(AStarNode {
                        f_score: tentative_g + h,
                        pos: n_idx,
                    });
                }
            }
        }

        None
    }
}
