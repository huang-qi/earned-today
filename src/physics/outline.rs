// Derive fixed-orientation contact polygons from the four item silhouettes.
// Built only when a custom pack is selected, never in the frame loop.
use super::{Boundary, Contacts};

const SCALE: f32 = 6.;

struct Mask {
    side: usize,
    // Horizontal opaque runs (row, left, exclusive right).
    spans: Vec<(usize, usize, usize)>,
    bounds: [f32; 4],
}

fn mask(rgba: &[u8], kind: usize) -> Result<Mask, String> {
    let side = ((7 + kind) as f32 * 2.1 * SCALE).round() as usize;
    let sample = |i: usize| (2 * i + 1) * 32 / side;
    let mut bounds = [side, side, 0, 0];
    let mut spans = Vec::new();
    for y in 0..side {
        let row = sample(y) * 256 + kind * 64;
        let mut start = None;
        for x in 0..=side {
            if x < side && rgba[(row + sample(x)) * 4 + 3] >= 128 {
                start.get_or_insert(x);
            } else if let Some(left) = start.take() {
                spans.push((y, left, x));
                bounds[0] = bounds[0].min(left);
                bounds[1] = bounds[1].min(y);
                bounds[2] = bounds[2].max(x);
                bounds[3] = y + 1;
            }
        }
    }
    if spans.is_empty() {
        return Err(format!("第 {} 件战利品没有可碰撞的像素", kind + 1));
    }
    Ok(Mask {
        side,
        spans,
        bounds: bounds.map(|v| (v as f32 - side as f32 * 0.5) / SCALE),
    })
}

fn contact(a: &Mask, b: &Mask) -> Boundary {
    // Each pair of opaque runs overlaps over a rectangle in center-offset
    // space. Accumulate horizontal range differences, with one empty border.
    let n = a.side + b.side;
    let stride = n + 2;
    let mut rows = vec![0i32; stride * stride];
    for &(y, l, r) in &a.spans {
        for &(v, s, t) in &b.spans {
            let row = (y + b.side - v) * stride;
            let x0 = row + 1 + l + b.side - t;
            let x1 = row + 1 + r + b.side - s;
            rows[x0] += 1;
            rows[x1] -= 1;
            rows[x0 + stride] += 1;
            rows[x1 + stride] -= 1;
        }
    }
    for row in rows.chunks_exact_mut(stride) {
        for x in 1..stride {
            row[x] += row[x - 1];
        }
    }

    // Clockwise edges around solid cells. Keep separate loops for detached
    // parts and holes. A shared corner may have two outgoing edges.
    let mut turns = vec![0u8; rows.len()];
    for y in 1..=n {
        for x in 1..=n {
            let i = y * stride + x;
            if rows[i] == 0 {
                continue;
            }
            if rows[i - stride] == 0 {
                turns[i] |= 1;
            }
            if rows[i + 1] == 0 {
                turns[i + 1] |= 2;
            }
            if rows[i + stride] == 0 {
                turns[i + stride + 1] |= 4;
            }
            if rows[i - 1] == 0 {
                turns[i + stride] |= 8;
            }
        }
    }
    let mut result = Boundary::default();
    let center = 1. + n as f32 * 0.5;
    let delta = [1, stride as isize, -1, -(stride as isize)];
    for start in 0..turns.len() {
        while turns[start] != 0 {
            let mut i = start;
            let mut path = Vec::new();
            let mut dir = turns[i].trailing_zeros() as usize;
            loop {
                let right = (dir + 1) % 4;
                dir = if turns[i] & (1 << right) != 0 {
                    right
                } else {
                    turns[i].trailing_zeros() as usize
                };
                turns[i] &= !(1 << dir);
                path.push([(i % stride) as f32 - center, (i / stride) as f32 - center]);
                i = i.wrapping_add_signed(delta[dir]);
                if i == start {
                    break;
                }
            }
            simplify(&mut path);
            for p in &mut path {
                p[0] /= SCALE;
                p[1] /= SCALE;
            }
            result.add_loop(&path);
        }
    }
    result
}

// Iterative Douglas-Peucker, within a quarter of a logical pixel. A rough
// custom silhouette must not exhaust the application's call stack.
fn simplify(points: &mut Vec<[f32; 2]>) {
    let mut keep = vec![false; points.len()];
    let mut pending = vec![(0, points.len())];
    while let Some((i, j)) = pending.pop() {
        keep[i] = true;
        let [x, y] = points[i];
        let [u, v] = points[j % points.len()];
        let (dx, dy) = (u - x, v - y);
        let length = (dx * dx + dy * dy).max(1.);
        let mut max = 1.5 * 1.5;
        let mut split = None;
        for k in i + 1..j {
            let (a, b) = (points[k][0] - x, points[k][1] - y);
            let t = ((a * dx + b * dy) / length).clamp(0., 1.);
            let d = (a - t * dx).powi(2) + (b - t * dy).powi(2);
            if d > max {
                max = d;
                split = Some(k);
            }
        }
        if let Some(k) = split {
            pending.push((i, k));
            pending.push((k, j));
        }
    }
    if keep.iter().filter(|&&b| b).count() >= 3 {
        let mut flags = keep.into_iter();
        points.retain(|_| flags.next().unwrap_or(false));
    }
}

pub(super) fn build(png: &[u8]) -> Result<Contacts, String> {
    let data = crate::pack::rgba(png, 256, 64)?;
    from_pixels(&data)
}

fn from_pixels(data: &[u8]) -> Result<Contacts, String> {
    let masks = [
        mask(data, 0)?,
        mask(data, 1)?,
        mask(data, 2)?,
        mask(data, 3)?,
    ];
    let mut pairs: [[Boundary; 4]; 4] = Default::default();
    for i in 0..4 {
        for j in i..4 {
            pairs[i][j] = contact(&masks[i], &masks[j]);
            if i != j {
                pairs[j][i] = Boundary(
                    pairs[i][j]
                        .0
                        .iter()
                        .map(|&([x, y], [u, v])| ([-x, -y], [-u, -v]))
                        .collect(),
                );
            }
        }
    }
    Ok(Contacts {
        bounds: masks.map(|m| m.bounds),
        pairs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{push, Loot, Pile};

    #[test]
    fn pack_contacts_survive_invalid_replacement_and_clear_on_builtin() {
        let mut pile = Pile::default();
        let tile = include_bytes!("../../examples/rabbit/loot.png");
        pile.set_custom_loot(Some(tile)).unwrap();
        assert!(pile.set_custom_loot(Some(&tile[..24])).is_err());
        assert!(pile
            .set_custom_loot(Some(include_bytes!("../../examples/rabbit/avatar.png")))
            .is_err());
        pile.restore(Loot {
            total: 9999,
            left: 0,
        });
        pile.shake(114.);
        for _ in 0..65 {
            pile.step(1. / 30.);
        }
        assert_eq!(pile.bodies.len(), 36);
        assert!(!pile.active);
        let custom = pile.custom.as_ref().unwrap();
        for b in &pile.bodies {
            assert!(b.y + custom.bounds[b.kind][3] <= 78.001);
            assert!(b.x + custom.bounds[b.kind][0] >= -0.001);
        }
        pile.set_custom_loot(None).unwrap();
        assert!(pile.custom.is_none());
    }

    #[test]
    fn separated_parts_keep_the_gap_and_bounds() {
        let mut rgba = vec![0; 256 * 64 * 4];
        for x in [8, 9, 54, 55] {
            for y in 8..56 {
                rgba[(y * 256 + x) * 4 + 3] = 255;
            }
        }
        assert!(from_pixels(&rgba).is_err());
        for x in 64..256 {
            for y in 29..35 {
                if (29..35).contains(&(x % 64)) {
                    rgba[(y * 256 + x) * 4 + 3] = 255;
                }
            }
        }
        let table = from_pixels(&rgba).unwrap();
        let pair = &table.pairs[0][1];
        assert!(push(pair, 0., 0.).is_none());
        assert!(push(pair, -5.25, 0.).is_some());
        assert!(push(pair, 5.25, 0.).is_some());
        assert!(push(&table.pairs[1][0], -5.25, 0.).is_some());
        assert!(table.bounds[0][0] < -5.0 && table.bounds[0][2] > 5.0);
    }
}
