use crate::simulation::SimState;
use crate::types::{SlimeWall, LOGICAL_H, LOGICAL_W};

impl SimState {
    pub fn rebuild_path_graph(&mut self) {
        self.path_nodes.clear();
        for g in &self.generators {
            self.path_nodes.push((g.x, g.y));
        }
        for &(wx, wy) in &self.level_waypoints {
            if wx >= 14.0
                && wx <= LOGICAL_W - 14.0
                && wy >= 14.0
                && wy <= LOGICAL_H - 14.0
                && min_dist_to_walls(wx, wy, &self.walls) >= 12.5
                && self
                    .path_nodes
                    .iter()
                    .all(|&(px, py)| (px - wx).hypot(py - wy) > 8.0)
            {
                self.path_nodes.push((wx, wy));
            }
        }
        // Add open wall-tip escape waypoints (only at tips inside the playable arena, never off-edge)
        for w in &self.walls {
            let dx = w.x2 - w.x1;
            let dy = w.y2 - w.y1;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let ux = dx / len;
            let uy = dy / len;
            let nx = -uy;
            let ny = ux;
            let tip_reach = w.thickness * 0.5 + 22.0;
            let candidates = [
                (w.x1, w.y1, -ux, -uy),
                (w.x2, w.y2, ux, uy),
            ];
            for (tx, ty, ex, ey) in candidates {
                // Skip border-anchored endpoints so we never add illegal bypass nodes past screen borders
                if tx <= 8.0 || tx >= LOGICAL_W - 8.0 || ty <= 8.0 || ty >= LOGICAL_H - 8.0 {
                    continue;
                }
                for &(cx, cy) in &[
                    (tx + ex * tip_reach, ty + ey * tip_reach),
                    (tx + ex * (tip_reach * 0.75) + nx * 20.0, ty + ey * (tip_reach * 0.75) + ny * 20.0),
                    (tx + ex * (tip_reach * 0.75) - nx * 20.0, ty + ey * (tip_reach * 0.75) - ny * 20.0),
                ] {
                    if cx >= 20.0
                        && cx <= LOGICAL_W - 20.0
                        && cy >= 20.0
                        && cy <= LOGICAL_H - 20.0
                        && min_dist_to_walls(cx, cy, &self.walls) >= 10.2
                        && self
                            .path_nodes
                            .iter()
                            .all(|&(px, py)| (px - cx).hypot(py - cy) > 12.0)
                    {
                        self.path_nodes.push((cx, cy));
                    }
                }
            }
        }

        // Add exact doorway-center waypoints between close open wall tips (e.g. L44/L74 23.8px portals)
        for i in 0..self.walls.len() {
            let wi = &self.walls[i];
            let pts_i = [(wi.x1, wi.y1), (wi.x2, wi.y2)];
            for j in (i + 1)..self.walls.len() {
                let wj = &self.walls[j];
                let pts_j = [(wj.x1, wj.y1), (wj.x2, wj.y2)];
                for &(ax, ay) in &pts_i {
                    for &(bx, by) in &pts_j {
                        let gap = (bx - ax).hypot(by - ay);
                        if (18.0..=90.0).contains(&gap) {
                            let mx = (ax + bx) * 0.5;
                            let my = (ay + by) * 0.5;
                            if mx >= 20.0
                                && mx <= LOGICAL_W - 20.0
                                && my >= 20.0
                                && my <= LOGICAL_H - 20.0
                                && min_dist_to_walls(mx, my, &self.walls) >= 10.2
                                && self
                                    .path_nodes
                                    .iter()
                                    .all(|&(px, py)| (px - mx).hypot(py - my) > 10.0)
                            {
                                self.path_nodes.push((mx, my));
                            }
                        }
                    }
                }
            }
        }

        let n = self.path_nodes.len();
        let inf = 1.0e9_f32;
        let mut dist = vec![vec![inf; n]; n];
        let mut next = vec![vec![None; n]; n];
        for i in 0..n {
            dist[i][i] = 0.0;
            next[i][i] = Some(i);
            let (ax, ay) = self.path_nodes[i];
            for j in (i + 1)..n {
                let (bx, by) = self.path_nodes[j];
                if clear_capsule_los(ax, ay, bx, by, &self.walls, 10.2) {
                    let d = (bx - ax).hypot(by - ay);
                    dist[i][j] = d;
                    dist[j][i] = d;
                    next[i][j] = Some(j);
                    next[j][i] = Some(i);
                }
            }
        }
        for k in 0..n {
            for i in 0..n {
                let dik = dist[i][k];
                if dik >= inf * 0.5 {
                    continue;
                }
                for j in 0..n {
                    let cand = dik + dist[k][j];
                    if cand < dist[i][j] {
                        dist[i][j] = cand;
                        next[i][j] = next[i][k];
                    }
                }
            }
        }
        self.path_dist = dist;
        self.path_next = next;
    }

    pub fn path_distance(&self, src_id: usize, dst_id: usize) -> f32 {
        if src_id < self.path_dist.len() && dst_id < self.path_dist[src_id].len() {
            let d = self.path_dist[src_id][dst_id];
            if d < 1.0e8 {
                return d;
            }
        }
        1.0e8
    }

    pub fn can_reach(&self, src_id: usize, dst_id: usize) -> bool {
        if self.walls.is_empty() {
            return true;
        }
        src_id < self.path_next.len()
            && dst_id < self.path_next[src_id].len()
            && self.path_next[src_id][dst_id].is_some()
    }

    pub fn compute_packet_path(&self, src_id: usize, dst_id: usize) -> Vec<(f32, f32)> {
        if dst_id >= self.generators.len() {
            return Vec::new();
        }
        let dst_pt = (self.generators[dst_id].x, self.generators[dst_id].y);
        if self.walls.is_empty()
            || src_id >= self.path_next.len()
            || dst_id >= self.path_next[src_id].len()
        {
            return vec![dst_pt];
        }
        if self.path_next[src_id][dst_id].is_none() {
            // Completely walled off: never draw or send a fake straight path through walls!
            return Vec::new();
        }
        let mut pts = Vec::new();
        let mut cur = src_id;
        let mut guard = 0;
        while cur != dst_id && guard < 48 {
            guard += 1;
            let Some(nxt) = self.path_next[cur][dst_id] else {
                break;
            };
            if nxt == cur {
                break;
            }
            cur = nxt;
            pts.push(self.path_nodes[cur]);
        }
        if pts.is_empty() || pts.last().copied() != Some(dst_pt) {
            pts.push(dst_pt);
        }
        pts
    }
}

#[inline]
pub fn point_to_segment_closest(
    px: f32,
    py: f32,
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
) -> (f32, f32, f32) {
    let dx = bx - ax;
    let dy = by - ay;
    let l2 = dx * dx + dy * dy;
    if l2 < 1e-6 {
        return (ax, ay, (px - ax).hypot(py - ay));
    }
    let t = (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0);
    let qx = ax + dx * t;
    let qy = ay + dy * t;
    (qx, qy, (px - qx).hypot(py - qy))
}

#[inline]
pub fn min_dist_to_walls(px: f32, py: f32, walls: &[SlimeWall]) -> f32 {
    let mut best = 1.0e9_f32;
    for w in walls {
        let (_, _, d) = point_to_segment_closest(px, py, w.x1, w.y1, w.x2, w.y2);
        if d < best {
            best = d;
        }
    }
    best
}

pub fn segment_intersects_segment(
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    cx: f32,
    cy: f32,
    dx: f32,
    dy: f32,
) -> bool {
    let ccw = |p1x: f32, p1y: f32, p2x: f32, p2y: f32, p3x: f32, p3y: f32| {
        (p3y - p1y) * (p2x - p1x) > (p2y - p1y) * (p3x - p1x)
    };
    ccw(ax, ay, cx, cy, dx, dy) != ccw(bx, by, cx, cy, dx, dy)
        && ccw(ax, ay, bx, by, cx, cy) != ccw(ax, ay, bx, by, dx, dy)
}

pub fn segment_to_segment_distance(
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    cx: f32,
    cy: f32,
    dx: f32,
    dy: f32,
) -> f32 {
    if segment_intersects_segment(ax, ay, bx, by, cx, cy, dx, dy) {
        return 0.0;
    }
    let d1 = point_to_segment_closest(ax, ay, cx, cy, dx, dy).2;
    let d2 = point_to_segment_closest(bx, by, cx, cy, dx, dy).2;
    let d3 = point_to_segment_closest(cx, cy, ax, ay, bx, by).2;
    let d4 = point_to_segment_closest(dx, dy, ax, ay, bx, by).2;
    d1.min(d2).min(d3).min(d4)
}

pub fn clear_capsule_los(
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    walls: &[SlimeWall],
    clearance: f32,
) -> bool {
    for w in walls {
        let d = segment_to_segment_distance(ax, ay, bx, by, w.x1, w.y1, w.x2, w.y2);
        if d < clearance {
            return false;
        }
    }
    true
}

pub fn clear_line_of_sight(
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    walls: &[SlimeWall],
) -> bool {
    clear_capsule_los(ax, ay, bx, by, walls, 10.2)
}

/// Hard continuous wall collision + tangential slide resolution for moving jelly packets.
/// Guarantees packets never tunnel across a SlimeWall segment or sneak off the arena boundary.
pub fn resolve_packet_wall_collision(
    old_x: f32,
    old_y: f32,
    new_x: f32,
    new_y: f32,
    pkt_radius: f32,
    walls: &[SlimeWall],
) -> (f32, f32, bool) {
    let mut px = new_x.clamp(16.0, LOGICAL_W - 16.0);
    let mut py = new_y.clamp(16.0, LOGICAL_H - 16.0);
    let mut collided = false;

    for w in walls {
        let min_r = (w.thickness * 0.5 + 3.2).max(pkt_radius).min(10.2);
        // 1) If movement segment crossed the wall centerline, clamp strictly onto old_x/old_y side and slide along wall
        if segment_intersects_segment(old_x, old_y, px, py, w.x1, w.y1, w.x2, w.y2) {
            collided = true;
            let dx = w.x2 - w.x1;
            let dy = w.y2 - w.y1;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let tx = dx / len;
            let ty = dy / len;
            let mut nx = -ty;
            let mut ny = tx;
            if (old_x - w.x1) * nx + (old_y - w.y1) * ny < 0.0 {
                nx = -nx;
                ny = -ny;
            }
            let along = (px - old_x) * tx + (py - old_y) * ty;
            let slide_x = old_x + tx * along;
            let slide_y = old_y + ty * along;
            let (qx, qy, _) = point_to_segment_closest(slide_x, slide_y, w.x1, w.y1, w.x2, w.y2);
            px = qx + nx * min_r;
            py = qy + ny * min_r;
        }
    }

    // 2) Iterative capsule push-out for thick wall bodies and concave corners
    for _ in 0..3 {
        let mut moved = false;
        for w in walls {
            let min_r = (w.thickness * 0.5 + 3.2).max(pkt_radius).min(10.2);
            let (qx, qy, d) = point_to_segment_closest(px, py, w.x1, w.y1, w.x2, w.y2);
            if d < min_r {
                collided = true;
                moved = true;
                let (nx, ny) = if d > 1e-4 {
                    ((px - qx) / d, (py - qy) / d)
                } else {
                    let dx = w.x2 - w.x1;
                    let dy = w.y2 - w.y1;
                    let len = (dx * dx + dy * dy).sqrt().max(1.0);
                    let mut pnx = -dy / len;
                    let mut pny = dx / len;
                    if (old_x - w.x1) * pnx + (old_y - w.y1) * pny < 0.0 {
                        pnx = -pnx;
                        pny = -pny;
                    }
                    (pnx, pny)
                };
                px = qx + nx * min_r;
                py = qy + ny * min_r;
            }
        }
        px = px.clamp(16.0, LOGICAL_W - 16.0);
        py = py.clamp(16.0, LOGICAL_H - 16.0);
        if !moved {
            break;
        }
    }

    (px, py, collided)
}

pub fn steer_around_walls(
    sx: f32,
    sy: f32,
    tx: f32,
    ty: f32,
    walls: &[SlimeWall],
) -> (f32, f32) {
    for w in walls {
        let pad = w.thickness * 0.5 + 14.0;
        let dx = w.x2 - w.x1;
        let dy = w.y2 - w.y1;
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let ux = dx / len;
        let uy = dy / len;
        if segment_to_segment_distance(sx, sy, tx, ty, w.x1, w.y1, w.x2, w.y2) < pad {
            let c1x = (w.x1 - ux * (pad + 16.0)).clamp(20.0, LOGICAL_W - 20.0);
            let c1y = (w.y1 - uy * (pad + 16.0)).clamp(20.0, LOGICAL_H - 20.0);
            let c2x = (w.x2 + ux * (pad + 16.0)).clamp(20.0, LOGICAL_W - 20.0);
            let c2y = (w.y2 + uy * (pad + 16.0)).clamp(20.0, LOGICAL_H - 20.0);
            let c1_valid = w.x1 > 8.0 && w.x1 < LOGICAL_W - 8.0 && w.y1 > 8.0 && w.y1 < LOGICAL_H - 8.0;
            let c2_valid = w.x2 > 8.0 && w.x2 < LOGICAL_W - 8.0 && w.y2 > 8.0 && w.y2 < LOGICAL_H - 8.0;
            let d1 = if c1_valid { (c1x - sx).hypot(c1y - sy) + (tx - c1x).hypot(ty - c1y) } else { 1e9 };
            let d2 = if c2_valid { (c2x - sx).hypot(c2y - sy) + (tx - c2x).hypot(ty - c2y) } else { 1e9 };
            if d1 <= d2 && c1_valid {
                return (c1x, c1y);
            } else if c2_valid {
                return (c2x, c2y);
            }
        }
    }
    (tx, ty)
}
