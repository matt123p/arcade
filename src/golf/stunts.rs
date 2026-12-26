// Each hole has a centrepiece. The last greens combine it with a second
// timing challenge. Geometry and collision use the same metres and clock.
use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stunt {
    Tunnel,
    Mill,
    Cottage,
    Rabbit,
    Duck,
    Penguin,
    Jump,
    Loop,
}
use Stunt::*;
const LINEUP: [[Stunt; 9]; 10] = [
    [
        Mill, Rabbit, Cottage, Jump, Loop, Tunnel, Mill, Cottage, Loop,
    ],
    [Duck, Jump, Cottage, Duck, Mill, Loop, Jump, Tunnel, Mill],
    [
        Jump, Rabbit, Loop, Cottage, Jump, Mill, Tunnel, Rabbit, Jump,
    ],
    [
        Penguin, Cottage, Jump, Penguin, Loop, Mill, Tunnel, Jump, Loop,
    ],
    [Mill, Loop, Duck, Tunnel, Jump, Cottage, Loop, Jump, Mill],
    [Loop, Jump, Rabbit, Tunnel, Mill, Jump, Cottage, Jump, Loop],
    [
        Tunnel, Mill, Rabbit, Jump, Cottage, Loop, Mill, Loop, Cottage,
    ],
    [Duck, Mill, Jump, Loop, Tunnel, Mill, Cottage, Jump, Mill],
    [Jump, Cottage, Loop, Rabbit, Mill, Jump, Tunnel, Mill, Loop],
    [Loop, Mill, Duck, Cottage, Jump, Tunnel, Rabbit, Mill, Loop],
];
pub const HALF: f32 = 0.46;
pub const FRONT: f32 = 0.82;
pub const SPAN: f32 = 1.18;
pub const HUB: f32 = 1.59;
pub const RADIUS: f32 = 0.78;
pub const LIP: f32 = 0.52;
pub const RUN: f32 = 1.28;

#[derive(Clone, Copy, Debug)]
pub struct Feature {
    pub kind: Stunt,
    pub p: Vec2,
    pub rate: f32,
}
impl Feature {
    pub fn layout(course: usize, n: usize) -> Self {
        let kind = LINEUP[course][n];
        let y = match kind {
            Loop | Jump => 4.,
            _ => 6.,
        };
        Self {
            kind,
            p: vec2(0., y),
            rate: 1.06 + n as f32 * 0.085 + course as f32 * 0.032,
        }
    }
    pub fn tip(self) -> &'static str {
        match self.kind {
            Tunnel => "Serpent tunnel   •   Send the ball into the glowing arch to switch lanes.",
            Mill => "Windmill   •   Time the sails. Sand slows shots around the tower.",
            Cottage => "Through the cottage   •   Line up with the arch for a shortcut.",
            Duck => "Duck crossing   •   Play through the gap as the ducks waddle past.",
            Penguin => "Penguin patrol   •   Wait for a gap between the sand traps.",
            Rabbit => "Bunny hop   •   Sneak a putt under a jumping rabbit.",
            Jump => "Jump the moat   •   Carry the water. A shorter landing stops in the sand.",
            Loop => "Loop the loop   •   Hit hard. Aim left or right of centre to steer the exit.",
        }
    }
    pub fn bend(self, u: f32) -> Vec2 {
        self.p + vec2(0.82 * (u * TAU * 0.5).cos(), 4. * u - 2.)
    }
    pub fn entry(self) -> Vec2 {
        match self.kind {
            Loop => self.track(0.).0,
            Tunnel => self.bend(0.),
            _ => self.p,
        }
    }
    pub fn animal(self) -> bool {
        matches!(self.kind, Duck | Rabbit | Penguin)
    }
    pub fn animal_pose(self, t: f32, i: usize) -> (Vec2, f32, f32) {
        let a = t * self.rate + i as f32 * 2.3;
        let h = if self.kind == Rabbit {
            0.68 * (a * 2.1).sin().max(0.)
        } else {
            0.035 * (a * 7.).sin().abs()
        };
        (
            self.p + vec2(a.sin() * 1.36, (i as f32 - 0.5) * 0.97),
            h,
            a.cos().signum(),
        )
    }
    pub fn blade(self, t: f32, i: usize) -> Vec2 {
        Vec2::from_angle(t * self.rate + FRAC_PI_2 * i as f32)
    }
    pub fn pier(self, side: f32) -> (Vec2, Vec2) {
        (
            self.p + Vec2::X * side * (SPAN + HALF) * 0.5,
            vec2((SPAN - HALF) * 0.5, FRONT),
        )
    }
    // The small lateral offset keeps the outgoing rail separate from the inlet.
    pub fn track(self, a: f32) -> (Vec2, f32) {
        (
            self.p + vec2(-0.4 * (a * 0.5).cos(), RADIUS * a.sin() + 0.78 * a / TAU),
            RADIUS * (1. - a.cos()),
        )
    }
}
#[derive(Clone, Copy, Default)]
pub struct Motion {
    pub height: f32,
    pub vertical: Option<f32>,
    // Angle around the rail and signed speed along it.
    pub rail: Option<(f32, f32)>,
    pub exit_angle: f32,
    pub tunnel: Option<(f32, f32)>,
}
impl Golf {
    pub(super) fn bounce(&mut self, n: Vec2, push: f32, surface: Vec2) {
        self.ball += n * push;
        let v = (self.velocity - surface).dot(n);
        if v < 0. {
            Self::impact(&mut self.velocity, &mut self.spin, n, surface, 0.79, 0.21);
            self.sound = Some((368., 115., 0.1));
        }
    }
    fn box_hit(&mut self, p: Vec2, half: Vec2) {
        let local = self.ball - p;
        let d = local - local.clamp(-half, half);
        let r = d.length();
        if r > 0. && r < R {
            self.bounce(d / r, R - r, Vec2::ZERO)
        }
    }
    pub(super) fn ride(&mut self, f: Feature, mut a: f32, mut speed: f32) {
        let tangent = vec2(RADIUS * a.cos() + 0.78 / TAU, RADIUS * a.sin());
        let length = (tangent.length_squared() + (0.2 * (a * 0.5).sin()).powi(2)).sqrt();
        speed -= STEP * (ROLLING_GRAVITY * tangent.y / length + 0.42 * speed.signum());
        // A shot balanced at the crown must eventually leave the rail.
        if speed.abs() < 0.04 && tangent.y.abs() < 0.06 {
            speed = if a > TAU * 0.5 { 0.12 } else { -0.12 };
        }
        a += STEP * speed / length;
        let (p, h) = f.track(a.clamp(0., TAU));
        self.ball = p;
        self.motion.height = h;
        self.velocity = Vec2::Y * speed;
        if a <= 0. || a >= TAU {
            self.velocity = if a <= 0. {
                -Vec2::Y * speed.abs().max(0.65)
            } else {
                let angle = self.motion.exit_angle;
                vec2(angle.sin(), angle.cos()) * speed.abs().max(3.)
            };
            self.motion = Motion::default();
            self.sound = Some(if a <= 0. {
                (415., 95., 0.21)
            } else {
                (410., 1040., 0.17)
            });
        } else {
            self.motion.rail = Some((a, speed))
        }
        self.set_roll();
    }
    pub(super) fn through(&mut self, f: Feature, u: f32, mut speed: f32) {
        let slope = -0.82 * TAU * 0.5 * (u * TAU * 0.5).sin();
        let tangent = vec2(slope, 4.);
        let grade = self.hole.surface(f.bend(u)).1.dot(tangent.normalize());
        speed -= ROLLING_GRAVITY * grade * STEP;
        let (drag, _) = physics::CHUTE;
        speed -= speed.clamp(-drag * STEP, drag * STEP);
        let next = u + STEP * speed / tangent.length();
        self.ball = f.bend(next.clamp(0., 1.));
        self.velocity = tangent.normalize() * speed;
        if !(0.0..=1.0).contains(&next) {
            self.motion.tunnel = None;
            self.velocity = Vec2::Y * speed;
            self.sound = Some((450., 870., 0.14));
        } else {
            self.motion.tunnel = Some((next, speed))
        }
        self.set_roll();
    }
    pub(super) fn feature_hit(&mut self, f: Feature, old: Vec2) {
        let d = self.ball - f.p;
        match f.kind {
            Tunnel => {
                for (u, sign) in [(0., 1.), (1., -1.)] {
                    let end = f.bend(u);
                    if (old.y - end.y) * sign < 0.
                        && (self.ball.y - end.y) * sign >= 0.
                        && (self.ball.x - end.x).abs() < 0.37
                    {
                        let speed = sign * self.velocity.length().min(5.6);
                        self.motion = Motion::default();
                        self.motion.tunnel = Some((u, speed));
                        self.ball = end;
                        self.sound = Some((645., 215., 0.21));
                        return;
                    }
                }
                for side in [-1., 1.] {
                    let mut a = f.bend(0.) + Vec2::X * side * 0.55;
                    for i in 1..=16 {
                        let b = f.bend(i as f32 / 16.) + Vec2::X * side * 0.55;
                        let edge = b - a;
                        let delta = self.ball
                            - a
                            - edge
                                * ((self.ball - a).dot(edge) / edge.length_squared()).clamp(0., 1.);
                        if delta.length() < R + 0.07 {
                            self.bounce(
                                delta.normalize_or_zero(),
                                R + 0.07 - delta.length(),
                                Vec2::ZERO,
                            );
                        }
                        a = b;
                    }
                }
            }
            Mill | Cottage => {
                for side in [-1., 1.] {
                    let (p, half) = f.pier(side);
                    self.box_hit(p, half)
                }
                if f.kind == Mill {
                    let y = f.p.y - FRONT - 0.16;
                    let plane = self.ball.y - y;
                    if plane.abs() < R + 0.05 {
                        let point = vec2(self.ball.x - f.p.x, R + 0.03 - HUB);
                        for i in 0..4 {
                            let dir = f.blade(self.time, i);
                            let along = point.dot(dir);
                            if (0.44..1.64).contains(&along)
                                && point.dot(dir.perp()).abs() < 0.17 + R
                            {
                                let sign = if old.y < y { -1. } else { 1. };
                                let blade = Vec2::X * ((HUB - R) * f.rate);
                                self.bounce(Vec2::Y * sign, R + 0.05 - plane.abs(), blade);
                                break;
                            }
                        }
                    }
                }
            }
            Loop => {
                let entry = f.entry();
                if old.y < entry.y
                    && self.ball.y >= entry.y
                    && (self.ball.x - entry.x).abs() < 0.33
                    && self.velocity.y > 0.
                {
                    self.motion = Motion::default();
                    self.motion.rail = Some((0., self.velocity.y));
                    // Carry the entry lane through the guided part of the loop.
                    self.motion.exit_angle = (self.ball.x - entry.x) * 0.56;
                    self.ball = entry;
                    self.sound = Some((220., 760., 0.31));
                }
            }
            Jump => {
                if self.motion.vertical.is_some() {
                    return;
                }
                if d.x.abs() < 0.68
                    && (-RUN..0.).contains(&d.y)
                    && (self.motion.height > 0. || self.velocity.y > 0.)
                {
                    self.motion.height = LIP * (1. + d.y / RUN);
                    self.velocity.y -= ROLLING_GRAVITY * (LIP / RUN) * STEP;
                    self.set_roll();
                } else if d.y < -RUN {
                    self.motion.height = 0.;
                } else if self.motion.height > 0. {
                    // Resolve the speed along the ramp into a free-flight
                    // tangent without adding energy at the lip.
                    let tangent = vec2(RUN, LIP).normalize() * self.velocity.y;
                    self.motion.vertical = Some(tangent.y);
                    self.velocity.y = tangent.x;
                    self.sound = Some((270., 875., 0.15));
                }
            }
            _ => {
                for i in 0..2 {
                    let (p, h, _) = f.animal_pose(self.time, i);
                    if h > self.motion.height + R * 2. || self.motion.height > h + 0.62 {
                        continue;
                    }
                    let delta = self.ball - p;
                    let r = delta.length();
                    if r < 0.36 + R {
                        let speed = (p - f.animal_pose(self.time - STEP, i).0) / STEP;
                        self.bounce(
                            delta.try_normalize().unwrap_or(Vec2::Y),
                            0.36 + R - r,
                            speed,
                        )
                    }
                }
            }
        }
    }
}
