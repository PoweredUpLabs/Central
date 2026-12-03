//! CVS.QRY.270.101 — where each object sits on the graph canvas.

/// Forces for the graph layout, each 0–100 (the settings panel's sliders).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphForces {
    pub link_distance: i32,
    pub repel: i32,
    pub centre_pull: i32,
}

impl Default for GraphForces {
    fn default() -> Self {
        Self {
            link_distance: 55,
            repel: 40,
            centre_pull: 30,
        }
    }
}

/// Lays the graph out like Anytype's: linked objects pull together, everything pushes
/// apart, and a gentle pull keeps the graph centred. Objects with no links sit in a
/// row along the bottom. Positions come back in thousandths of the canvas (0–1000)
/// and are the same every time for the same graph.
pub fn layout_graph(
    count: usize,
    edges: &[(usize, usize)],
    unlinked: &[bool],
    forces: GraphForces,
) -> Vec<(i32, i32)> {
    let mut out = vec![(500, 500); count];
    let linked: Vec<usize> = (0..count).filter(|i| !unlinked[*i]).collect();
    let loose: Vec<usize> = (0..count).filter(|i| unlinked[*i]).collect();

    if !linked.is_empty() {
        let n = linked.len();
        let slot: std::collections::BTreeMap<usize, usize> =
            linked.iter().enumerate().map(|(s, i)| (*i, s)).collect();
        // Start on a golden-angle spiral so the result never depends on chance.
        let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
        let mut pos: Vec<(f64, f64)> = (0..n)
            .map(|k| {
                let r = 0.35 * ((k as f64 + 0.5) / n as f64).sqrt();
                let a = k as f64 * golden;
                (r * a.cos(), r * a.sin())
            })
            .collect();
        let links: Vec<(usize, usize)> = edges
            .iter()
            .filter_map(|(a, b)| Some((*slot.get(a)?, *slot.get(b)?)))
            .filter(|(a, b)| a != b)
            .collect();
        let ideal = 0.06 + 0.24 * f64::from(forces.link_distance.clamp(0, 100)) / 100.0;
        let repel = 0.0004 + 0.004 * f64::from(forces.repel.clamp(0, 100)) / 100.0;
        let pull = 0.002 + 0.06 * f64::from(forces.centre_pull.clamp(0, 100)) / 100.0;
        let mut step = 0.05;
        for _ in 0..300 {
            let mut force = vec![(0.0f64, 0.0f64); n];
            for i in 0..n {
                for j in (i + 1)..n {
                    let dx = pos[i].0 - pos[j].0;
                    let dy = pos[i].1 - pos[j].1;
                    let d2 = (dx * dx + dy * dy).max(1e-4);
                    let f = repel / d2;
                    let d = d2.sqrt();
                    force[i].0 += f * dx / d;
                    force[i].1 += f * dy / d;
                    force[j].0 -= f * dx / d;
                    force[j].1 -= f * dy / d;
                }
            }
            for (a, b) in &links {
                let dx = pos[*b].0 - pos[*a].0;
                let dy = pos[*b].1 - pos[*a].1;
                let d = (dx * dx + dy * dy).sqrt().max(1e-3);
                let f = (d - ideal) * 0.5;
                force[*a].0 += f * dx / d;
                force[*a].1 += f * dy / d;
                force[*b].0 -= f * dx / d;
                force[*b].1 -= f * dy / d;
            }
            for k in 0..n {
                force[k].0 -= pull * pos[k].0;
                force[k].1 -= pull * pos[k].1;
                let len = (force[k].0.powi(2) + force[k].1.powi(2)).sqrt();
                if len > 0.0 {
                    let m = len.min(step);
                    pos[k].0 += force[k].0 / len * m;
                    pos[k].1 += force[k].1 / len * m;
                }
            }
            step = (step * 0.985).max(0.002);
        }
        // Fit into the canvas, leaving room for labels and the row of loose objects.
        let (min_x, max_x) = pos.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
            (lo.min(p.0), hi.max(p.0))
        });
        let (min_y, max_y) = pos.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
            (lo.min(p.1), hi.max(p.1))
        });
        let bottom = if loose.is_empty() { 900.0 } else { 760.0 };
        let span_x = (max_x - min_x).max(1e-6);
        let span_y = (max_y - min_y).max(1e-6);
        for (k, i) in linked.iter().enumerate() {
            let x = if n == 1 {
                500.0
            } else {
                80.0 + (pos[k].0 - min_x) / span_x * 840.0
            };
            let y = if n == 1 {
                (120.0 + bottom) / 2.0
            } else {
                120.0 + (pos[k].1 - min_y) / span_y * (bottom - 120.0)
            };
            out[*i] = (x.round() as i32, y.round() as i32);
        }
    }

    if !loose.is_empty() {
        let n = loose.len() as f64;
        for (k, i) in loose.iter().enumerate() {
            let x = 80.0 + (k as f64 + 0.5) / n * 840.0;
            out[*i] = (x.round() as i32, 880);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linked_objects_sit_closer_than_strangers_and_loose_ones_line_the_bottom() {
        // 0-1-2 is a chain, 3-4 a pair, 5 has no links.
        let edges = [(0, 1), (1, 2), (3, 4)];
        let unlinked = [false, false, false, false, false, true];
        let pos = layout_graph(6, &edges, &unlinked, GraphForces::default());
        let d = |a: usize, b: usize| {
            let dx = f64::from(pos[a].0 - pos[b].0);
            let dy = f64::from(pos[a].1 - pos[b].1);
            (dx * dx + dy * dy).sqrt()
        };
        assert!(d(0, 1) < d(0, 4), "{pos:?}");
        assert_eq!(pos[5].1, 880);
        for p in &pos[..5] {
            assert!(
                (80..=920).contains(&p.0) && (120..=760).contains(&p.1),
                "{pos:?}"
            );
        }
        // Same graph, same picture.
        assert_eq!(
            pos,
            layout_graph(6, &edges, &unlinked, GraphForces::default())
        );
    }
}
