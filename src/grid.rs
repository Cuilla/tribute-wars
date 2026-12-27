use crate::rng::fbm_noise;
use crate::types::{AStarNode, BuildingKind, TileOccupant, MAX_TILE_RESOURCE};
use std::collections::{BinaryHeap, VecDeque};

pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub resources: Vec<f32>,
    pub rocks: Vec<bool>,
    pub occupants: Vec<TileOccupant>,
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
            occupants: vec![TileOccupant::Empty; len],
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

    #[inline]
    pub fn is_occupied(&self, x: usize, y: usize) -> bool {
        self.occupants[self.idx(x, y)] != TileOccupant::Empty
    }

    #[inline]
    pub fn is_walkable_for(&self, x: usize, y: usize, owner: usize) -> bool {
        let idx = self.idx(x, y);
        if self.rocks[idx] {
            return false;
        }
        match self.occupants[idx] {
            TileOccupant::Empty => true,
            TileOccupant::Building {
                owner: b_owner,
                kind: BuildingKind::Door,
            } => b_owner == owner,
            TileOccupant::Building { .. } => false,
        }
    }

    #[inline]
    pub fn blocks_projectile_for(&self, x: usize, y: usize, attacker_owner: usize) -> bool {
        let idx = self.idx(x, y);
        if self.rocks[idx] {
            return true;
        }
        match self.occupants[idx] {
            TileOccupant::Building {
                owner: b_owner,
                kind: BuildingKind::Wall | BuildingKind::Door,
            } => b_owner != attacker_owner,
            _ => false,
        }
    }

    pub fn set_occupant(&mut self, x: usize, y: usize, occupant: TileOccupant) {
        let idx = self.idx(x, y);
        self.occupants[idx] = occupant;
    }

    /// Returns true if `base` can still reach at least one walkable tile outside `min_dist`
    /// (treating the owner's own Doors as walkable) when `blocked_tile` is temporarily blocked.
    pub fn base_has_open_exit(
        &self,
        base: (usize, usize),
        owner: usize,
        blocked_tile: (usize, usize),
        min_dist: i32,
    ) -> bool {
        let total = self.width * self.height;
        let mut visited = vec![false; total];
        let mut queue = VecDeque::new();
        visited[self.idx(base.0, base.1)] = true;
        queue.push_back(base);

        while let Some((x, y)) = queue.pop_front() {
            let dx_b = (x as i32 - base.0 as i32).abs();
            let dy_b = (y as i32 - base.1 as i32).abs();
            if dx_b.max(dy_b) >= min_dist {
                return true;
            }
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx < 0 || ny < 0 || nx >= self.width as i32 || ny >= self.height as i32 {
                    continue;
                }
                let ux = nx as usize;
                let uy = ny as usize;
                if (ux, uy) == blocked_tile {
                    continue;
                }
                let idx = self.idx(ux, uy);
                if !visited[idx] && self.is_walkable_for(ux, uy, owner) {
                    visited[idx] = true;
                    queue.push_back((ux, uy));
                }
            }
        }
        false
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

    pub fn find_nearest_passable_for(
        &self,
        fx: f32,
        fy: f32,
        max_radius: i32,
        owner: usize,
    ) -> Option<(usize, usize)> {
        let cx = (fx.floor() as i32).clamp(0, self.width as i32 - 1);
        let cy = (fy.floor() as i32).clamp(0, self.height as i32 - 1);
        if self.is_walkable_for(cx as usize, cy as usize, owner) {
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
                        if self.is_walkable_for(nx as usize, ny as usize, owner) {
                            return Some((nx as usize, ny as usize));
                        }
                    }
                }
            }
        }
        None
    }

    #[allow(dead_code)]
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

    #[allow(dead_code)]
    pub fn has_line_of_sight(&self, x1: f32, y1: f32, x2: f32, y2: f32) -> bool {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 0.05 {
            return true;
        }
        let steps = (dist / 0.25).ceil() as usize;
        for s in 1..steps {
            let t = s as f32 / steps as f32;
            let sx = x1 + dx * t;
            let sy = y1 + dy * t;
            if sx < 0.0 || sy < 0.0 {
                return false;
            }
            let tx = sx.floor() as usize;
            let ty = sy.floor() as usize;
            if tx >= self.width || ty >= self.height {
                return false;
            }
            if !self.is_passable(tx, ty) {
                return false;
            }
        }
        true
    }

    pub fn has_line_of_sight_for(
        &self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        attacker_owner: usize,
        ignore_tile: Option<(usize, usize)>,
    ) -> bool {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 0.05 {
            return true;
        }
        let steps = (dist / 0.25).ceil() as usize;
        for s in 1..steps {
            let t = s as f32 / steps as f32;
            let sx = x1 + dx * t;
            let sy = y1 + dy * t;
            if sx < 0.0 || sy < 0.0 {
                return false;
            }
            let tx = sx.floor() as usize;
            let ty = sy.floor() as usize;
            if tx >= self.width || ty >= self.height {
                return false;
            }
            if ignore_tile == Some((tx, ty)) {
                continue;
            }
            if self.blocks_projectile_for(tx, ty, attacker_owner) {
                return false;
            }
        }
        true
    }

    #[inline]
    fn octile_heuristic(a: (usize, usize), b: (usize, usize)) -> i32 {
        let dx = (a.0 as i32 - b.0 as i32).abs();
        let dy = (a.1 as i32 - b.1 as i32).abs();
        let (min_d, max_d) = if dx < dy { (dx, dy) } else { (dy, dx) };
        min_d * 14 + (max_d - min_d) * 10
    }

    #[allow(dead_code)]
    pub fn find_path(&self, start: (usize, usize), goal: (usize, usize)) -> Option<Vec<(usize, usize)>> {
        self.find_path_inner(start, goal, None)
    }

    pub fn find_path_for(
        &self,
        start: (usize, usize),
        goal: (usize, usize),
        owner: usize,
    ) -> Option<Vec<(usize, usize)>> {
        self.find_path_inner(start, goal, Some(owner))
    }

    fn find_path_inner(
        &self,
        start: (usize, usize),
        goal: (usize, usize),
        owner: Option<usize>,
    ) -> Option<Vec<(usize, usize)>> {
        let walkable = |x: usize, y: usize| match owner {
            Some(o) => self.is_walkable_for(x, y, o),
            None => self.is_passable(x, y),
        };
        if start == goal {
            return Some(Vec::new());
        }
        if !walkable(goal.0, goal.1) {
            return None;
        }

        let total = self.width * self.height;
        let start_idx = self.idx(start.0, start.1);
        let goal_idx = self.idx(goal.0, goal.1);

        let mut g_score = vec![i32::MAX; total];
        let mut came_from = vec![usize::MAX; total];
        let mut heap = BinaryHeap::new();

        g_score[start_idx] = 0;
        let h0 = Self::octile_heuristic(start, goal);
        heap.push(AStarNode {
            f_score: h0,
            g_score: 0,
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

        while let Some(AStarNode {
            g_score: popped_g,
            pos,
            ..
        }) = heap.pop()
        {
            if popped_g > g_score[pos] {
                continue;
            }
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
                if !walkable(ux, uy) {
                    continue;
                }
                if dx != 0 && dy != 0 {
                    if !walkable(ux, cy as usize) || !walkable(cx as usize, uy) {
                        continue;
                    }
                }

                let n_idx = self.idx(ux, uy);
                let tentative_g = cur_g + step_cost;
                if tentative_g < g_score[n_idx] {
                    came_from[n_idx] = pos;
                    g_score[n_idx] = tentative_g;
                    let h = Self::octile_heuristic((ux, uy), goal);
                    heap.push(AStarNode {
                        f_score: tentative_g + h,
                        g_score: tentative_g,
                        pos: n_idx,
                    });
                }
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_grid(w: usize, h: usize) -> Grid {
        Grid {
            width: w,
            height: h,
            resources: vec![MAX_TILE_RESOURCE; w * h],
            rocks: vec![false; w * h],
            occupants: vec![TileOccupant::Empty; w * h],
        }
    }

    #[test]
    fn octile_heuristic_is_admissible() {
        assert_eq!(Grid::octile_heuristic((0, 0), (1, 1)), 14);
        assert_eq!(Grid::octile_heuristic((0, 0), (3, 1)), 34);
        assert_eq!(Grid::octile_heuristic((2, 2), (2, 2)), 0);
    }

    #[test]
    fn find_path_avoids_corner_cutting_and_walls() {
        let mut g = open_grid(6, 6);
        let i1 = g.idx(2, 1);
        let i2 = g.idx(1, 2);
        g.rocks[i1] = true;
        g.rocks[i2] = true;
        let path = g.find_path((1, 1), (2, 2)).expect("path should exist");
        assert!(path.len() >= 3);
        assert!(!path.contains(&(2, 1)));
        assert!(!path.contains(&(1, 2)));
    }

    #[test]
    fn line_of_sight_blocked_by_rock() {
        let mut g = open_grid(8, 8);
        assert!(g.has_line_of_sight(1.5, 1.5, 6.5, 1.5));
        let i = g.idx(3, 1);
        g.rocks[i] = true;
        assert!(!g.has_line_of_sight(1.5, 1.5, 6.5, 1.5));
    }
}
