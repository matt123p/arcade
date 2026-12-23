use super::race::{Track, WIDTH};
use super::tracks::Location;
use glam::Vec2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Surface {
    Water,
    Coffee,
    Juice,
    Oil,
    Sand,
    Dune,
    Paint(u32),
    Chalk,
    Syrup,
    Chocolate,
}

impl Location {
    pub fn surfaces(self) -> &'static [Surface] {
        use Surface::*;
        match self {
            Self::Desktop => &[Water, Coffee],
            Self::Dining => &[Water, Syrup],
            Self::Bedroom => &[Paint(0xff438b), Chalk, Paint(0x70ed4c)],
            Self::Snooker => &[Chalk, Water],
            Self::Vinyl => &[Oil, Water],
            Self::Backseat => &[Oil, Juice],
            Self::Beach => &[Sand, Dune, Water],
            Self::Blackboard => &[Chalk, Paint(0xff438b), Paint(0xffb912)],
            Self::Candy => &[Syrup, Chocolate],
            Self::Space => &[Oil, Dune],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Area(Surface),
    Hole,
    Bumper,
    Boost,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hazard {
    pub kind: Kind,
    pub pos: Vec2,
    pub dir: Vec2,
    pub s: f32,
}

impl Surface {
    pub fn residue(self) -> Option<u32> {
        match self {
            Self::Paint(rgb) => Some(rgb),
            Self::Coffee => Some(0x864220),
            Self::Juice => Some(0xff9b13),
            Self::Syrup => Some(0xe88519),
            Self::Chocolate => Some(0x77352c),
            _ => None,
        }
    }
}

// Smooth a closed outline once. Use the same edge for drawing and tyre contact.
pub fn spill_outline() -> &'static [(f32, f32)] {
    static OUTLINE: std::sync::OnceLock<Vec<(f32, f32)>> = std::sync::OnceLock::new();
    OUTLINE.get_or_init(|| {
        let knots = [
            (89., -9.),
            (63., -5.),
            (49., -14.),
            (36., -8.),
            (24., -19.),
            (30., -37.),
            (14., -32.),
            (-1., -49.),
            (-19., -40.),
            (-15., -27.),
            (-39., -25.),
            (-29., -14.),
            (-46., 3.),
            (-36., 20.),
            (-17., 14.),
            (-17., 38.),
            (2., 45.),
            (10., 28.),
            (34., 35.),
            (29., 17.),
            (49., 5.),
            (66., 16.),
            (91., 9.),
        ]
        .map(Vec2::from);
        let mut points = Vec::new();
        for i in 0..knots.len() {
            let a = knots[i];
            let b = knots[(i + 1) % knots.len()];
            let c = knots[(i + 2) % knots.len()];
            for j in 0..6 {
                let t = j as f32 / 6.;
                let v = (a + b) * 0.5 * (1. - t).powi(2)
                    + b * 2. * t * (1. - t)
                    + (b + c) * 0.5 * t * t;
                points.push(v.into());
            }
        }
        points.push(points[0]);
        points
    })
}

impl Hazard {
    pub fn layout(track: &Track, pinball: &super::pinball::Pinball, seed: u64) -> Vec<Self> {
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut hazards = Vec::new();
        // Keep the grid, ramps, animals and pinball targets clear. Shuffle each
        // group separately so every sector has both risks and rewards.
        let mut areas = track.location.surfaces().iter().copied().cycle();
        let mut kinds = [
            None,
            Some(Kind::Hole),
            Some(Kind::Bumper),
            Some(Kind::Boost),
            None,
            Some(Kind::Bumper),
            Some(Kind::Boost),
        ];
        let mut s = 100.;
        while s < track.length - 365. {
            s += 120. + rng.f32() * 30.;
            let (center, dir) = track.sample(s);
            if track.pads.iter().any(|pad| (s - pad.s).abs() < 78.)
                || track
                    .crossings
                    .iter()
                    .any(|&cross| (s - cross).abs() < 132.)
                || pinball
                    .targets
                    .iter()
                    .any(|t| center.distance_squared(t.pos) < 82. * 82.)
            {
                s -= 95.;
                continue;
            }
            let n = hazards.len() % kinds.len();
            if n == 0 {
                rng.shuffle(&mut kinds);
            }
            let kind = kinds[n].unwrap_or_else(|| Kind::Area(areas.next().unwrap()));
            let side = if rng.bool() { 1. } else { -1. };
            let lane = side
                * match kind {
                    Kind::Area(_) => 24. + rng.f32() * 10.,
                    Kind::Hole => 18. + rng.f32() * 22.,
                    Kind::Bumper => WIDTH - 30. - rng.f32() * 16.,
                    Kind::Boost => rng.f32() * 32.,
                };
            hazards.push(Self {
                kind,
                pos: center + dir.perp() * lane,
                // For spills +X points back towards the source on the verge.
                dir: if matches!(kind, Kind::Area(_)) {
                    dir.perp() * side
                } else {
                    dir
                },
                s,
            });
        }
        hazards
    }

    pub fn touches(&self, pos: Vec2) -> bool {
        let v = pos - self.pos;
        match self.kind {
            Kind::Area(surface) if surface.residue().is_some() => {
                let x = v.dot(self.dir);
                let y = self.dir.perp_dot(v);
                if !(-46. ..=91.).contains(&x) || y.abs() > 49. {
                    return false;
                }
                let mut inside = false;
                for edge in spill_outline().windows(2) {
                    let [(ax, ay), (bx, by)] = [edge[0], edge[1]];
                    if (ay > y) != (by > y) && x < ax + (y - ay) * (bx - ax) / (by - ay) {
                        inside = !inside;
                    }
                }
                inside
            }
            Kind::Area(surface) => {
                let x = v.dot(self.dir);
                let y = v.perp_dot(self.dir).abs();
                let width = if matches!(surface, Surface::Sand | Surface::Dune) {
                    38.
                } else {
                    13.
                };
                (x / 41.).powi(2) + (y / 45.).powi(2) < 1. || (0. ..=58.).contains(&x) && y < width
            }
            Kind::Hole => v.length_squared() < 21. * 21.,
            Kind::Bumper => v.length_squared() < 31. * 31.,
            Kind::Boost => v.dot(self.dir).abs() < 30. && v.perp_dot(self.dir).abs() < 22.,
        }
    }
}
