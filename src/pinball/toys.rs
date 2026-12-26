//! Mechanical toys, switches and ball paths in playfield coordinates.
use super::*;
use std::f32::consts::TAU;

// Rubber star posts stay down until the other one is tagged.
pub fn posts(id: usize) -> [Vec2; 2] {
    let [(x, y), (u, v)] = [
        [(196., 236.), (315., 310.)],
        [(153., 195.), (72., 263.)],
        [(139., 289.), (286., 297.)],
        [(64., 123.), (334., 344.)],
        [(112., 323.), (288., 323.)],
        [(155., 110.), (245., 110.)],
        [(171., 214.), (229., 214.)],
        [(189., 109.), (207., 246.)],
        [(70., 222.), (338., 252.)],
        [(48., 311.), (352., 311.)],
    ][id];
    [vec2(x, y), vec2(u, v)]
}
#[derive(Default)]
pub struct Mechanisms {
    pub stars: u8,
    pub post_cooldown: f32,
    pub shatter: Option<Vec2>,
    pub mask: u8,
    pub petals: u8,
    pub pulse: f32,
    pub request_split: bool,
    pub released: bool,
}
#[derive(Clone, Copy)]
pub enum Transit {
    Wire(f32),
    Saucer(f32),
}
pub const VAULT: Vec2 = vec2(200., 348.);
pub const ARM_CENTER: Vec2 = vec2(200., 424.);
pub fn gates(special: Special) -> Vec<Rail> {
    let mut out = vec![];
    match special {
        Special::Vault => {
            for sign in [-1., 1.] {
                let x = VAULT.x + sign * 52.;
                out.push(Rail::new(vec2(x, 326.), vec2(x, 392.), 7.));
            }
            out.push(Rail::new(vec2(148., 326.), vec2(252., 326.), 7.));
            for sign in [-1., 1.] {
                out.push(Rail::new(
                    vec2(200. + sign * 42., 392.),
                    vec2(200. + sign * 7., 392.),
                    8.,
                ));
            }
        }
        Special::Ice => {
            for i in 0..4 {
                let p = vec2(
                    122. + i as f32 * 52.,
                    422. + if i == 0 || i == 3 { 29. } else { 0. },
                );
                out.push(Rail::new(p - Vec2::X * 15., p + Vec2::X * 15., 10.));
            }
        }
        _ => {}
    }
    out
}
pub const FLOWER_SPEED: f32 = 2.5;
pub fn petals(time: f32) -> [Rail; 3] {
    std::array::from_fn(|i| {
        let dir = Vec2::from_angle(time * FLOWER_SPEED + i as f32 * TAU / 3.);
        Rail::new(ARM_CENTER, ARM_CENTER + dir * 61., 7.)
    })
}
impl Mechanisms {
    pub fn tick(&mut self) {
        self.post_cooldown = (self.post_cooldown - DT).max(0.);
        self.pulse = (self.pulse - DT).max(0.);
    }
    pub fn visible_gate(&self, special: Special, i: usize) -> bool {
        let bit = match special {
            Special::Vault if i >= 3 => i - 3,
            Special::Ice => i,
            _ => return true,
        };
        self.mask & (1 << bit) == 0
    }
}
impl Game {
    pub(super) fn release_multiball(&mut self) {
        if !std::mem::take(&mut self.toys.request_split) || self.balls.is_empty() {
            return;
        }
        debug_assert_eq!(self.special(), Special::Multiball);
        if self.toys.released {
            self.score += 2000;
            return;
        }
        self.toys.released = true;
        // One release per paid ball. The two launch cups face away from each other.
        for (x, vx) in [(151., -740.), (249., 740.)] {
            let mut next = Ball::new(vec2(x, 68.), vec2(vx, -185.));
            next.slot = self.balls.len();
            self.balls.push(next);
        }
        self.sounds
            .extend([Sweep(220., 1440., 0.52), Sweep(1110., 495., 0.46)]);
    }
    pub(super) fn play_toys(&mut self, ball: &mut Ball) {
        if !ball.gate {
            return;
        }
        if self.toys.post_cooldown <= 0. {
            for (i, p) in posts(self.id).into_iter().enumerate() {
                if self.toys.stars & (1 << i) == 0
                    && ball.collide(
                        Rail::new(p, p, 10.).rubber().with_bounce(0.92),
                        Vec2::ZERO,
                        450.,
                    ) > 0.
                {
                    self.toys.stars |= 1 << i;
                    self.award(350);
                    self.sounds.push(Strike(1040.));
                    if self.toys.stars == 3 {
                        self.toys.stars = 0;
                        self.toys.post_cooldown = 7.;
                        self.save = 7.;
                        self.sounds.push(Sweep(135., 1555., 0.33));
                    }
                }
            }
        }
        let special = self.special();
        if matches!(special, Special::Vault | Special::Ice) && (270. ..485.).contains(&ball.p.y) {
            for (i, r) in gates(special).into_iter().enumerate() {
                if !self.toys.visible_gate(special, i) {
                    continue;
                }
                if ball.collide(r.with_bounce(0.8), Vec2::ZERO, 0.) > 0.
                    && (special == Special::Ice || i >= 3)
                {
                    self.toys.shatter = Some(r.a.lerp(r.b, 0.5));
                    let bit = if special == Special::Vault { i - 3 } else { i };
                    self.toys.mask |= 1 << bit;
                    self.toys.pulse = 0.36;
                    self.award(600);
                    self.sounds.extend([Strike(344.), Sweep(950., 150., 0.13)]);
                    if special == Special::Ice && self.toys.mask == 15 {
                        self.score += 2000;
                    }
                }
            }
            if special == Special::Vault && self.toys.mask == 3 && ball.p.distance(VAULT) < 24. {
                self.toys.mask = 0;
                ball.p = vec2(200., 434.);
                ball.v = vec2(545., 388.);
                ball.omega = Vec3::ZERO;
                ball.trail.fill(ball.p);
                self.award(2500);
                self.sounds.push(Sweep(190., 1480., 0.31));
            }
        }
        if special == Special::Flower {
            for arm in petals(self.time) {
                let vel = (arm.closest(ball.p) - ARM_CENTER).perp() * FLOWER_SPEED;
                if ball.collide(arm.with_bounce(0.95), vel, 355.) > 0. && self.toys.pulse <= 0. {
                    self.toys.pulse = 0.42;
                    self.toys.petals += 1;
                    if self.toys.petals == 2 {
                        self.score += 2000;
                        self.toys.petals = 0;
                    }
                    self.award(350);
                    self.sounds.push(Strike(740.));
                }
            }
        }
    }
}
