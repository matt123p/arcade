//! Mechanical toys, switches and ball paths in playfield coordinates.
use super::*;
use std::f32::consts::{PI, TAU};

pub const MISSIONS: [(&str, &str, &str); 10] = [
    (
        "Turbo crossover",
        "Race the flyover twice",
        "to start the convoy",
    ),
    (
        "Sunken reef",
        "Dive into both shells",
        "to release the pearls",
    ),
    (
        "Saloon raid",
        "Knock down both doors",
        "then shoot the vault",
    ),
    (
        "Firefly festival",
        "Spin the flower twice",
        "to light a drain shield",
    ),
    ("Avalanche", "Break the ice wall", "to unleash an avalanche"),
    (
        "Binary stars",
        "Warp through two portals",
        "to split the star",
    ),
    (
        "Hidden stairway",
        "Touch both rune keys",
        "then enter the castle",
    ),
    (
        "Overload",
        "Charge the coil twice",
        "to unleash a plasma storm",
    ),
    (
        "Genie’s treasure",
        "Collect three jewels",
        "to summon a drain shield",
    ),
    (
        "Midnight rush",
        "Strike the clock hands",
        "three times to split time",
    ),
];
// Rubber star posts stay down until the other one is tagged.
pub fn posts(id: usize) -> [Vec2; 2] {
    let [(x, y), (u, v)] = [
        [(196., 236.), (315., 310.)],
        [(153., 195.), (72., 279.)],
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
pub fn fire_table(id: usize) -> bool {
    matches!(id, 5 | 7)
}
#[derive(Default)]
pub struct Mechanisms {
    pub stars: u8,
    pub power: f32,
    pub shatter: Option<Vec2>,
    pub mask: u8,
    respawn: f32,
    pub charge: u8,
    pub opening: f32,
    pub shield: f32,
    pub pulse: f32,
    pub angle: f32,
    pub request_split: bool,
    pub released: bool,
    pub activations: u32,
    pub hits: u32,
}
#[derive(Clone, Copy)]
pub enum Transit {
    Route { entry: usize, progress: f32 },
    Wire(f32),
    Saucer(f32),
}
#[derive(Clone, Copy)]
pub struct Route {
    pub start: Vec2,
    pub bend: Vec2,
    pub end: Vec2,
    exit: Vec2,
    duration: f32,
}
impl Route {
    pub fn point(self, u: f32) -> Vec2 {
        self.start
            .lerp(self.bend, u)
            .lerp(self.bend.lerp(self.end, u), u)
    }
}
pub fn routes(id: usize) -> &'static [Route] {
    match id {
        0 => {
            const {
                &[Route {
                    start: vec2(96., 413.),
                    bend: vec2(105., 242.),
                    end: vec2(326., 99.),
                    exit: vec2(-700., -485.),
                    duration: 0.52,
                }]
            }
        }
        1 => {
            const {
                &[
                    Route {
                        start: vec2(110., 438.),
                        bend: vec2(36., 205.),
                        end: vec2(290., 103.),
                        exit: vec2(-628., -429.),
                        duration: 0.62,
                    },
                    Route {
                        start: vec2(296., 473.),
                        bend: vec2(230., 324.),
                        end: vec2(51., 205.),
                        exit: vec2(721., -424.),
                        duration: 0.58,
                    },
                ]
            }
        }
        6 => {
            const {
                &[Route {
                    start: vec2(200., 377.),
                    bend: vec2(258., 211.),
                    end: vec2(201., 56.),
                    exit: vec2(-830., -156.),
                    duration: 0.7,
                }]
            }
        }
        7 => {
            const {
                &[Route {
                    start: vec2(200., 353.),
                    bend: vec2(200., 353.),
                    end: vec2(200., 353.),
                    exit: vec2(200., -1200.),
                    duration: 0.36,
                }]
            }
        }
        _ => &[],
    }
}
pub fn keys(id: usize, time: f32) -> [Vec2; 3] {
    match id {
        6 => [vec2(80., 399.), vec2(323., 221.), Vec2::ZERO],
        8 => std::array::from_fn(|i| {
            vec2(
                125. + 75. * i as f32,
                423. + 39. * (time * 2. + i as f32 * 2.).sin(),
            )
        }),
        _ => [Vec2::ZERO; 3],
    }
}
pub const VAULT: Vec2 = vec2(200., 348.);
pub const ARM_CENTER: Vec2 = vec2(200., 424.);
pub fn gates(id: usize, open: f32) -> Vec<Rail> {
    let mut out = vec![];
    match id {
        2 | 6 => {
            let y = if id == 2 { 348. } else { 377. };
            for sign in [-1., 1.] {
                let x = 200. + sign * 52.;
                out.push(Rail::new(vec2(x, y - 22.), vec2(x, y + 44.), 7.));
            }
            out.push(Rail::new(vec2(148., y - 22.), vec2(252., y - 22.), 7.));
            for sign in [-1., 1.] {
                let hinge = vec2(200. + sign * 49., y + 44.);
                let angle = open * 1.48;
                out.push(Rail::new(
                    hinge + vec2(-sign * 7. * angle.cos(), -7. * angle.sin()),
                    hinge + vec2(-sign * 42. * angle.cos(), -42. * angle.sin()),
                    8.,
                ));
            }
        }
        4 => {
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
impl Mechanisms {
    pub fn reset_ball(&mut self) {
        self.stars = 0;
        self.power = 0.;
        self.shatter = None;
        self.released = false;
        self.charge = 0;
        self.mask = 0;
        self.respawn = 0.;
        self.opening = 0.;
        self.shield = 0.;
        self.pulse = 0.;
    }
    pub fn tick(&mut self, id: usize, time: f32) {
        self.power = (self.power - DT).max(0.);
        self.pulse = (self.pulse - DT).max(0.);
        self.shield = (self.shield - DT).max(0.);
        if self.respawn > 0. {
            self.respawn -= DT;
            if self.respawn <= 0. {
                self.mask = 0;
            }
        }
        self.opening =
            (self.opening + if self.mask == 3 { DT * 4. } else { -DT * 3. }).clamp(0., 1.);
        self.angle = match id {
            3 => time * 2.5,
            5 => time * 1.8,
            9 => time * 1.2,
            _ => 0.,
        };
    }
    pub fn collect(&mut self, goal: u8) {
        self.charge += 1;
        self.hits += 1;
        self.pulse = 0.42;
        if self.charge >= goal {
            self.charge = 0;
            self.request_split = true;
        }
    }
    pub fn rotor(&self, id: usize, i: usize) -> Rail {
        let (angle, start, len, radius) = match id {
            3 => (self.angle + i as f32 * TAU / 3., 0., 61., 7.),
            5 => (self.angle + i as f32 * PI, 86., 86., 13.),
            _ => {
                if i == 0 {
                    (self.angle, 0., 75., 5.)
                } else {
                    (-self.angle * 0.6, 0., 44., 8.)
                }
            }
        };
        let dir = Vec2::from_angle(angle);
        Rail::new(ARM_CENTER + dir * start, ARM_CENTER + dir * len, radius)
    }
    pub fn rotors(&self, id: usize) -> usize {
        match id {
            3 => 3,
            5 | 9 => 2,
            _ => 0,
        }
    }
    pub fn visible_gate(&self, id: usize, i: usize) -> bool {
        let bit = match id {
            2 if (3..5).contains(&i) => i - 3,
            4 if i < 4 => i,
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
        self.toys.activations += 1;
        if matches!(self.id, 3 | 8) {
            self.toys.shield = 9.;
        }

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
    pub(super) fn transport(&mut self, ball: &mut Ball) -> bool {
        let Some(tr) = ball.transit else {
            return false;
        };
        let Transit::Route {
            entry,
            mut progress,
        } = tr
        else {
            self.ride(ball, tr);
            return true;
        };
        let path = routes(self.id)[entry];
        progress += DT / path.duration;
        ball.p = path.point(progress.min(1.));
        ball.trail.fill(ball.p);
        if progress >= 1. {
            ball.transit = None;
            ball.cooldown = 2.5;
            ball.v = path.exit + Vec2::X * 125. * (self.time * 4.).sin();
            ball.anchor = ball.p;
            ball.idle = 0.;
            self.sounds.push(Sweep(285., 970., 0.15));
        } else {
            ball.transit = Some(Transit::Route { entry, progress });
        }
        true
    }
    pub(super) fn play_toys(&mut self, ball: &mut Ball) {
        if !ball.gate {
            return;
        }
        if self.toys.power <= 0. {
            for (i, p) in posts(self.id).into_iter().enumerate() {
                if self.toys.stars & (1 << i) == 0
                    && collide(
                        &mut ball.p,
                        &mut ball.v,
                        Rail::new(p, p, 10.),
                        Vec2::ZERO,
                        0.92,
                        450.,
                    ) > 0.
                {
                    self.toys.stars |= 1 << i;
                    self.award(350);
                    self.sounds.push(Strike(1040.));
                    if self.toys.stars == 3 {
                        self.toys.stars = 0;
                        self.toys.power = 7.;
                        if !fire_table(self.id) {
                            self.save = 7.;
                        }
                        self.sounds.push(Sweep(135., 1555., 0.33));
                    }
                }
            }
        }
        if self.toys.shield > 0.
            && ball.p.y > 698.
            && ball.p.y < 720.
            && ball.v.y > 0.
            && (147. ..253.).contains(&ball.p.x)
        {
            ball.v = vec2(if ball.p.x < 200. { -165. } else { 165. }, -1290.);
            self.toys.shield = 0.;
            self.sounds.push(Sweep(180., 1700., 0.35));
        }
        if self.id == 6 || self.id == 8 {
            let count = if self.id == 6 { 2 } else { 3 };
            for (i, p) in keys(self.id, self.time).into_iter().take(count).enumerate() {
                let bit = 1 << i;
                if self.toys.mask & bit == 0 && ball.p.distance(p) < 23. {
                    self.toys.mask |= bit;
                    self.award(450);
                    self.toys.hits += 1;
                    self.sounds.push(Sweep(595., 1250., 0.17));
                    if self.toys.mask == 7 {
                        self.toys.request_split = true;
                        self.toys.respawn = 1.5;
                        break;
                    }
                }
            }
        }
        if matches!(self.id, 2 | 4 | 6) && (270. ..485.).contains(&ball.p.y) {
            for (i, r) in gates(self.id, self.toys.opening).into_iter().enumerate() {
                if !self.toys.visible_gate(self.id, i) {
                    continue;
                }
                if collide(&mut ball.p, &mut ball.v, r, Vec2::ZERO, 0.8, 0.) > 0.
                    && (self.id == 4 || (self.id == 2 && i >= 3))
                {
                    self.toys.shatter = Some(r.a.lerp(r.b, 0.5));
                    let bit = if self.id == 2 { i - 3 } else { i };
                    self.toys.mask |= 1 << bit;
                    self.toys.hits += 1;
                    self.toys.pulse = 0.36;
                    self.award(600);
                    self.sounds.extend([Strike(344.), Sweep(950., 150., 0.13)]);
                    if self.id == 4 && self.toys.mask == 15 {
                        self.toys.request_split = true;
                    }
                }
            }
            // Eject any second ball left inside a closing vault.
            let y = if self.id == 2 { VAULT.y } else { 377. };
            if matches!(self.id, 2 | 6)
                && self.toys.mask != 3
                && (ball.p.x - 200.).abs() < 38.
                && (y - 15. ..y + 41.).contains(&ball.p.y)
            {
                ball.p.y = y + 66.;
                ball.v = vec2(-345., 385.);
                ball.trail.fill(ball.p);
            }
            if self.id == 2 && self.toys.mask == 3 && ball.p.distance(VAULT) < 24. {
                self.toys.request_split = true;
                self.toys.mask = 0;
                self.toys.hits += 1;
                ball.p = vec2(200., 434.);
                ball.v = vec2(545., 388.);
                ball.trail.fill(ball.p);
                self.award(2500);
                self.sounds.push(Sweep(190., 1480., 0.31));
            }
        }
        for i in 0..self.toys.rotors(self.id) {
            let arm = self.toys.rotor(self.id, i);
            let speed = match self.id {
                3 => 2.5,
                5 => 1.8,
                _ if i == 1 => -0.72,
                _ => 1.2,
            };
            let vel = (arm.closest(ball.p) - ARM_CENTER).perp() * speed;
            if collide(&mut ball.p, &mut ball.v, arm, vel, 0.95, 355.) > 0. && self.toys.pulse <= 0.
            {
                if self.id == 5 {
                    self.toys.pulse = 0.32;
                } else {
                    self.toys.collect(if self.id == 3 { 2 } else { 3 });
                }
                self.award(350);
                self.sounds.push(Strike(740.));
            }
        }
        if ball.cooldown > 0. {
            return;
        }
        for (i, r) in routes(self.id).iter().enumerate() {
            if ball.p.distance(r.start) > 23. || (self.id == 6 && self.toys.opening < 0.9) {
                continue;
            }
            ball.transit = Some(Transit::Route {
                entry: i,
                progress: 0.,
            });
            self.sounds.push(Sweep(1000., 112., 0.36));
            self.award(875);
            match self.id {
                1 => {
                    self.toys.mask |= 1 << i;
                    self.toys.hits += 1;
                    if self.toys.mask == 3 {
                        self.toys.request_split = true;
                        self.toys.mask = 0;
                    }
                }
                6 => {
                    self.toys.request_split = true;
                    self.toys.mask = 0;
                    self.toys.hits += 1;
                }
                _ => self.toys.collect(2),
            }
            break;
        }
    }
}
