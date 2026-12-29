//! Collision shapes, motion and settling of the physical collection.
mod harvest;
use crate::model::Loot;
pub use harvest::Treasure;
mod outline;

const DT: f32 = 1. / 90.;
pub const W: f32 = 246.;
pub const ENTRY_X: f32 = 176.;
const H: f32 = 78.;

// For two fixed-orientation sprites, their center difference lies inside
// A - B exactly when their opaque regions overlap.
#[derive(serde::Deserialize)]
struct Contacts {
    bounds: [[f32; 4]; 4],
    pairs: [[Boundary; 4]; 4],
}

fn contacts(family: usize) -> &'static Contacts {
    static TABLE: std::sync::OnceLock<[Contacts; 2]> = std::sync::OnceLock::new();
    &TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../resources/contacts.json")).expect("loot contacts")
    })[family]
}

#[derive(Default, serde::Deserialize)]
#[serde(from = "Vec<[f32; 2]>")]
struct Boundary(Vec<([f32; 2], [f32; 2])>);

impl Boundary {
    fn add_loop(&mut self, path: &[[f32; 2]]) {
        self.0.extend(
            path.iter()
                .copied()
                .zip(path.iter().copied().cycle().skip(1)),
        );
    }
}
impl From<Vec<[f32; 2]>> for Boundary {
    fn from(path: Vec<[f32; 2]>) -> Self {
        let mut result = Self::default();
        result.add_loop(&path);
        result
    }
}

fn push(poly: &Boundary, x: f32, y: f32) -> Option<(f32, f32)> {
    let mut inside = false;
    for &([ax, ay], [bx, by]) in &poly.0 {
        if (ay > y) != (by > y) && x < ax + (y - ay) * (bx - ax) / (by - ay) {
            inside = !inside;
        }
    }
    if !inside {
        return None;
    }
    let mut best = f32::INFINITY;
    let mut shift = (0., 0.);
    for &([ax, ay], [bx, by]) in &poly.0 {
        let (dx, dy) = (bx - ax, by - ay);
        let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
        let (px, py) = (ax + t * dx - x, ay + t * dy - y);
        let d2 = px * px + py * py;
        if d2 < best {
            best = d2;
            shift = (px, py);
        }
    }
    (best > 1e-10).then_some(shift)
}

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub kind: usize,
    pub x: f32,
    pub y: f32,
    pub r: f32,
    vx: f32,
    vy: f32,
    trial: bool,
}
impl Body {
    fn collide(&mut self, b: &mut Self, table: &Contacts) {
        let (dx, dy) = (b.x - self.x, b.y - self.y);
        let [l, t, r, d] = table.bounds[self.kind];
        let [bl, bt, br, bd] = table.bounds[b.kind];
        if dx >= r - bl || dx <= l - br || dy >= d - bt || dy <= t - bd {
            return;
        }
        let Some((px, py)) = push(&table.pairs[self.kind][b.kind], dx, dy) else {
            return;
        };
        let gap = (px * px + py * py).sqrt();
        let (nx, ny) = (px / gap, py / gap);
        let wa = b.r * b.r / (self.r * self.r + b.r * b.r);
        let wb = 1. - wa;
        self.x -= px * wa;
        self.y -= py * wa;
        b.x += px * wb;
        b.y += py * wb;
        let (ux, uy) = (b.vx - self.vx, b.vy - self.vy);
        let speed = nx * ux + ny * uy;
        if speed >= 0. {
            return;
        }
        let impulse = -speed * if speed < -28. { 1.38 } else { 1. };
        let friction = (ny * ux - nx * uy).clamp(-0.24 * impulse, 0.24 * impulse);
        let ix = nx * impulse - ny * friction;
        let iy = ny * impulse + nx * friction;
        self.vx -= wa * ix;
        self.vy -= wa * iy;
        b.vx += wb * ix;
        b.vy += wb * iy;
    }
    fn confine(&mut self, [l, t, r, d]: [f32; 4]) {
        if self.x < -l {
            self.x = -l;
            self.vx = self.vx.abs() * 0.45
        }
        if self.x > W - r {
            self.x = W - r;
            self.vx = -self.vx.abs() * 0.45
        }
        if self.y < -t {
            self.y = -t;
            self.vy = self.vy.abs() * 0.42
        }
        if self.y > H - d {
            self.y = H - d;
            if self.vy > 0. {
                self.vy = if self.vy > 28. { -0.42 * self.vy } else { 0. };
                self.vx *= 0.83;
            }
        }
    }
}

#[derive(Default)]
pub struct Pile {
    pub bodies: Vec<Body>,
    pub active: bool,
    family: usize,
    custom: Option<Box<Contacts>>,
    quiet: u8,
    steps: u16,
    lag: f32,
}
impl Pile {
    pub fn set_custom_loot(&mut self, png: Option<&[u8]>) -> Result<(), String> {
        self.custom = png.map(outline::build).transpose()?.map(Box::new);
        Ok(())
    }
    fn wake(&mut self) {
        self.active = !self.bodies.is_empty();
        self.quiet = 0;
        self.steps = 0;
    }
    fn add(&mut self, kind: usize, trial: bool, center: bool) {
        let i = self.bodies.len() as f32;
        let r = 7. + kind as f32;
        let table = self
            .custom
            .as_deref()
            .unwrap_or_else(|| contacts(self.family));
        let [l, t, right, _] = table.bounds[kind];
        let x = if center {
            ENTRY_X
        } else {
            -l + ((0.5 + i * 0.618034) % 1.) * (W - right + l)
        };
        self.bodies.push(Body {
            kind,
            x,
            y: -t + (i % 3.) * 0.2,
            r,
            vx: if center { -78. } else { (i * 3.2).sin() * 56. },
            vy: 90.,
            trial,
        });
        self.wake()
    }
    fn remove_trial(&mut self) {
        let n = self.bodies.len();
        self.bodies.retain(|b| !b.trial);
        if self.bodies.len() != n {
            self.wake()
        }
    }
    fn align(&mut self, loot: Loot, single: bool) {
        let mut kept = [0; 4];
        self.bodies.retain(|b| {
            if kept[b.kind] >= loot.digit(b.kind) || b.trial {
                return false;
            }
            kept[b.kind] += 1;
            true
        });
        for (i, &n) in kept.iter().enumerate() {
            for _ in n..loot.digit(i) {
                self.add(i, false, single)
            }
        }
        self.wake()
    }
    fn restore(&mut self, loot: Loot) {
        self.bodies.clear();
        self.align(loot, false);
        let table = self
            .custom
            .as_deref()
            .unwrap_or_else(|| contacts(self.family));
        for i in 0..self.bodies.len() {
            let (placed, rest) = self.bodies.split_at_mut(i);
            let b = &mut rest[0];
            let [l, _, r, d] = table.bounds[b.kind];
            // First intersection on each vertical drop line.
            let mut heights = [H; W as usize + 1];
            heights.fill(H - d);
            for a in placed.iter() {
                for &([x0, y0], [x1, y1]) in &table.pairs[a.kind][b.kind].0 {
                    if x0 == x1 {
                        continue;
                    }
                    let first = (a.x + x0.min(x1)).ceil().max(0.) as usize;
                    let last = (a.x + x0.max(x1)).floor().min(W) as usize;
                    for xi in first..=last {
                        let y = a.y + y0 + (xi as f32 - a.x - x0) * (y1 - y0) / (x1 - x0);
                        heights[xi] = heights[xi].min(y);
                    }
                }
            }
            let mut best = (-H, 0., 0.);
            for xi in (-l).ceil() as usize..=(W - r).floor() as usize {
                let x = xi as f32;
                let y = heights[xi];
                let candidate = (y, -(b.x - x).abs(), x);
                if candidate > best {
                    best = candidate
                }
            }
            b.x = best.2;
            b.y = best.0;
            b.vx = 0.;
            b.vy = 0.;
        }
        self.active = false;
        self.lag = 0.;
    }
    pub fn shake(&mut self, x: f32) {
        let table = self
            .custom
            .as_deref()
            .unwrap_or_else(|| contacts(self.family));
        for b in &mut self.bodies {
            b.vx = (b.x - x) * 0.65 + 40. * b.x.sin();
            b.vy = -235f32
                .min(1250. / (1. + (b.x - x).abs() / 24.))
                .min((1400. * (b.y + table.bounds[b.kind][1]).max(0.)).sqrt());
        }
        self.wake()
    }
    fn solve(&mut self, passes: u8) {
        let table = self
            .custom
            .as_deref()
            .unwrap_or_else(|| contacts(self.family));
        for _ in 0..passes {
            for i in 0..self.bodies.len() {
                let (head, tail) = self.bodies.split_at_mut(i);
                let b = &mut tail[0];
                for a in head {
                    a.collide(b, table)
                }
            }
            for b in &mut self.bodies {
                b.confine(table.bounds[b.kind])
            }
        }
    }
    fn step(&mut self, dt: f32) {
        if !self.active {
            return;
        }
        self.lag += dt.clamp(0., 8. * DT);
        while self.lag >= DT && self.active {
            self.lag -= DT;
            let mut before = [(0., 0.); 37];
            for (i, b) in self.bodies.iter_mut().enumerate() {
                before[i] = (b.x, b.y);
                b.vy += 780. * DT;
                b.x += b.vx * DT;
                b.y += b.vy * DT;
            }
            self.solve(3);
            let still = self
                .bodies
                .iter()
                .zip(before)
                .all(|(b, (x, y))| (b.x - x).abs() < 0.08 && (b.y - y).abs() < 0.08);
            self.quiet = if still { self.quiet + 1 } else { 0 };
            self.steps += 1;
            if self.quiet >= 12 || self.steps >= 180 {
                self.solve(32);
                self.active = false;
                self.lag = 0.;
                for b in &mut self.bodies {
                    b.vx = 0.;
                    b.vy = 0.;
                }
            }
        }
    }
}

#[cfg(test)]
mod polygon_tests {
    use super::*;

    #[test]
    fn full_trays_settle_after_shaking() {
        for family in 0..crate::theme::THEMES.len() {
            for custom in [false, true] {
                let mut pile = Pile {
                    family,
                    ..Pile::default()
                };
                if custom {
                    pile.set_custom_loot(Some(include_bytes!("../examples/rabbit/loot.png")))
                        .unwrap();
                }
                pile.restore(Loot {
                    total: 9999,
                    left: 0,
                });
                pile.shake(120.);
                for _ in 0..65 {
                    pile.step(1. / 30.);
                }
                assert!(!pile.active);
                assert_eq!(pile.bodies.len(), 36);
                let table = pile.custom.as_deref().unwrap_or_else(|| contacts(family));
                for (i, b) in pile.bodies.iter().enumerate() {
                    let [l, t, r, d] = table.bounds[b.kind];
                    assert!(b.x + l >= -0.001 && b.x + r <= W + 0.001);
                    assert!(b.y + t >= -0.001 && b.y + d <= H + 0.001);
                    for a in &pile.bodies[..i] {
                        if let Some((px, py)) =
                            push(&table.pairs[a.kind][b.kind], b.x - a.x, b.y - a.y)
                        {
                            assert!(
                                px.hypot(py) < 0.25,
                                "family {family}, depth {}",
                                px.hypot(py)
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn bounce() {
        let mut p = Pile::default();
        p.add(0, false, false);
        let y = p.bodies[0].y;
        p.step(0.03);
        assert!(p.bodies[0].y > y);
        let mut bounce = false;
        for _ in 0..30 {
            p.step(1. / 30.);
            bounce |= p.bodies[0].vy < -20.;
        }
        assert!(bounce);
    }
}
