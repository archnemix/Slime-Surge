use crate::simulation::SimState;
use crate::types::{SlimeWall, LOGICAL_H, LOGICAL_W};

impl SimState {
    pub fn rebuild_path_graph(&mut self) {
        let nb = self.generators.len();
        self.path_nodes.clear();
        for g in &self.generators {
            self.path_nodes.push((g.x, g.y));
        }
        for &(wx, wy) in &self.level_waypoints {
            self.path_nodes.push((wx, wy));
        }
        // Also add subtle wall-endpoint escape nodes outside tight wall tips so even slightly offset
        // mid-flight packets or missing waypoints always have a guaranteed bypass route
        for w in &self.walls {
            let dx = w.x2 - w.x1;
            let dy = w.y2 - w.y1;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let ux = dx / len;
            let uy = dy / len;
            for &(cx, cy) in &[
                ((w.x1 - ux * 20.0).clamp(26.0, LOGICAL_W - 26.0), (w.y1 - uy * 20.0).clamp(26.0, LOGICAL_H - 26.0)),
                ((w.x2 + ux * 20.0).clamp(26.0, LOGICAL_W - 26.0), (w.y2 + uy * 20.0).clamp(26.0, LOGICAL_H - 26.0)),
            ] {
                if self.path_nodes.iter().all(|&(px, py)| (px - cx).hypot(py - cy) > 14.0) {
                    self.path_nodes.push((cx, cy));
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
                if clear_line_of_sight(ax, ay, bx, by, &self.walls) {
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
        let _ = nb;
    }

    pub fn path_distance(&self, src_id: usize, dst_id: usize) -> f32 {
        if src_id < self.path_dist.len() && dst_id < self.path_dist[src_id].len() {
            let d = self.path_dist[src_id][dst_id];
            if d < 1.0e8 {
                return d;
            }
        }
        if src_id < self.generators.len() && dst_id < self.generators.len() {
            let s = &self.generators[src_id];
            let d = &self.generators[dst_id];
            return (d.x - s.x).hypot(d.y - s.y);
        }
        9999.0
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
            return vec![dst_pt];
        }
        let mut pts = Vec::new();
        let mut cur = src_id;
        let mut guard = 0;
        while cur != dst_id && guard < 40 {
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

fn segment_intersects_segment(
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

pub fn clear_line_of_sight(
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    walls: &[SlimeWall],
) -> bool {
    for w in walls {
        if segment_intersects_segment(ax, ay, bx, by, w.x1, w.y1, w.x2, w.y2) {
            return false;
        }
    }
    true
}

pub fn steer_around_walls(
    sx: f32,
    sy: f32,
    tx: f32,
    ty: f32,
    walls: &[SlimeWall],
) -> (f32, f32) {
    for w in walls {
        let pad = w.thickness + 10.0;
        let dx = w.x2 - w.x1;
        let dy = w.y2 - w.y1;
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let ux = dx / len;
        let uy = dy / len;
        let ex1 = w.x1 - ux * pad;
        let ey1 = w.y1 - uy * pad;
        let ex2 = w.x2 + ux * pad;
        let ey2 = w.y2 + uy * pad;
        if segment_intersects_segment(sx, sy, tx, ty, ex1, ey1, ex2, ey2) {
            let c1x = w.x1 - ux * (pad + 14.0);
            let c1y = w.y1 - uy * (pad + 14.0);
            let c2x = w.x2 + ux * (pad + 14.0);
            let c2y = w.y2 + uy * (pad + 14.0);
            let d1 = (c1x - sx).hypot(c1y - sy) + (tx - c1x).hypot(ty - c1y);
            let d2 = (c2x - sx).hypot(c2y - sy) + (tx - c2x).hypot(ty - c2y);
            return if d1 <= d2 { (c1x, c1y) } else { (c2x, c2y) };
        }
    }
    (tx, ty)
}

