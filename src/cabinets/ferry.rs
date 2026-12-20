use super::{Events, Input, Outcome, STEP, art::*, flight::*};
use crate::{
    canvas::{Canvas, rounded},
    model::{color, streak},
    render::Scene,
};
use glam::{Vec2, vec2};

const PAD: f32 = 603.;
const START: Vec2 = vec2(124., 331.);
struct Sentry {
    p: Vec2,
    cooldown: f32,
}
pub struct Ferry {
    pilot: Pilot,
    floor: [f32; 13],
    roof: [f32; 13],
    pub pods: Vec<Vec2>,
    guns: Vec<Sentry>,
    shots: Vec<Bolt>,
    gravity: f32,
    fuel: f32,
    delay: f32,
}
fn height(line: &[f32; 13], x: f32) -> f32 {
    let f = (x * 0.01).clamp(0., 12.);
    let i = (f as usize).min(11);
    line[i] + (line[i + 1] - line[i]) * (f - i as f32)
}
impl Ferry {
    pub fn new(stage: u32) -> Self {
        let mut rng = fastrand::Rng::with_seed(stage as u64 * 332);
        let mut floor = std::array::from_fn(|i| {
            if i % 2 == 0 {
                651. + rng.f32() * 63.
            } else {
                495. + rng.f32() * 102.
            }
        });
        let mut roof = std::array::from_fn(|i| {
            if i % 2 == 0 {
                119. + rng.f32() * 75.
            } else {
                193. + rng.f32() * 70.
            }
        });
        floor[10..].fill(PAD);
        roof[1] = 138.;
        if stage > 1 {
            let peak = 3 + stage as usize % 6;
            floor[peak] = 449.;
            roof[peak - 1] = 287.;
        }
        let n = 2 + stage.min(3) as usize;
        let pods = (0..n)
            .map(|i| {
                let x = 296. + i as f32 * (583. / (n - 1) as f32);
                // Keep a clear approach even beside a steep sentry peak.
                let mut top = height(&roof, x - 55.).max(height(&roof, x + 55.));
                let mut bottom = height(&floor, x - 55.).min(height(&floor, x + 55.));
                for j in 0..=12 {
                    if (x - 100. * j as f32).abs() <= 55. {
                        top = top.max(roof[j]);
                        bottom = bottom.min(floor[j]);
                    }
                }
                let y = if (i + stage as usize) % 2 == 1 {
                    top + 66.
                } else {
                    bottom - 91.
                };
                vec2(x, y)
            })
            .collect();
        let guns = (0..stage.min(3))
            .map(|i| {
                let x = [700., 400., 900.][i as usize];
                Sentry {
                    p: vec2(x, height(&floor, x) - 14.),
                    cooldown: 1.9 + i as f32 * 0.63,
                }
            })
            .collect();
        Self {
            pilot: Pilot::new(START),
            floor,
            roof,
            pods,
            guns,
            shots: vec![],
            gravity: 122. + stage.min(12) as f32 * 6.,
            fuel: 1.,
            delay: 0.95,
        }
    }
    pub fn respawn(&mut self) {
        self.pilot = Pilot::new(START);
        self.shots.clear();
        self.delay = 1.;
        self.fuel = 1.;
    }
    fn gentle(&self) -> bool {
        self.pilot.v.y <= 110. && self.pilot.v.x.abs() < 92. && self.pilot.angle.cos().abs() < 0.45
    }
    fn clear_path(&self, a: Vec2, b: Vec2) -> bool {
        (1..20).all(|i| {
            let q = a.lerp(b, i as f32 / 20.);
            q.y > height(&self.roof, q.x) && q.y < height(&self.floor, q.x)
        })
    }
    pub fn step(&mut self, input: &Input, e: &mut Events) -> Outcome {
        if self.delay > 0. && !input.up && !input.left && !input.right {
            self.delay -= STEP;
            return Outcome::Play;
        }
        self.delay = 0.;
        if input.up || input.down {
            self.fuel = (self.fuel - STEP * 0.048).max(0.);
        }
        if self.fuel == 0. {
            return Outcome::Crash(self.pilot.p);
        }
        self.pilot.advance(input, e, self.gravity);
        let p = self.pilot.p;
        if !(16. ..=1184.).contains(&p.x) || p.y - 16. <= height(&self.roof, p.x) {
            return Outcome::Crash(p);
        }
        if p.y + 16. >= height(&self.floor, p.x) {
            if p.x >= 1016. && p.x <= 1168. && self.gentle() {
                if self.pods.is_empty() {
                    e.award(500 + (self.fuel * 500.) as u32, p);
                    return Outcome::Clear;
                }
                self.fuel = 1.;
                self.pilot.p.y = PAD - 16.;
                self.pilot.v = Vec2::ZERO;
            } else {
                return Outcome::Crash(p);
            }
        }
        self.pods.retain(|pos| {
            if pos.distance(p) < 40. {
                self.fuel = (self.fuel + 0.22).min(1.);
                e.award(300, *pos);
                false
            } else {
                true
            }
        });
        for i in (0..self.pilot.bolts.len()).rev() {
            let b = self.pilot.bolts[i].p;
            if let Some(j) = self.guns.iter().position(|g| g.p.distance(b) < 23.) {
                self.guns.swap_remove(j);
                self.pilot.bolts.swap_remove(i);
                e.award(200, b);
            } else if b.y > height(&self.floor, b.x) || b.y < height(&self.roof, b.x) {
                self.pilot.bolts.swap_remove(i);
            }
        }
        for i in 0..self.guns.len() {
            self.guns[i].cooldown -= STEP;
            let gun = self.guns[i].p;
            if self.guns[i].cooldown <= 0. && gun.distance(p) < 575. && self.clear_path(gun, p) {
                self.guns[i].cooldown = 2.55;
                let dir = (p - gun).normalize_or_zero();
                self.shots.push(Bolt {
                    p: gun + dir * 18.,
                    v: dir * 164.,
                    life: 3.8,
                });
                e.tones.push((240., 480., 0.12));
            }
            if gun.distance(p) < 31. {
                return Outcome::Crash(p);
            }
        }
        self.shots.retain_mut(|b| {
            b.p += b.v * STEP;
            b.life -= STEP;
            b.life > 0. && b.p.y < height(&self.floor, b.p.x) && b.p.y > height(&self.roof, b.p.x)
        });
        if self.pilot.grace <= 0. && self.shots.iter().any(|b| b.p.distance(p) < 18.) {
            return Outcome::Crash(p);
        }
        Outcome::Play
    }
    pub fn backdrop(&self, c: &mut Canvas, stage: u32) {
        let sky = [0xee745b, 0x965fd6, 0x168fab, 0xe05279][(stage as usize - 1) % 4];
        c.gradient(
            &rounded(0., 0., 1200., 800., 0.),
            84.,
            750.,
            &[(0., 0x281c48), (0.48, sky), (1., 0xffc268)],
        );
        for (r, alpha) in [(140., 26), (104., 45), (78., 220)] {
            c.dot(820., 351., r, 0xffce83, alpha);
        }
        let mut rng = fastrand::Rng::with_seed(stage as u64 * 17);
        for (y, col) in [(485., 0xa9495d), (550., 0x693459), (643., 0x412648)] {
            let mut line = vec![(0., 800.)];
            for i in 0..=40 {
                let x = i as f32 * 30.;
                let h = y - rng.f32() * 135.;
                line.push((x, h));
                line.push((x + 13., h + 6.));
            }
            line.push((1200., 800.));
            c.poly(&line, col);
        }
        for (wall, end, dir) in [(&self.floor, 800., 1.), (&self.roof, 0., -1.)] {
            let mut face = vec![(0., end)];
            for (i, &v) in wall.iter().enumerate() {
                face.push((100. * i as f32, v));
            }
            face.push((1200., end));
            c.poly(&face, 0x271831);
            for i in 0..12 {
                let a = face[i + 1];
                let b = face[i + 2];
                let mid = (
                    a.0 + 26. + rng.f32() * 55.,
                    (a.1 + b.1) * 0.5 + dir * (42. + rng.f32() * 75.),
                );
                c.poly(&[a, b, mid], if i % 2 == 0 { 0x663046 } else { 0x502845 });
                c.poly(&[a, b, (mid.0, mid.1 - dir * 27.)], 0x874055);
                c.line(&[a, b], 4., 0xff9765, 255);
                c.line(
                    &[(a.0, a.1 + dir * 3.), mid, (mid.0 + 18., mid.1 + dir * 45.)],
                    2.,
                    0xfc6535,
                    165,
                );
            }
        }
        c.fill(&rounded(1000., PAD, 184., 33., 6.), 0x232543, 255);
        for i in 0..10 {
            let x = 1009. + 17. * i as f32;
            c.poly(
                &[
                    (x, PAD + 8.),
                    (x + 10., PAD + 8.),
                    (x + 4., PAD + 25.),
                    (x - 6., PAD + 25.),
                ],
                0xffca57,
            );
        }
        c.gradient(
            &rounded(0., 715., 1200., 35., 0.),
            715.,
            750.,
            &[(0., 0xffec77), (0.2, 0xff732d), (1., 0xac1937)],
        );
    }
    pub fn draw(&self, s: &mut Scene, t: f32, dead: bool) {
        for i in 0..63 {
            let x = (i * 167 % 1200) as f32;
            let y = 715. + 3. * (t * 3. + i as f32).sin();
            streak(
                s,
                vec2(x - 9., y),
                vec2(x + 15., y),
                6.,
                55.,
                color(0xffd65b, 1.),
            );
            let f = (i as f32 * 0.617 + t * 0.31).fract();
            disk(
                s,
                vec2(x + 9. * (f * 5.).sin(), 716. - 86. * f),
                2. * (1. - f),
                58.,
                0xffb23e,
            );
        }
        let pad = if self.pods.is_empty() {
            0x61ffba
        } else {
            0xffb54a
        };
        streak(
            s,
            vec2(1000., PAD),
            vec2(1184., PAD),
            6.,
            77.,
            color(pad, 1.),
        );
        if self.pods.is_empty() {
            for i in 0..3 {
                let y = 525. + (t * 44. + i as f32 * 20.) % 60.;
                for side in [-1., 1.] {
                    streak(
                        s,
                        vec2(1092. + side * 17., y - 8.),
                        vec2(1092., y),
                        4.,
                        80.,
                        color(pad, 0.9),
                    );
                }
            }
        }
        for &p in &self.pods {
            pod(s, p, t, 1.);
        }
        for g in &self.guns {
            let aim = (self.pilot.p - g.p).normalize_or_zero();
            disk(s, g.p, 20., 87., 0x2c193b);
            disk(s, g.p, 15., 88., 0xc82650);
            streak(s, g.p, g.p + aim * 26., 12., 89., color(0x2b193a, 1.));
            disk(
                s,
                g.p,
                8.,
                90.,
                if g.cooldown < 0.45 {
                    0xfff1a0
                } else {
                    0xff5975
                },
            );
        }
        for b in &self.shots {
            b.draw(s, true);
        }
        let p = self.pilot.p;
        if !dead {
            let col = if self.fuel < 0.2 { 0xff4661 } else { 0x57f9df };
            let bar = vec2(
                p.x.clamp(24., 1176.) - 21.,
                if p.y < 130. { p.y + 33. } else { p.y - 32. },
            );
            streak(s, bar, bar + vec2(42., 0.), 7., 112., color(0x271831, 1.));
            streak(
                s,
                bar,
                bar + vec2(self.fuel * 42., 0.),
                4.,
                113.,
                color(col, 1.),
            );
            if p.x >= 1000. && p.y > 440. {
                for side in [-1., 1.] {
                    disk(
                        s,
                        p + vec2(24. * side, 0.),
                        4.,
                        116.,
                        if self.gentle() { 0x66ffd9 } else { 0xff3963 },
                    );
                }
            }
        }
        self.pilot.draw(s, t, true, dead);
    }
}

fn pod(s: &mut Scene, p: Vec2, t: f32, k: f32) {
    let p = p + vec2(0., 4. * (t * 3. + p.x).sin());
    let at = |x, y| p + vec2(x, y) * k;
    for (r, z, c) in [
        (19., 74., 0x143449),
        (16., 75., 0x64ffe6),
        (13., 76., 0x159e98),
        (10., 77., 0x87ffb0),
    ] {
        disk(s, p, r * k, z, c);
    }
    for side in [-1., 1.] {
        let eye = at(side * 4., -1.);
        if (p.x + t * 2.2).cos() > 0.985 {
            streak(
                s,
                eye - Vec2::X * 2. * k,
                eye + Vec2::X * 2. * k,
                k,
                79.,
                color(0x12364e, 1.),
            );
        } else {
            disk(s, eye, 2. * k, 79., 0x12364e);
        }
        disk(s, at(side * 7., 2.5), 1.7 * k, 79., 0xff9876);
        let antenna = at(side * (7. + 1.4 * t.sin()), -18.);
        streak(
            s,
            at(side * 4., -10.),
            antenna,
            1.8 * k,
            78.,
            color(0x143449, 1.),
        );
        disk(s, antenna, 3. * k, 79., 0xb6fff0);
    }
    streak(
        s,
        at(-3., 4.),
        at(3., 4.),
        1.6 * k,
        80.,
        color(0x14535b, 1.),
    );
    streak(
        s,
        at(-12., 15.),
        at(12., 15.),
        6. * k,
        81.,
        color(0x12364e, 1.),
    );
}
pub fn attract(s: &mut Scene, x: f32, t: f32) {
    ship(
        s,
        vec2(x - 28., 351. + 7. * t.sin()),
        -1.31,
        t,
        true,
        true,
        1.62,
    );
    pod(s, vec2(x + 43., 409.), t, 1.14);
}

// Fly the preview with the same tilt, thrust and brake controls as a player.
#[cfg(not(target_arch = "wasm32"))]
impl Ferry {
    pub fn demo(&self) -> Input {
        let p = self.pilot.p;
        let v = self.pilot.v;
        let goal = self
            .pods
            .first()
            .copied()
            .unwrap_or_else(|| vec2(1092., if p.x < 1030. { 355. } else { 590. }));
        let aim_x = ((goal.x - p.x) * 2.1).clamp(-165., 165.);
        let aim_y = ((goal.y - p.y) * 2.5).clamp(-92., 100.);
        let steer = aim_x - v.x;
        Input {
            left: steer < -22.,
            right: steer > 22.,
            up: v.y > aim_y,
            down: v.x.abs() > aim_x.abs() + 38. || p.x > 1050.,
            fire: true,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pods_restore_fuel_and_only_a_safe_landing_clears() {
        let mut f = Ferry::new(1);
        let mut e = Events::default();
        let input = Input::default();
        f.delay = 0.;
        f.fuel = 0.35;
        for p in f.pods.clone() {
            f.pilot.p = p;
            assert!(matches!(f.step(&input, &mut e), Outcome::Play));
        }
        assert!(f.fuel > 0.99 && f.pods.is_empty());
        assert_eq!(e.points, 900);
        f.pilot.p = vec2(1092., PAD - 16.1);
        f.pilot.v = vec2(0., 180.);
        assert!(matches!(f.step(&input, &mut e), Outcome::Crash(_)));
        f.respawn();
        f.delay = 0.;
        f.pilot.p = vec2(1092., PAD - 16.1);
        f.pilot.v = vec2(0., 42.);
        assert!(matches!(f.step(&input, &mut e), Outcome::Clear));
    }
    #[test]
    fn gravity_thrust_brakes_and_sentries() {
        let mut f = Ferry::new(3);
        let mut e = Events::default();
        f.delay = 0.;
        let mut input = Input::default();
        for _ in 0..30 {
            f.step(&input, &mut e);
        }
        assert!(f.pilot.v.y > 20.);
        input.up = true;
        input.right = true;
        for _ in 0..60 {
            f.step(&input, &mut e);
        }
        assert!(f.pilot.v.x > 0. && f.pilot.v.y < 0.);
        let speed = f.pilot.v.length();
        input = Input {
            down: true,
            ..Default::default()
        };
        for _ in 0..30 {
            f.step(&input, &mut e);
        }
        assert!(f.pilot.v.length() < speed * 0.6);
        f.pilot = Pilot::new(f.guns[0].p - Vec2::Y * 100.);
        input = Input {
            fire: true,
            ..Default::default()
        };
        for _ in 0..26 {
            f.step(&input, &mut e);
        }
        assert_eq!(f.guns.len(), 2);
        f.fuel = 0.;
        assert!(matches!(f.step(&input, &mut e), Outcome::Crash(_)));
    }
    #[test]
    fn safe_launch_and_accessible_pods_on_each_route() {
        for stage in 1..=99 {
            let f = Ferry::new(stage);
            for &p in &f.pods {
                assert!(p.y > height(&f.roof, p.x) + 36. && p.y < height(&f.floor, p.x) - 36.);
                assert!(f.guns.iter().all(|gun| gun.p.distance(p) > 40.));
            }
            for x in 0..1200 {
                assert!(height(&f.roof, x as f32) < START.y - 16.);
                assert!(height(&f.floor, x as f32) > START.y + 16.);
            }
        }
    }
}
