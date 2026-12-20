use super::{Events, Input, Outcome, STEP, art::*, flight::*};
use crate::{
    canvas::{Canvas, rounded},
    model::{color, streak, tint},
    render::Scene,
};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

const CENTER: Vec2 = vec2(600., 417.);
const ORE: [[u32; 3]; 3] = [
    [0xe1faff, 0x46fce9, 0x1383aa],
    [0xfff7ce, 0xffce46, 0xec6e24],
    [0xffddfb, 0xff74e7, 0x9041cc],
];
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
                    color(0x95adea, 0.42 - j as f32 * 0.034),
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
            streak(s, p, p + v * 0.04, 3., 98., color(ORE[ore][1], life / 0.34));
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
    let rim = |i: usize| {
        let k = i % 11;
        let d = Vec2::from_angle(a + k as f32 * TAU / 11.);
        d * r * (0.86 + ((k * 7 + ore * 5) % 11) as f32 * 0.022)
    };
    let palette = ORE[ore];
    for i in 0..11 {
        let u = rim(i);
        let v = rim(i + 1);
        let lit = 0.82 - (u.x + u.y) * 0.25 / r;
        let hue = [0x7169ae, 0xa36857, 0x845894][ore];
        let col = tint(hue, lit, 0.03);
        let top = p + u * 0.68;
        let next = p + v * 0.68;
        for tri in [[p + u, p + v, top], [top, p + v, next]] {
            s.triangle(tri.map(|pt| pt.extend(61.)), col);
        }
        s.triangle(
            [p, top, next].map(|pt| pt.extend(62.)),
            tint(hue, lit + 0.32, 0.085),
        );
        streak(s, p + u, p + v, 2., 63., color(palette[1], 0.76));
        if i % 3 == 1 {
            let pit = p + u * 0.49;
            disk(s, pit, r * 0.135, 64., 0x40345c);
            disk(s, pit + vec2(0.025, 0.028) * r, r * 0.095, 65., 0x61517c);
        }
    }
    gem(s, p, r * 0.32, 68., palette);
}
pub fn backdrop(c: &mut Canvas, stage: u32) {
    let hue = [0x342364, 0x113c5d, 0x59234c][(stage as usize - 1) % 3];
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        84.,
        750.,
        &[(0., 0x080f2b), (0.68, hue), (1., 0x0c1636)],
    );
    let mut rng = fastrand::Rng::with_seed(stage as u64 * 96);
    for i in 0..460 {
        let x = rng.f32() * 1200.;
        let y = rng.f32() * 666. + 84.;
        if i % 28 == 0 {
            c.star(x, y, 3.7, 0x7996d9);
        } else {
            c.dot(x, y, 0.4 + rng.f32() * 1.2, 0xb5d7ff, rng.u8(60..180));
        }
    }
    let x = if stage % 2 == 1 { 890. } else { 270. };
    for r in [245., 205., 185.] {
        c.dot(x, 479., r, 0x407dd3, 22);
    }
    let sphere = tiny_skia::PathBuilder::from_circle(x, 479., 169.).unwrap();
    c.gradient(
        &sphere,
        310.,
        650.,
        &[
            (0., 0x486bb3),
            (0.21, 0x354083),
            (0.58, 0x221e54),
            (1., 0x171638),
        ],
    );
    for (u, v, r) in [
        (-72., -73., 37.),
        (-2., -115., 16.),
        (94., -62., 26.),
        (-122., 22., 18.),
        (-41., 42., 48.),
    ] {
        c.dot(x + u, 479. + v, r, 0x171842, 90);
    }
    c.dot(x - 243., 310., 44., 0x5a477e, 255);
    c.dot(x - 233., 320., 42., 0x221d50, 255);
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
