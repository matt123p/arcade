use super::{Events, Input, Outcome, STEP, art::*, flight::*};
use crate::{
    canvas::{Canvas, rounded},
    model::{color, streak},
    render::Scene,
};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

const CENTER: Vec2 = vec2(600., 417.);
const ORE: [u32; 3] = [0x54ffcc, 0xffbb47, 0xff6fd3];
#[derive(Clone, Copy)]
pub struct Rock {
    p: Vec2,
    v: Vec2,
    size: usize,
    spin: f32,
    ore: usize,
}
impl Rock {
    fn radius(&self) -> f32 {
        [18., 32., 53.][self.size]
    }
}
struct Pickup {
    p: Vec2,
    ore: usize,
    life: f32,
}
pub struct Quarry {
    pilot: Pilot,
    pub rocks: Vec<Rock>,
    gems: Vec<Pickup>,
    sparks: Vec<(Vec2, Vec2, f32, usize)>,
}
impl Quarry {
    pub fn new(stage: u32) -> Self {
        let n = (stage + 3).min(10);
        let mut rng = fastrand::Rng::with_seed(310 + stage as u64);
        let rocks = (0..n)
            .map(|i| {
                let a = (i as f32 + 0.31) * TAU / n as f32 + stage as f32 * 0.21;
                Rock {
                    p: CENTER + Vec2::from_angle(a) * vec2(458., 248.),
                    v: Vec2::from_angle(a + 2.42 + rng.f32() * 1.43)
                        * (48. + rng.f32() * 36. + stage.min(15) as f32 * 5.),
                    size: if i % 3 == 1 { 1 } else { 2 },
                    spin: rng.f32() * TAU,
                    ore: i as usize % 3,
                }
            })
            .collect();
        Self {
            pilot: Pilot::new(CENTER),
            rocks,
            gems: vec![],
            sparks: vec![],
        }
    }
    pub fn respawn(&mut self) {
        self.pilot = Pilot::new(CENTER);
    }
    pub fn step(&mut self, input: &Input, e: &mut Events) -> Outcome {
        self.pilot.advance(input, e, 0.);
        for r in &mut self.rocks {
            r.p = wrap(r.p + r.v * STEP);
            r.spin += STEP * (0.8 + r.v.x * 0.009);
        }
        self.sparks.retain_mut(|(p, v, life, _)| {
            *p += *v * STEP;
            *life -= STEP;
            *life > 0.
        });
        self.gems.retain_mut(|g| {
            g.life -= STEP;
            if distance(self.pilot.p, g.p) < 32. {
                e.award(275, g.p);
                return false;
            }
            g.life > 0.
        });
        for i in (0..self.pilot.bolts.len()).rev() {
            let b = &self.pilot.bolts[i];
            if let Some(j) = self
                .rocks
                .iter()
                .position(|r| distance(r.p, b.p) < r.radius() + 3.)
            {
                let r = self.rocks.swap_remove(j);
                let axis = b.v.normalize().perp();
                self.pilot.bolts.swap_remove(i);
                e.points += [120, 70, 40][r.size];
                e.tones.push((240. + r.size as f32 * 42., 62., 0.15));
                for j in 0..12 {
                    let v = Vec2::from_angle(j as f32 * 2.4) * ((j % 5) as f32 * 30. + 86.);
                    self.sparks.push((r.p, v, 0.34, r.ore));
                }
                if r.size > 0 {
                    for side in [-1., 1.] {
                        self.rocks.push(Rock {
                            p: wrap(r.p + axis * side * r.radius() * 0.55),
                            v: r.v + axis * side * 72.,
                            size: r.size - 1,
                            ..r
                        });
                    }
                } else {
                    self.gems.push(Pickup {
                        p: r.p,
                        ore: r.ore,
                        life: 7.,
                    });
                }
            }
        }
        if self.rocks.is_empty() {
            return Outcome::Clear;
        }
        if self.pilot.grace <= 0.
            && self
                .rocks
                .iter()
                .any(|r| distance(self.pilot.p, r.p) < r.radius() + 11.)
        {
            return Outcome::Crash(self.pilot.p);
        }
        Outcome::Play
    }
    pub fn draw(&self, s: &mut Scene, t: f32, dead: bool) {
        for i in 0..3 {
            let u = (t * 0.09 + i as f32 * 0.36).fract();
            let p = vec2(1440. - u * 1650., 130. + i as f32 * 171. + u * 154.);
            for j in 0..12 {
                let tail = p + vec2(9., -0.84) * j as f32;
                streak(
                    s,
                    tail,
                    tail + vec2(9., -0.84),
                    2.,
                    36.,
                    color(0x839de0, 0.28 - j as f32 * 0.023),
                );
            }
            disk(s, p, 2.1, 37., 0xb7caff);
        }
        for i in 0..45 {
            let p = vec2(
                (i as f32 * 349. - t * (6. + (i % 4) as f32 * 3.)).rem_euclid(1200.),
                (i * 137 % 632 + 103) as f32,
            );
            disk(s, p, 0.9 + 0.6 * (t + i as f32).sin(), 42., 0xb5e2ff);
        }
        for r in &self.rocks {
            let radius = r.radius();
            copies(r.p, radius + 5., |p| rock(s, p, radius, r.spin, r.ore));
        }
        for g in &self.gems {
            if g.life > 1. || (g.life * 20.).sin() > 0. {
                gem(
                    s,
                    g.p + vec2(0., 3. * (4. * t + g.p.x).sin()),
                    11.,
                    95.,
                    ORE[g.ore],
                );
            }
        }
        for &(p, v, life, ore) in &self.sparks {
            streak(s, p, p + v * 0.04, 3., 98., color(ORE[ore], life / 0.34));
        }
        self.pilot.draw(s, t, false, dead);
        if !dead {
            copies(self.pilot.p, 32., |p| {
                if p != self.pilot.p {
                    ship(s, p, self.pilot.angle, t, false, false, 1.)
                }
            });
        }
    }
}

fn copies(p: Vec2, r: f32, mut draw: impl FnMut(Vec2)) {
    let dx = if p.x < r {
        SKY.x
    } else if p.x > SKY.x - r {
        -SKY.x
    } else {
        0.
    };
    let dy = if p.y < 84. + r {
        SKY.y
    } else if p.y > 750. - r {
        -SKY.y
    } else {
        0.
    };
    draw(p);
    if dx != 0. {
        draw(p + vec2(dx, 0.));
    }
    if dy != 0. {
        draw(p + vec2(0., dy));
    }
    if dx != 0. && dy != 0. {
        draw(p + vec2(dx, dy));
    }
}

fn rock(s: &mut Scene, p: Vec2, r: f32, a: f32, ore: usize) {
    // Uneven ridges and inset edges make each silhouette legible as it spins.
    // Keep most vertices close to the radius used by the collision test.
    const PROFILES: [[f32; 14]; 3] = [
        [
            1., 0.96, 0.65, 1.04, 0.93, 1., 0.82, 1.02, 1., 0.9, 0.64, 1.01, 0.98, 0.9,
        ],
        [
            0.91, 1.02, 0.89, 1., 0.63, 0.98, 1., 0.91, 0.99, 0.92, 1.02, 0.58, 0.96, 1.,
        ],
        [
            1.04, 0.91, 0.93, 1.02, 0.79, 0.96, 0.6, 1., 0.94, 1.03, 0.96, 0.84, 1.02, 0.65,
        ],
    ];
    let profile = &PROFILES[ore];
    let rim: [_; 15] = std::array::from_fn(|i| {
        let j = i % profile.len();
        let angle = a + (j as f32 + 0.18 * (j as f32 * 2.7).sin()) * TAU / profile.len() as f32;
        p + Vec2::from_angle(angle) * r * profile[j]
    });
    let phosphor = [0xa3ffec, 0xffdfa2, 0xe9bbff][ore];
    hull(
        s,
        &rim,
        p,
        (r * 0.55).min(14.),
        62.,
        [0x225363, 0x694051, 0x503775][ore],
    );
    trace(s, &rim, 2., 63., phosphor);
}

fn gem(s: &mut Scene, p: Vec2, r: f32, z: f32, col: u32) {
    let outline = [(0., -1.2), (0.85, 0.), (0., 1.2), (-0.85, 0.), (0., -1.2)]
        .map(|(x, y)| p + vec2(x, y) * r);
    hull(s, &outline, p, r, z - 1., col);
    trace(s, &outline, 2.2, z, col);
    s.beam(p - Vec2::Y * 3., p + Vec2::Y * 3., 2.6, z + 1., col);
}

pub fn backdrop(c: &mut Canvas, stage: u32) {
    let hue = [0x0a0b20, 0x031822, 0x190a20][(stage as usize - 1) % 3];
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        84.,
        750.,
        &[(0., 0x030611), (0.68, hue), (1., 0x030512)],
    );
    let mut rng = fastrand::Rng::with_seed(stage as u64 * 96);
    for _ in 0..260 {
        let x = rng.f32() * 1200.;
        let y = rng.f32() * 666. + 84.;
        c.dot(x, y, 0.45 + rng.f32() * 0.75, 0x95b5ff, rng.u8(40..147));
    }
    // Faint latitude and longitude lines on the distant planet.
    let x = if stage % 2 == 1 { 890. } else { 270. };
    let center = vec2(x, 479.);
    let tilt = Vec2::from_angle(-0.35);
    let point = |v: Vec2| (center + tilt.rotate(v) * 161.).into();
    for i in -3..=3 {
        let u = i as f32 / 4.;
        let meridian: [_; 41] = std::array::from_fn(|j| {
            let a = (j as f32 / 40. - 0.5) * TAU * 0.5;
            point(vec2(a.cos() * u, a.sin()))
        });
        c.line(&meridian, 1., 0x728fea, 46);
        let length = (1. - u * u).sqrt();
        c.line(
            &[point(vec2(-length, u)), point(vec2(length, u))],
            1.,
            0x728fea,
            46,
        );
    }
    let edge = tiny_skia::PathBuilder::from_circle(x, center.y, 161.).unwrap();
    c.stroke(&edge, 1.5, 0x829dff, 70);
}
pub fn attract(s: &mut Scene, x: f32, t: f32) {
    rock(s, vec2(x + 42., 350.), 31., t * 0.68, 2);
    rock(s, vec2(x - 42., 336.), 15., -t, 1);
    ship(
        s,
        vec2(x - 24., 407. + 4. * t.sin()),
        -0.84,
        t,
        true,
        false,
        1.44,
    );
    gem(s, vec2(x + 60., 421. + 6. * t.cos()), 10., 100., ORE[0]);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edge_hits_split_rocks_and_gems_are_optional() {
        let mut q = Quarry::new(1);
        q.rocks = vec![Rock {
            p: vec2(5., 260.),
            v: Vec2::ZERO,
            size: 1,
            spin: 0.,
            ore: 0,
        }];
        let mut e = Events::default();
        let input = Input::default();
        let bolt = |p| Bolt {
            p,
            v: Vec2::X,
            life: 1.,
        };
        q.pilot.bolts.push(bolt(vec2(1198., 260.)));
        assert!(matches!(q.step(&input, &mut e), Outcome::Play));
        assert_eq!(e.points, 70);
        assert_eq!(q.rocks.len(), 2);
        assert!(q.rocks.iter().all(|r| r.size == 0));
        q.pilot.bolts.push(bolt(q.rocks[0].p));
        q.step(&input, &mut e);
        assert_eq!(q.gems.len(), 1);
        q.pilot.p = q.gems[0].p;
        q.step(&input, &mut e);
        assert_eq!(e.points, 70 + 120 + 275);
        q.pilot.bolts.push(bolt(q.rocks[0].p));
        assert!(matches!(q.step(&input, &mut e), Outcome::Clear));
    }
    #[test]
    fn grace_expires_and_thrust_wraps() {
        let mut q = Quarry::new(1);
        let mut e = Events::default();
        q.pilot.p = vec2(5., 85.);
        q.pilot.v = vec2(-300., -300.);
        for _ in 0..4 {
            q.step(&Input::default(), &mut e);
        }
        assert!(q.pilot.p.x > 1190. && q.pilot.p.y > 740.);
        q.pilot.v = Vec2::ZERO;
        q.rocks[0].p = vec2(2., 87.);
        assert!(matches!(q.step(&Input::default(), &mut e), Outcome::Play));
        q.pilot.grace = 0.;
        assert!(matches!(
            q.step(&Input::default(), &mut e),
            Outcome::Crash(_)
        ));
        q.respawn();
        assert!(q.pilot.grace > 0. && q.pilot.p == CENTER);
    }
}
