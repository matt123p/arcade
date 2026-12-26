//! Secondary shots. Switch locations and wire heights are shared with the cabinet.
use super::*;
use toys::Transit;

#[derive(Clone, Copy)]
pub enum Shot {
    Ramp {
        mouth: Vec2,
        crown: Vec2,
        exit: Vec2,
    },
    Captive(Vec2),
    Cup(Vec2),
}
use Shot::*;

impl Shot {
    pub fn mouth(self) -> Vec2 {
        match self {
            Ramp { mouth, .. } | Captive(mouth) | Cup(mouth) => mouth,
        }
    }
    // Two cubic segments with a horizontal tangent at the crown and
    // vertical tangents at the entry and inlane drop.
    pub fn wire(self, u: f32) -> (Vec2, f32) {
        let Ramp { mouth, crown, exit } = self else {
            unreachable!()
        };
        let across = Vec2::X * (exit.x - mouth.x).signum() * 99.;
        let (a, b, c, d, t) = if u < 0.5 {
            (mouth, mouth - Vec2::Y * 134., crown - across, crown, u * 2.)
        } else {
            (
                crown,
                crown + across,
                exit - Vec2::Y * 212.,
                exit,
                u * 2. - 1.,
            )
        };
        let v = 1. - t;
        let p = a * v * v * v + 3. * b * v * v * t + 3. * c * v * t * t + d * t * t * t;
        (p, 4. + 46. * (u * 5.).min(1.) * ((1. - u) * 2.).min(1.))
    }
}

pub const SHOTS: [(&str, Shot); 10] = [
    (
        "Pit ramp",
        Ramp {
            mouth: vec2(303., 410.),
            crown: vec2(159., 84.),
            exit: vec2(INLANE, 520.),
        },
    ),
    ("Diving bell", Cup(vec2(225., 392.))),
    ("Cannon", Captive(vec2(102., 420.))),
    (
        "Vine ramp",
        Ramp {
            mouth: vec2(108., 451.),
            crown: vec2(284., 230.),
            exit: vec2(378., 518.),
        },
    ),
    ("Ice hammer", Captive(vec2(200., 268.))),
    (
        "Orbit ramp",
        Ramp {
            mouth: vec2(200., 331.),
            crown: vec2(114., 99.),
            exit: vec2(22., 518.),
        },
    ),
    ("Cauldron", Cup(vec2(319., 338.))),
    ("Piston", Captive(vec2(319., 445.))),
    (
        "Dune ramp",
        Ramp {
            mouth: vec2(324., 413.),
            crown: vec2(183., 181.),
            exit: vec2(22., 516.),
        },
    ),
    (
        "Bell ramp",
        Ramp {
            mouth: vec2(111., 329.),
            crown: vec2(234., 75.),
            exit: vec2(378., 518.),
        },
    ),
];

pub fn spinner(id: usize) -> Vec2 {
    match id {
        8 => vec2(25., 317.),
        0 | 4 | 6 => vec2(25., 281.),
        1 | 2 | 5 | 7 => vec2(375., 208.),
        _ => vec2(25., 178.),
    }
}
#[derive(Default)]
pub struct Switches {
    pub bank: u8,
    pub hurry: f32,
    pub flash: f32,
    pub collected: f32,
    pub turns: f32,
    rpm: f32,
    pub spins: u32,
    pub made: u32,
    pub distance: f32,
    speed: f32,
}
impl Game {
    pub fn target_bank(&self) -> Rail {
        let (x, y, u, v) = TABLES[self.id].banks[0];
        Rail::new(vec2(x as f32, y as f32), vec2(u as f32, v as f32), 5.)
    }
    fn light_shot(&mut self) {
        self.switches.hurry = 15.;
        self.switches.bank = 0;
        self.switches.spins = 0;
        self.sounds.push(Sweep(380., 1690., 0.32));
    }
    fn collect_shot(&mut self) {
        self.switches.made += 1;
        if self.special() == Special::Multiball && self.switches.made.is_multiple_of(2) {
            self.toys.request_split = true;
        }
        self.switches.flash = 1.2;
        if self.switches.hurry > 0. {
            self.score += 15000;
            self.switches.collected = 1.2;
            self.switches.hurry = 0.;
            self.sounds
                .extend([Sweep(560., 2240., 0.42), Strike(1320.)]);
        } else {
            self.award(750);
            self.sounds.push(Strike(840.));
        }
    }
    pub(super) fn tick_switches(&mut self, dt: f32) {
        let m = &mut self.switches;
        m.hurry = (m.hurry - DT).max(0.);
        m.flash = (m.flash - DT).max(0.);
        m.collected = (m.collected - DT).max(0.);
        let prev = m.turns.floor();
        m.turns += m.rpm * dt / 60.;
        m.rpm = (m.rpm - 330. * dt).max(0.);
        if m.turns.floor() > prev {
            self.score += 100;
            self.sounds
                .push(Mechanical(Mechanism::Tick, spinner(self.id).x, 0.75));
            if m.hurry == 0. {
                m.spins += 1;
                if m.spins == 12 {
                    self.light_shot();
                }
            }
        }
        let m = &mut self.switches;
        if m.distance > 0. || m.speed > 0. {
            m.speed -= 1020. * dt;
            m.distance += m.speed * dt;
            if m.distance >= 54. {
                m.distance = 54.;
                m.speed *= -0.32;
                self.collect_shot();
            } else if m.distance <= 0. {
                m.distance = 0.;
                m.speed = 0.;
            }
        }
    }
    pub(super) fn switches(&mut self, ball: &mut Ball) {
        if !ball.gate {
            return;
        }
        let spin = spinner(self.id);
        if (ball.p.x - spin.x).abs() < 21. && (ball.trail[0].y < spin.y) != (ball.p.y < spin.y) {
            self.switches.rpm = (self.switches.rpm + ball.v.y.abs() * 0.66).min(985.);
            ball.v.y *= 0.96;
        }
        let bank = self.target_bank();
        let q = bank.closest(ball.p);
        let dir = bank.b - bank.a;
        let t = (q - bank.a).dot(dir) / dir.length_squared();
        if (0.03..0.97).contains(&t)
            && self.switches.hurry == 0.
            && ball.p.distance(q) <= 15.
            && (ball.p - q).dot(ball.v) < -600.
        {
            let bit = 1 << ((t * 3.) as usize);
            if self.switches.bank & bit == 0 {
                self.switches.bank |= bit;
                self.award(400);
                self.sounds.push(Mechanical(Mechanism::Reel, q.x, 1.));
                if self.switches.bank == 7 {
                    self.light_shot();
                }
            }
        }
        let shot = SHOTS[self.id].1;
        let p = shot.mouth();
        match shot {
            Captive(_) => {
                for sign in [-1., 1.] {
                    let a = p + Vec2::X * sign * 15.;
                    ball.collide(
                        Rail::new(a, a - Vec2::Y * 68., 3.).with_bounce(0.82),
                        Vec2::ZERO,
                        0.,
                    );
                }
                ball.collide(
                    Rail::new(p - vec2(15., 68.), p + vec2(15., -68.), 4.).with_bounce(0.83),
                    Vec2::ZERO,
                    0.,
                );
                let impact = ball.collide(Rail::new(p, p, 10.).with_bounce(0.56), Vec2::ZERO, 0.);
                if impact > 0. && self.switches.distance == 0. {
                    self.switches.speed = impact * 0.78;
                    self.sounds.push(Mechanical(Mechanism::Tick, p.x, 1.));
                }
            }
            Ramp { .. }
                if ball.cooldown <= 0.
                    && (ball.p.x - p.x).abs() < 22.
                    && ball.trail[0].y >= p.y
                    && ball.p.y < p.y =>
            {
                ball.transit = Some(Transit::Wire(0.));
                self.sounds.push(Sweep(185., 860., 0.4));
            }
            Cup(_) if ball.cooldown <= 0. && ball.v.y < 0. && ball.p.distance(p) < 19. => {
                ball.omega = Vec3::ZERO;
                ball.transit = Some(Transit::Saucer(0.));
                ball.p = p;
                self.collect_shot();
            }
            _ => {}
        }
    }
    pub(super) fn ride(&mut self, ball: &mut Ball, ride: Transit) {
        match ride {
            Transit::Wire(u) => {
                // Negative velocity climbs the wire. Weak shots roll back
                // before the crest and strong ones accelerate into the inlane.
                ball.v.y += DT
                    * if u < 0.2 {
                        810.
                    } else if u < 0.5 {
                        0.
                    } else {
                        -660.
                    };
                // The transfer kicker takes over once the ball clears the incline.
                if u >= 0.2 {
                    ball.v.y = ball.v.y.min(-275.);
                }
                let u = (u - ball.v.y * DT / 800.).clamp(0., 1.);
                ball.p = SHOTS[self.id].1.wire(u).0;
                if u == 0. {
                    ball.v.x *= 0.18;
                    ball.start_rolling();
                    ball.transit = None;
                    self.sounds.push(Sweep(240., 110., 0.13));
                } else if u >= 1. {
                    ball.v = vec2(0., (-ball.v.y * 0.42).clamp(270., 460.));
                    ball.start_rolling();
                    ball.transit = None;
                    self.collect_shot();
                } else {
                    ball.transit = Some(Transit::Wire(u));
                }
            }
            Transit::Saucer(t) if t < 0.42 => ball.transit = Some(Transit::Saucer(t + DT)),
            Transit::Saucer(_) => {
                ball.v = if self.special() == Special::UpperFlipper {
                    // Vary the feed across the upper bat to avoid a repeating cup shot.
                    vec2(-835., -270. + 132. * (self.time * 4.).sin())
                } else {
                    vec2(-242., 385.)
                };
                ball.transit = None;
                self.sounds.push(Mechanical(Mechanism::Reel, ball.p.x, 1.));
            }
        }
        ball.trail.fill(ball.p);
        ball.cooldown = 0.45;
        ball.anchor = ball.p;
        ball.idle = 0.;
    }
}
