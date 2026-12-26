use glam::{Vec2, vec2};
#[cfg(test)]
#[path = "playtests.rs"]
mod tests;
pub const DT: f32 = 1. / 240.;
pub const R: f32 = 10.;
const START: Vec2 = vec2(421., 687.);
// Three flush rollover switches across the return orbit.
pub const LANES: [Vec2; 3] = [vec2(111., 52.), vec2(200., 52.), vec2(289., 52.)];
pub const PORTS: [Vec2; 2] = [vec2(55., 373.), vec2(345., 373.)];
pub struct Table {
    pub name: &'static str,
    pub hint: &'static str,
    pub ink: u32,
    pub neon: u32,
    pub gold: u32,
    pops: &'static [(i32, i32)],
    upper: &'static [(usize, i32)],
    banks: &'static [(i32, i32, i32, i32)],
}
macro_rules! table {
    ($name:literal,$hint:literal,$ink:literal,$a:literal,$b:literal,$p:expr,$f:expr,$w:expr) => {
        Table {
            name: $name,
            hint: $hint,
            ink: $ink,
            neon: $a,
            gold: $b,
            pops: &$p,
            upper: &$f,
            banks: &$w,
        }
    };
}
pub const TABLES: [Table; 10] = [
    table!(
        "Sunset Speedway",
        "Race the outer loop",
        0x421945,
        0xff4177,
        0xffcd54,
        [(97, 188), (202, 123), (302, 188)],
        [],
        [(51, 204, 51, 325), (349, 204, 349, 325)]
    ),
    table!(
        "Pearl Diver",
        "Upper left flipper",
        0x063c53,
        0x25eadc,
        0xff948d,
        [(85, 147), (228, 130), (308, 238), (177, 287)],
        [(0, 363)],
        [(347, 318, 274, 405)]
    ),
    table!(
        "High Noon",
        "Upper right flipper",
        0x562431,
        0xff9336,
        0xffed96,
        [(105, 137), (275, 151), (207, 246), (79, 326)],
        [(1, 375)],
        [(50, 216, 113, 239), (323, 258, 350, 213)]
    ),
    table!(
        "Lantern Grove",
        "Twin upper flippers",
        0x123c38,
        0x91ef74,
        0xff6565,
        [(144, 129), (277, 171), (186, 281)],
        [(0, 343), (1, 413)],
        [(52, 159, 96, 239), (348, 241, 307, 295)]
    ),
    table!(
        "Frost Peak",
        "Super elastic rails",
        0x183766,
        0x73edff,
        0xbe88ff,
        [(200, 109), (117, 215), (283, 215), (200, 332)],
        [],
        [
            (49, 133, 49, 334),
            (351, 133, 351, 334),
            (64, 380, 126, 434),
            (336, 380, 274, 434)
        ]
    ),
    table!(
        "Starfold",
        "Cross the twin portals",
        0x251359,
        0xb689ff,
        0x38f9fc,
        [(105, 173), (295, 173), (202, 260)],
        [],
        [(49, 220, 122, 294), (351, 220, 278, 294)]
    ),
    table!(
        "Spellbound",
        "Hits reverse gravity",
        0x421849,
        0xff60cb,
        0x8bffcc,
        [(88, 162), (203, 124), (312, 162), (130, 291), (270, 291)],
        [(1, 407)],
        [(47, 255, 47, 369)]
    ),
    table!(
        "Thunder Lab",
        "Ride the magnetic pulse",
        0x172c50,
        0x69aaff,
        0xffdf3e,
        [(111, 138), (281, 141), (96, 313), (304, 313)],
        [(0, 413)],
        [(54, 196, 133, 237), (346, 196, 267, 237)]
    ),
    table!(
        "Mirage",
        "Chase the drifting lights",
        0x502442,
        0xffb949,
        0x35e3da,
        [(107, 156), (264, 147), (173, 248), (292, 327)],
        [],
        [(51, 256, 51, 362), (51, 362, 128, 423)]
    ),
    table!(
        "Clockwork",
        "Hits slow the world",
        0x3d2637,
        0xffb84e,
        0xf47757,
        [(199, 119), (94, 229), (306, 229), (199, 338)],
        [(0, 398), (1, 398)],
        [(48, 138, 97, 113), (352, 138, 303, 113)]
    ),
];
#[derive(Clone, Copy)]
pub struct Rail {
    pub a: Vec2,
    pub b: Vec2,
    pub radius: f32,
    pub sling: bool,
    pub flash: f32,
}
impl Rail {
    fn new(a: Vec2, b: Vec2, radius: f32) -> Self {
        Self {
            a,
            b,
            radius,
            sling: false,
            flash: 0.,
        }
    }
    fn closest(self, p: Vec2) -> Vec2 {
        let e = self.b - self.a;
        self.a + e * ((p - self.a).dot(e) / e.length_squared().max(0.001)).clamp(0., 1.)
    }
}
// Each pair of rubber slings has its own angle and inlane width.
pub fn sling_points(id: usize, side: usize) -> [Vec2; 3] {
    let (x, y, tip) = match (id, side) {
        (0, 0) => (58., 444., 94.),
        (0, _) => (55., 453., 113.),
        (1, 0) | (3, 1) | (7, 0) => (43., 502., 127.),
        (2, 0) | (6, 0) => (62., 461., 121.),
        (4, _) => (49., 500., 136.),
        (5, _) => (69., 473., 115.),
        (8, _) => (45., 468., 100.),
        (9, _) => (63., 490., 126.),
        _ => (47., 484., 115.),
    };
    [vec2(x, y), vec2(44., 543.), vec2(tip, 591.)]
        .map(|p| if side == 0 { p } else { vec2(400. - p.x, p.y) })
}
pub struct Bat {
    pub side: usize,
    pub pivot: Vec2,
    pub length: f32,
    pub lift: f32,
    previous: f32,
}
impl Bat {
    pub fn rail(&self) -> Rail {
        let dir = 1. - 2. * self.side as f32;
        let angle = 0.48 - self.lift * 1.04;
        Rail::new(
            self.pivot,
            self.pivot + vec2(dir * angle.cos(), angle.sin()) * self.length,
            10.,
        )
    }
}
pub struct Pop {
    home: Vec2,
    velocity: Vec2,
    pub p: Vec2,
    pub flash: f32,
    pub lit: bool,
}
#[derive(PartialEq, Eq, Copy, Clone, Debug)]
pub enum Phase {
    Ready,
    Live,
    Saved,
    Drain,
    Over,
}
use super::sound::Mechanism;
pub enum Effect {
    Mechanical(Mechanism, f32, f32),
    Strike(f32),
    Sweep(f32, f32, f32),
}
use Effect::{Mechanical, Strike, Sweep};
#[path = "shots.rs"]
pub mod shots;
#[path = "toys.rs"]
pub mod toys;

pub struct Ball {
    pub p: Vec2,
    pub v: Vec2,
    pub gate: bool,
    pub trail: [Vec2; 16],
    pub transit: Option<toys::Transit>,
    pub cooldown: f32,
    pub slot: usize,
    anchor: Vec2,
    idle: f32,
}
impl Ball {
    fn new(p: Vec2, v: Vec2) -> Self {
        Self {
            p,
            v,
            slot: 0,
            gate: p != START,
            trail: [p; 16],
            anchor: p,
            idle: 0.,
            transit: None,
            cooldown: 0.,
        }
    }
    fn pairs(balls: &mut [Self]) {
        for i in 1..balls.len() {
            let (before, after) = balls.split_at_mut(i);
            let a = &mut after[0];
            for b in before {
                if a.transit.is_some() || b.transit.is_some() {
                    continue;
                }
                let d = a.p - b.p;
                let overlap = 2. * R - d.length();
                if overlap <= 0. {
                    continue;
                }
                let n = d.try_normalize().unwrap_or(Vec2::X);
                a.p += 0.5 * overlap * n;
                b.p -= 0.5 * overlap * n;
                let impulse = (b.v - a.v).dot(n).max(0.) * 0.96 * n;
                a.v += impulse;
                b.v -= impulse;
            }
        }
    }
}
pub struct Game {
    pub id: usize,
    pub rails: Vec<Rail>,
    pub bats: Vec<Bat>,
    pub pops: Vec<Pop>,
    pub phase: Phase,
    pub balls: Vec<Ball>,
    pub toys: toys::Mechanisms,
    pub switches: shots::Switches,
    pub held: [bool; 2],
    pub time: f32,
    pub ball: u32,
    pub score: u32,
    pub bonus: f32,
    pub rounds: u32,
    pub lane: usize,
    pub jackpot: f32,
    pub chain: u32,
    pub save: f32,
    pub magic: f32,
    pub sounds: Vec<Effect>,
    wait: f32,
    combo: f32,

    knock: f32,
}
impl Game {
    pub fn new(id: usize) -> Self {
        let t = &TABLES[id];
        let mut rails = vec![];
        let mut wall = |a, b| rails.push(Rail::new(a, b, 5.));
        wall(vec2(421., 705.), vec2(421., 705.) + Vec2::X);
        wall(vec2(440., 715.), vec2(440., 128.));
        wall(vec2(402., 735.), vec2(402., 130.));
        wall(vec2(0., 128.), vec2(0., 560.));
        wall(vec2(118., 10.), vec2(322., 10.));
        for side in [0, 1] {
            let arc = |i: i32| {
                let a = i as f32 * std::f32::consts::FRAC_PI_2 / 10.;
                vec2(
                    if side == 0 {
                        118. - 118. * a.cos()
                    } else {
                        322. + 118. * a.cos()
                    },
                    128. - 118. * a.sin(),
                )
            };
            for i in 0..10 {
                wall(arc(i), arc(i + 1));
            }
        }
        for &(x, y, u, v) in t.banks {
            wall(vec2(x as f32, y as f32), vec2(u as f32, v as f32));
        }
        let mut bats = vec![];
        for side in 0..2 {
            let at = |x: f32, y| vec2(if side == 0 { x } else { 400. - x }, y);
            rails.push(Rail::new(at(0., 560.), at(90., 644.), 7.));
            let [top, heel, tip] = sling_points(id, side);
            rails.push(Rail::new(top, heel, 6.));
            rails.push(Rail::new(heel, tip, 6.));
            let mut sling = Rail::new(top, tip, 7.);
            sling.sling = true;
            rails.push(sling);
            bats.push(Bat {
                side,
                pivot: at(90., 644.),
                length: 90.,
                lift: 0.,
                previous: 0.,
            });
        }
        for &(side, y) in t.upper {
            bats.push(Bat {
                side,
                pivot: vec2(if side == 0 { 9. } else { 391. }, y as f32),
                length: 79.,
                lift: 0.,
                previous: 0.,
            });
        }
        let pops = t
            .pops
            .iter()
            .map(|&(x, y)| {
                let p = vec2(x as f32, y as f32);
                Pop {
                    home: p,
                    velocity: Vec2::ZERO,
                    p,
                    flash: 0.,
                    lit: false,
                }
            })
            .collect();
        Self {
            id,
            rails,
            bats,
            pops,
            phase: Phase::Ready,
            balls: vec![Ball::new(START, Vec2::ZERO)],
            toys: Default::default(),
            switches: Default::default(),
            held: [false; 2],
            time: 0.,
            ball: 1,
            score: 0,
            bonus: 0.,
            rounds: 0,
            lane: id % 3,
            jackpot: 0.,
            chain: 0,
            save: 0.,
            magic: 0.,
            sounds: vec![],
            wait: 0.,
            combo: 0.,

            knock: 0.,
        }
    }
    pub fn power(&self) -> f32 {
        0.5 + 0.5 * (self.time * 4.).sin()
    }
    pub fn launch(&mut self) {
        if self.phase != Phase::Ready {
            return;
        }
        self.toys.reset_ball();
        self.switches = Default::default();
        self.serve();
        self.save = 4.;
    }
    fn serve(&mut self) {
        self.phase = Phase::Live;
        self.balls.clear();
        self.balls
            .push(Ball::new(START, vec2(0., -1270. - self.power() * 235.)));
        self.held = [false; 2];
        for bat in &mut self.bats {
            bat.lift = 0.
        }
        self.sounds.push(Mechanical(Mechanism::Launch, START.x, 1.));
    }
    fn award(&mut self, points: u32) {
        self.chain = (self.chain + 1).min(5);
        self.combo = 1.6;
        self.score += points * self.chain * if self.bonus > 0. { 3 } else { 1 };
    }
    fn hit(&mut self, i: usize, speed: f32) {
        self.pops[i].flash = 0.25;
        self.pops[i].lit = true;
        self.award(250);
        if toys::fire_table(self.id) && self.toys.power > 0. {
            self.sounds.push(Strike(460. + i as f32 * 112.));
        } else {
            self.sounds.push(Mechanical(
                Mechanism::Pop(i),
                self.pops[i].p.x,
                0.64 + 0.36 * (speed / 900.).min(1.),
            ));
        }
        if self.pops.iter().all(|b| b.lit) {
            for b in &mut self.pops {
                b.lit = false;
            }
            self.rounds += 1;

            self.bonus = 12.;
            self.score += 5000;
            self.sounds
                .extend([Sweep(285., 1450., 0.44), Sweep(430., 2180., 0.43)]);
        }
        if self.magic <= 0. {
            self.magic = match self.id {
                6 => 0.62,
                9 => 1.25,
                _ => 0.,
            };
        }
    }
    pub fn step(&mut self) {
        self.time += DT;
        if self.phase != Phase::Live {
            if matches!(self.phase, Phase::Saved | Phase::Drain) {
                self.wait -= DT;
                if self.wait <= 0. {
                    if self.phase == Phase::Saved {
                        self.serve();
                    } else if self.ball == 3 {
                        self.phase = Phase::Over;
                    } else {
                        self.ball += 1;
                        self.toys.reset_ball();
                        self.phase = Phase::Ready;
                        self.balls.push(Ball::new(START, Vec2::ZERO));
                    }
                }
            }
            return;
        }
        let dt = if self.id == 9 && self.magic > 0. {
            DT * 0.51
        } else {
            DT
        };
        self.jackpot -= DT;
        self.knock -= DT;
        self.save -= DT;
        self.combo -= DT;
        self.bonus -= DT;
        self.magic -= DT;
        if self.combo <= 0. {
            self.chain = 0;
        }
        self.toys.tick(self.id, self.time);
        self.tick_switches(dt);
        for r in &mut self.rails {
            r.flash -= DT;
        }
        for (i, pop) in self.pops.iter_mut().enumerate() {
            pop.flash -= DT;
            let old = pop.p;
            if self.id == 8 {
                pop.p.x = pop.home.x + 33. * (self.time * 1.7 + i as f32 * 2.).sin();
            }
            pop.velocity = (pop.p - old) / dt;
        }
        for b in &mut self.bats {
            b.previous = b.lift;
            let up = self.held[b.side];
            b.lift = (b.previous + if up { DT * 12. } else { -DT * 9. }).clamp(0., 1.);
            if b.previous == 0. && up && b.length >= 90. {
                self.sounds
                    .push(Mechanical(Mechanism::Flip(b.side), b.pivot.x, 1.));
            } else if b.previous > 0. && b.lift == 0. && b.length >= 90. {
                self.sounds
                    .push(Mechanical(Mechanism::Return(b.side), b.pivot.x, 1.));
            }
        }
        // Advance table hardware once per tick, regardless of how many
        // balls touch it. Keep the allocation across frames.
        let mut balls = std::mem::take(&mut self.balls);
        for ball in &mut balls {
            self.advance(ball, dt);
        }
        // Once a ball crosses the lip it is below the apron and cannot
        // knock a second ball back up from underneath the table.
        balls.retain(|b| {
            if b.p.y > 705. {
                self.sounds.push(Mechanical(Mechanism::Drain, b.p.x, 0.84));
                false
            } else {
                true
            }
        });
        Ball::pairs(&mut balls);
        self.balls = balls;
        if self.balls.is_empty() {
            self.phase = if self.save > 0. {
                Phase::Saved
            } else {
                Phase::Drain
            };
            self.wait = 1.;
            self.save = 0.;
            self.magic = 0.;
            self.chain = 0;
        }

        self.release_multiball();
    }
    fn advance(&mut self, ball: &mut Ball, dt: f32) {
        ball.cooldown -= DT;
        if self.transport(ball) {
            return;
        }
        if self.bonus > 0. && self.jackpot <= 0. && ball.p.distance(LANES[self.lane]) < 20. {
            self.score += 10000;
            self.jackpot = 1.3;
            self.toys.request_split = true;
            self.lane = (self.lane + 1) % 3;
            self.sounds.extend([
                Sweep(780., 2360., 0.34),
                Sweep(1470., 520., 0.43),
                Sweep(365., 1380., 0.55),
            ]);
        }
        ball.v.y += if self.id == 6 && self.magic > 0. {
            -1480.
        } else {
            770.
        } * dt;
        if self.id == 7 && ball.p.y < 440. && ball.gate {
            ball.v.x += (200. - ball.p.x) * 10. * (self.time * 5.).sin() * dt;
        }
        ball.v *= 1. - dt * 0.055;
        ball.trail.rotate_right(1);
        ball.trail[0] = ball.p;
        ball.p += ball.v * dt;
        if ball.p.x < 380. {
            ball.gate = true;
        }
        if ball.gate && ball.p.y < 131. && ball.p.x > 355. {
            let rail = Rail::new(vec2(402., 130.), vec2(402., 44.), 5.);
            collide(&mut ball.p, &mut ball.v, rail, Vec2::ZERO, 0.92, 0.);
        }
        if self.id == 5 && self.magic <= 0. {
            for (i, portal) in PORTS.into_iter().enumerate() {
                if ball.p.distance(portal) < 26. {
                    ball.p = PORTS[1 - i];
                    ball.trail.fill(ball.p);
                    // Keep some incoming momentum so a portal never feeds
                    // exactly the same bank shot twice.
                    let speed = 725. + ball.v.y.abs().min(900.) * 0.12;
                    ball.v = vec2(if i == 0 { -speed } else { speed }, -628. + ball.v.x * 0.14);
                    self.magic = 0.55;
                    self.toys.collect(2);
                    self.award(450);
                    self.sounds.push(Sweep(1380., 185., 0.31));
                    break;
                }
            }
        }
        self.switches(ball);
        if ball.transit.is_some() {
            return;
        }
        for r in &mut self.rails {
            let active = r.sling && r.flash < 0. && ball.p.y < 593.;
            let bounce = if self.id == 4 { 0.96 } else { 0.86 };
            let speed = collide(
                &mut ball.p,
                &mut ball.v,
                *r,
                Vec2::ZERO,
                bounce,
                if active { 585. } else { 0. },
            );
            if speed > 0. && active {
                r.flash = 0.18;
                self.score += 75;
                self.sounds
                    .push(Mechanical(Mechanism::Pop(2), ball.p.x, 0.7));
            } else if speed > 260. && self.knock <= 0. {
                self.knock = 0.08;
                self.sounds.push(Mechanical(
                    Mechanism::Tick,
                    ball.p.x,
                    (speed / 1400.).min(0.75),
                ));
            }
        }

        self.play_toys(ball);
        if ball.transit.is_some() {
            return;
        }
        for i in 0..self.pops.len() {
            let b = &self.pops[i];
            let vel = b.velocity;
            if toys::fire_table(self.id) && self.toys.power > 0. {
                // A molten shot passes through, scoring once on entry.
                if ball.p.distance(b.p) < 33. && ball.trail[0].distance(b.p) >= 33. {
                    self.hit(i, ball.v.length());
                    self.score += 1000;
                }
                continue;
            }
            let active = b.flash < 0.19;
            let impact = collide(
                &mut ball.p,
                &mut ball.v,
                Rail::new(b.p, b.p, 23.),
                vel,
                0.93,
                if active { 762. } else { 0. },
            );
            if impact > 0. && active {
                self.hit(i, impact);
            }
        }

        for b in &self.bats {
            let old = b.previous;
            let up = self.held[b.side];
            let r = b.rail();
            let arm = r.closest(ball.p) - b.pivot;
            let omega = (b.lift - old) * 1.04 * (2. * b.side as f32 - 1.) / dt;
            let vel = arm.perp() * omega;
            let hit = collide(
                &mut ball.p,
                &mut ball.v,
                r,
                vel,
                if up && old < 1. { 0.66 } else { 0.34 },
                0.,
            );
            if hit > 0. && up && old < 1. && ball.p.y < r.closest(ball.p).y {
                ball.v.y = ball.v.y.min(-650. - arm.length() * 7.);
                self.score += 10;
            }
        }
        ball.v = ball.v.clamp_length_max(1580.);

        // Free a ball balanced on a post, but leave deliberate cradles alone.
        if ball.p.distance(ball.anchor) > 36. {
            ball.anchor = ball.p;
            ball.idle = 0.;
        }
        ball.idle += dt;
        if ball.idle > 2.5
            && !self
                .bats
                .iter()
                .any(|b| b.lift == 1. && ball.p.distance(b.pivot) < 65.)
        {
            ball.v = vec2(if ball.p.x < 200. { 235. } else { -235. }, -830.);
            ball.idle = 0.;
        }
    }
    pub fn pilot(&mut self, offset: f32) {
        if self.phase == Phase::Ready {
            self.launch();
        }

        self.held = [false; 2];
        for ball in &self.balls {
            if ball.transit.is_some() {
                continue;
            }
            for b in &self.bats {
                let x = (ball.p.x - b.pivot.x) * (1. - 2. * b.side as f32);
                let y = ball.p.y - b.pivot.y;
                if x > 4.
                    && x < b.length + 12.
                    && y > 0.35 * x - 49. + offset
                    && y < 55.
                    && ball.v.y > 0.
                {
                    self.held[b.side] = true;
                }
            }
        }
    }
}
// Resolve in the frame of the moving contact. Return the incident normal speed.
fn collide(p: &mut Vec2, v: &mut Vec2, r: Rail, vel: Vec2, bounce: f32, kick: f32) -> f32 {
    let d = *p - r.closest(*p);
    if d.length_squared() >= (R + r.radius).powi(2) {
        return 0.;
    }
    let n = d.try_normalize().unwrap_or(-Vec2::Y);
    *p += n * (R + r.radius - d.length());
    let speed = (vel - *v).dot(n);
    if speed <= 0. {
        return 0.;
    }
    *v += n * (speed + (speed * bounce).max(kick));
    speed
}
