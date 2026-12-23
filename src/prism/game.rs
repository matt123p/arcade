//! The court uses screen coordinates. At 240 Hz even the fastest ball travels
//! less than a third of its radius per step, including in the narrow corners.
use crate::impact::Impact;
use glam::{Vec2, vec2};

pub(super) const TICKS_PER_SECOND: u32 = 240;
pub const STEP: f32 = 1. / TICKS_PER_SECOND as f32;
pub const LEFT: f32 = 40.;
pub const RIGHT: f32 = 904.;
pub const MID: f32 = (LEFT + RIGHT) * 0.5;
pub const TOP: f32 = 44.;
pub const FLOOR: f32 = 754.;
pub const BAT: f32 = 697.;
pub const R: f32 = 10.;
pub const BASE_WIDTH: f32 = 144.;
pub const WIDE_WARNING: f32 = 3.;
pub const SHIELD_WARNING: f32 = 0.48;
pub const SHATTER_TIME: f32 = 0.54;
pub const HALF: Vec2 = vec2(33., 13.);
pub const COURTS: [&str; 8] = [
    "Aurora",
    "Kaleidoscope",
    "Twin Peaks",
    "Ripple",
    "Hourglass",
    "Cassette",
    "Mirage",
    "Supernova",
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Power {
    Split,
    Wide,
    Shield,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shield {
    Off,
    Armed,
    Shattering { x: f32, age: f32 },
}

#[derive(Clone, Copy)]
pub struct Brick {
    pub pos: Vec2,
    pub color: usize,
    pub armored: bool,
    pub power: Option<Power>,
}

#[derive(Clone, Copy)]
pub struct Ball {
    pub pos: Vec2,
    pub dir: Vec2,
    pub trail: [Vec2; 12],
}
impl Ball {
    fn new(pos: Vec2, dir: Vec2) -> Self {
        Self {
            pos,
            dir: dir.normalize(),
            trail: [pos; 12],
        }
    }
    // Bound both components so a grazing reflection cannot circulate forever.
    fn reflect(&mut self, normal: Vec2) {
        self.dir = self.dir.reflect(normal);
        let x = self.dir.x.abs().clamp(0.13, 0.91);
        self.dir = vec2(
            x.copysign(self.dir.x),
            (1. - x * x).sqrt().copysign(self.dir.y),
        );
    }
}

pub struct Burst {
    pub pos: Vec2,
    pub color: usize,
    pub age: f32,
}

pub struct Game {
    pub phase: Phase,
    pub clear_bonus: u32,
    pub stage: u32,
    pub score: u32,
    pub(super) played_ticks: u32,
    pub lives: u8,
    pub chain: u32,
    pub x: f32,
    pub balls: Vec<Ball>,
    pub miss: Option<Impact<Ball>>,
    pub bricks: Vec<Brick>,
    pub drops: Vec<(Vec2, Power)>,
    pub bursts: Vec<Burst>,
    pub wide: f32,
    pub shield: Shield,
    pub tones: Vec<(f32, f32, f32)>,
    pub target: Option<f32>,
    pub left: bool,
    pub right: bool,
    speed: f32,
    steps: u32,
}

impl Game {
    pub fn new() -> Self {
        let mut g = Self {
            phase: Phase::Ready,
            clear_bonus: 0,
            stage: 1,
            score: 0,
            played_ticks: 0,
            lives: 3,
            chain: 0,
            x: MID,
            balls: vec![],
            miss: None,
            bricks: vec![],
            drops: vec![],
            bursts: vec![],
            wide: 0.,
            shield: Shield::Off,
            tones: vec![],
            target: None,
            left: false,
            right: false,
            speed: 0.,
            steps: 0,
        };
        g.layout();
        g
    }

    pub(super) fn fast_music(&self) -> bool {
        matches!(self.phase, Phase::Playing | Phase::Paused) && self.speed >= 600.
    }
    pub fn court(&self) -> usize {
        (self.stage as usize - 1) % COURTS.len()
    }
    pub(super) fn layout(&mut self) {
        let court = self.court();
        self.bricks.clear();
        for row in 0..9_i32 {
            for col in 0..12_i32 {
                let x = col.min(11 - col);
                let y = row.min(8 - row);
                let present = match court {
                    0 => row < 5 + x % 3 && row + x >= 1,
                    1 => (x + y) % 4 != 0 && x + y > 1,
                    2 => (x - 2).abs() * 2 <= row && row <= 7,
                    3 => (row - (x - 2).abs()).abs() <= 2 || row == 6 + x % 3,
                    4 => x >= y || x == 0,
                    5 => y == 0 || x == 0 || (2..5).contains(&x) && y >= 2,
                    6 => (row + x) % 3 != 1,
                    _ => (x + y >= 3 && x + y != 6) || x == y,
                };
                if !present {
                    continue;
                }
                let i = self.bricks.len() + court;
                let power =
                    (i % 9 == 4).then(|| [Power::Split, Power::Wide, Power::Shield][i / 9 % 3]);
                self.bricks.push(Brick {
                    pos: vec2(LEFT + 36. + 72. * col as f32, 121. + 32. * row as f32),
                    color: (row as usize + court) % 7,
                    armored: self.stage > 1 && power.is_none() && (x + row + court as i32) % 5 == 0,
                    power,
                });
            }
        }
        self.serve();
    }
    pub fn width(&self) -> f32 {
        self.width_at(0.)
    }
    fn width_at(&self, seconds_ahead: f32) -> f32 {
        if self.wide > seconds_ahead {
            208.
        } else {
            BASE_WIDTH
        }
    }
    fn catch_radius(&self, seconds_ahead: f32) -> f32 {
        self.width_at(seconds_ahead) * 0.5 + R * 0.6
    }
    pub fn time(&self) -> f32 {
        self.steps as f32 * STEP
    }
    // The warning window begins below the bricks. Even at maximum speed
    // there can be at most one side-wall reflection before the floor.
    pub fn incoming_miss(&self) -> Option<(f32, f32)> {
        self.balls
            .iter()
            .filter_map(|ball| {
                let v = ball.dir * self.speed;
                if v.y <= 0. {
                    return None;
                }
                let time = (FLOOR - R - ball.pos.y) / v.y;
                if !(0.0..=SHIELD_WARNING).contains(&time) {
                    return None;
                }
                let projected_x = |dt: f32| {
                    let x = ball.pos.x + dt * v.x;
                    let wall = x.clamp(LEFT + R, RIGHT - R);
                    2. * wall - x
                };
                let at_bat = (BAT - R - ball.pos.y) / v.y;
                if at_bat >= 0. && (projected_x(at_bat) - self.x).abs() <= self.catch_radius(at_bat)
                {
                    return None;
                }
                Some((projected_x(time), time))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
    pub fn origin(&self) -> Vec2 {
        vec2(self.x, BAT - R)
    }
    pub fn aim(&self) -> Vec2 {
        vec2(if self.x > MID { -0.43 } else { 0.43 }, -1.).normalize()
    }
    fn serve(&mut self) {
        self.phase = Phase::Ready;
        self.x = MID;
        self.speed = (420. + (self.stage - 1) as f32 * 23.).min(580.);
        self.balls.clear();
        self.drops.clear();
        self.clear_input();
        self.chain = 0;
        self.wide = 0.;
        self.shield = Shield::Off;
    }
    fn clear_input(&mut self) {
        self.target = None;
        self.left = false;
        self.right = false;
    }
    pub fn pause(&mut self) {
        self.clear_input();
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
        }
    }
    pub fn action(&mut self) {
        match self.phase {
            Phase::Ready => {
                self.clear_bonus = 0;
                self.phase = Phase::Playing;
                self.balls.push(Ball::new(self.origin(), self.aim()));
                self.tones.push((330., 660., 0.09));
            }
            Phase::Paused => self.phase = Phase::Playing,
            Phase::Over => *self = Self::new(),
            Phase::Playing => {}
        }
    }
    fn hit(&mut self, i: usize) {
        let b = self.bricks[i];
        self.bursts.push(Burst {
            pos: b.pos,
            color: b.color,
            age: 0.,
        });
        if b.armored {
            self.bricks[i].armored = false;
            self.tones.push((196., 147., 0.12));
            return;
        }
        self.bricks.swap_remove(i);
        self.chain = (self.chain + 1).min(8);
        self.score += 100 * self.chain;
        self.speed = (self.speed + 3.).min(680.);
        let note =
            [392., 440., 523.25, 587.33, 659.25, 784., 880., 1046.5][self.chain as usize - 1];
        self.tones.push((note * 1.05, note, 0.13));
        if let Some(power) = b.power {
            self.drops.push((b.pos, power));
        }
    }
    fn collect(&mut self, power: Power) {
        self.tones.push((523., 1568., 0.22));
        self.score += 250;
        match power {
            Power::Wide => self.wide = 14.,
            Power::Shield => self.shield = Shield::Armed,
            Power::Split => {
                if let Some(ball) = self.balls.first().copied() {
                    for dx in [-0.72, 0.72] {
                        if self.balls.len() < 5 {
                            self.balls.push(Ball::new(ball.pos, vec2(dx, -1.)));
                        }
                    }
                }
            }
        }
    }
    fn move_ball(&mut self, ball: &mut Ball) {
        if self.steps.is_multiple_of(3) {
            ball.trail.rotate_right(1);
            ball.trail[0] = ball.pos;
        }
        let prev = ball.pos;
        ball.pos += ball.dir * self.speed * STEP;
        if ball.pos.x < LEFT + R || ball.pos.x > RIGHT - R {
            ball.pos.x = ball.pos.x.clamp(LEFT + R, RIGHT - R);
            ball.dir.x *= -1.;
            self.tones.push((294., 247., 0.048));
        }
        if ball.pos.y < TOP + R {
            ball.pos.y = TOP + R;
            ball.dir.y = ball.dir.y.abs();
            self.tones.push((392., 330., 0.048));
        }

        if ball.dir.y > 0. && prev.y <= BAT - R && ball.pos.y >= BAT - R {
            let d = (ball.pos.x - self.x) / self.catch_radius(0.);
            if d.abs() <= 1. {
                ball.pos.y = BAT - R;
                let angle = (d * 1.16).clamp(-1.12, 1.12);
                let x = if angle.abs() < 0.09 {
                    0.09_f32.copysign(ball.dir.x)
                } else {
                    angle.sin()
                };
                ball.dir = vec2(x, -(1. - x * x).sqrt());
                self.chain = 0;
                self.tones.push((196., 392., 0.095));
            }
        }
        if self.shield == Shield::Armed && ball.dir.y > 0. && ball.pos.y >= FLOOR - R {
            self.shield = Shield::Shattering {
                x: ball.pos.x,
                age: 0.,
            };
            ball.dir.y *= -1.;
            ball.pos.y = FLOOR - R;
            self.tones.push((660., 330., 0.2));
        }
        // The closest point gives a radial normal at a corner and a flat
        // normal along an edge. Only strike the surface we are moving into.
        for (i, b) in self.bricks.iter().enumerate() {
            let offset = ball.pos - b.pos;
            let delta = offset - offset.clamp(-HALF, HALF);
            if delta.length_squared() < R * R && delta.dot(ball.dir) < 0. {
                let normal = delta.normalize();
                ball.pos += normal * (R - delta.length());
                ball.reflect(normal);
                self.hit(i);
                break;
            }
        }
    }
    pub fn step(&mut self) {
        if matches!(self.phase, Phase::Paused | Phase::Over) {
            return;
        }
        if let Shield::Shattering { age, .. } = &mut self.shield {
            *age += STEP;
            if *age >= SHATTER_TIME {
                self.shield = Shield::Off;
            }
        }
        if let Some(miss) = &mut self.miss {
            if miss.advance(STEP) {
                self.miss = None;
                if self.lives == 0 {
                    self.phase = Phase::Over;
                } else {
                    self.serve();
                }
            }
            return;
        }
        self.steps = self.steps.wrapping_add(1);
        self.bursts.retain_mut(|b| {
            b.age += STEP;
            b.age < 0.36
        });
        self.wide = (self.wide - STEP).max(0.);
        let half = self.width() * 0.5;
        let movement = if let Some(x) = self.target {
            (x - self.x).clamp(-1600. * STEP, 1600. * STEP)
        } else {
            (self.right as i32 - self.left as i32) as f32 * 800. * STEP
        };
        self.x = (self.x + movement).clamp(LEFT + half, RIGHT - half);
        if self.phase != Phase::Playing {
            return;
        }
        self.played_ticks += 1;
        for i in (0..self.balls.len()).rev() {
            let mut ball = self.balls[i];
            self.move_ball(&mut ball);
            if ball.pos.y > FLOOR + R {
                self.balls.swap_remove(i);
                if self.balls.is_empty() && !self.bricks.is_empty() {
                    self.lives -= 1;
                    self.tones.push((330., 65., 0.39));
                    self.miss = Some(Impact::new(ball, self.lives == 0));
                    return;
                }
            } else {
                self.balls[i] = ball;
            }
        }
        if self.bricks.is_empty() {
            self.clear_bonus = 1000 * self.lives as u32;
            self.score += self.clear_bonus;
            self.stage += 1;
            self.layout();
            self.tones.push((523., 2093., 0.44));
        } else {
            for i in (0..self.drops.len()).rev() {
                self.drops[i].0.y += 205. * STEP;
                let (pos, power) = self.drops[i];
                if (pos.y - BAT).abs() < 12. && (pos.x - self.x).abs() <= half + 12. {
                    self.drops.swap_remove(i);
                    self.collect(power);
                } else if pos.y > FLOOR {
                    self.drops.swap_remove(i);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_music_follows_speed_across_pause_and_serve() {
        let mut game = Game::new();
        game.action();
        game.speed = 597.;
        assert!(!game.fast_music());
        game.hit(0);
        assert!(game.fast_music());
        game.pause();
        assert!(game.fast_music());
        game.action();
        game.serve();
        assert!(!game.fast_music());
        game.stage = 15;
        game.serve();
        game.action();
        assert!(!game.fast_music());
        game.speed = 680.;
        assert!(game.fast_music());
        game.phase = Phase::Over;
        assert!(!game.fast_music());
    }

    #[test]
    fn paddle_steers_and_breaks_chain() {
        for side in [-1., 1.] {
            let mut g = Game::new();
            g.action();
            g.chain = 5;
            g.balls[0] = Ball::new(vec2(MID + side * 65., BAT - R - 1.), Vec2::Y);
            g.step();
            let dir = g.balls[0].dir;
            assert!(dir.x * side > 0.75 && dir.y < 0.);
            assert_eq!(g.chain, 0);
        }
    }
    #[test]
    fn fast_corner_hit_reflects_once_and_removes_armor_first() {
        let mut g = Game::new();
        g.action();
        g.speed = 680.;
        let pos = vec2(MID, 440.);
        g.bricks[0].pos = pos;
        g.bricks[0].armored = true;
        let count = g.bricks.len();
        for strike in 0..2 {
            let normal = Vec2::ONE.normalize();
            g.balls[0] = Ball::new(pos + HALF + normal * (R + 1.), -normal);
            g.step();
            assert!(g.balls[0].dir.dot(normal) > 0.999);
            g.step();
            assert_eq!(g.bricks.len(), count - strike);
            assert_eq!(g.score, 100 * strike as u32);
        }
    }

    #[test]
    fn pickups_split_widen_and_save_one_miss() {
        let mut g = Game::new();
        g.action();
        for power in [Power::Split, Power::Wide, Power::Shield] {
            g.drops.push((vec2(MID, BAT - 10.), power));
        }
        g.step();
        assert_eq!(g.balls.len(), 3);
        assert_eq!(g.shield, Shield::Armed);
        assert!(g.width() > BASE_WIDTH);
        assert_eq!(g.score, 750);
        g.wide = STEP;
        for b in &mut g.balls {
            *b = Ball::new(vec2(MID, FLOOR + R), Vec2::Y);
        }
        g.step();
        assert_eq!(g.width(), 144.);
        assert_eq!(g.balls.len(), 1);
        assert_eq!(g.shield, Shield::Shattering { x: MID, age: 0. });
        assert!(g.balls[0].dir.y < 0.);
        assert_eq!(g.lives, 3);
        g.balls[0] = Ball::new(vec2(MID, FLOOR + R), Vec2::Y);
        g.step();
        assert_eq!(g.lives, 2);
        assert!(g.miss.is_some());
        for _ in 0..210 {
            g.step();
        }
        assert_eq!(g.phase, Phase::Ready);
        assert!(g.miss.is_none());
    }

    #[test]
    fn shield_tracks_the_first_miss_and_allows_a_late_catch() {
        let mut g = Game::new();
        g.action();
        g.collect(Power::Shield);
        g.balls[0] = Ball::new(vec2(MID, 605.), Vec2::Y);
        assert!(g.incoming_miss().is_none());
        g.balls
            .push(Ball::new(vec2(LEFT + 20., 618.), vec2(-0.6, 0.8)));
        let (x, eta) = g.incoming_miss().unwrap();
        assert!((eta - 0.375).abs() < 0.001);
        assert!((x - 134.5).abs() < 0.01); // Left wall reflection.
        g.balls.push(Ball::new(vec2(MID + 195., 684.), Vec2::Y));
        assert_eq!(g.incoming_miss().unwrap().0, MID + 195.);
        g.balls.drain(..2);
        g.x = MID + 195.;
        assert!(g.incoming_miss().is_none());
        for _ in 0..4 {
            g.step();
        }
        assert!(g.balls[0].dir.y < 0.);
        assert_eq!(g.shield, Shield::Armed);
        assert!(g.incoming_miss().is_none());
        // Once below the bat even a centred ball must use the field.
        g.balls[0] = Ball::new(vec2(g.x, BAT), Vec2::Y);
        assert!(g.incoming_miss().is_some());
    }

    #[test]
    fn shattering_freezes_on_pause_and_rearming_cancels_debris() {
        let mut g = Game::new();
        g.action();
        g.collect(Power::Shield);
        let x = MID - 230.;
        g.balls[0] = Ball::new(vec2(x, FLOOR - R - 1.), Vec2::Y);
        g.step();
        assert_eq!(g.shield, Shield::Shattering { x, age: 0. });
        assert_eq!(g.balls[0].pos.y, FLOOR - R);
        assert!(g.balls[0].dir.y < 0.);
        for _ in 0..24 {
            g.step();
        }
        let state = g.shield;
        g.pause();
        for _ in 0..240 {
            g.step();
        }
        assert_eq!(state, g.shield);
        g.action();
        for _ in 0..120 {
            g.step();
        }
        assert_eq!(g.shield, Shield::Off);
        g.collect(Power::Shield);
        g.balls[0] = Ball::new(vec2(x, FLOOR - R - 1.), Vec2::Y);
        g.step();
        g.collect(Power::Shield);
        assert_eq!(g.shield, Shield::Armed);
        g.serve();
        assert_eq!(g.shield, Shield::Off);
    }

    #[test]
    fn wide_paddle_keeps_its_full_reach_through_the_warning() {
        let mut g = Game::new();
        g.action();
        g.wide = 0.25;
        g.balls[0] = Ball::new(vec2(MID + 100., BAT - R - 1.), Vec2::Y);
        assert!(g.incoming_miss().is_none());
        g.step();
        assert!(g.balls[0].dir.y < 0.);
        g.balls[0] = Ball::new(vec2(MID + 100., BAT - R - 120.), Vec2::Y);
        assert!(g.incoming_miss().is_some());
        g.collect(Power::Wide);
        assert!(g.incoming_miss().is_none());
        assert_eq!(g.wide, 14.);
    }

    #[test]
    fn losing_one_of_two_balls_does_not_interrupt_play() {
        let mut g = Game::new();
        g.action();
        g.balls.push(Ball::new(vec2(MID - 90., FLOOR + R), Vec2::Y));
        let origin = g.balls[0].pos;
        g.step();
        assert!(g.miss.is_none());
        assert_eq!(g.lives, 3);
        assert_eq!(g.balls.len(), 1);
        assert!(g.balls[0].pos.y < origin.y);
    }

    #[test]
    fn clear_bonus_and_eight_distinct_layouts() {
        let mut g = Game::new();
        let mut sets = std::collections::HashSet::new();
        for stage in 1..=8 {
            assert_eq!(g.stage, stage);
            let cells: Vec<_> = g.bricks.iter().map(|b| b.pos.as_ivec2()).collect();
            assert!(sets.insert(cells));
            assert!(g.bricks.iter().any(|b| b.power.is_some()));
            g.bricks.truncate(1);
            g.bricks[0].armored = false;
            g.action();
            g.balls[0] = Ball::new(g.bricks[0].pos + vec2(0., HALF.y + R + 1.), -Vec2::Y);
            g.step();
            assert_eq!(g.phase, Phase::Ready);
            assert_eq!(g.score, stage * 3100);
        }
        assert_eq!(g.court(), 0);
        assert!(g.speed > 420.);
    }

    #[test]
    fn full_speed_rallies_stay_in_bounds_and_clear_each_court() {
        for stage in 1..=8 {
            let mut g = Game::new();
            g.stage = stage;
            g.layout();
            g.action();
            g.speed = 680.;
            // Track the lowest ball and vary the contact point on the paddle.
            for step in 0..240 * 600 {
                let Some(ball) = g.balls.iter().max_by(|a, b| a.pos.y.total_cmp(&b.pos.y)) else {
                    break;
                };
                g.target = Some(ball.pos.x + 50. * (step as f32 * 0.007).sin());
                g.step();
                for ball in &g.balls {
                    assert!(ball.pos.is_finite() && (ball.dir.length() - 1.).abs() < 0.001);
                    assert!((LEFT..=RIGHT).contains(&ball.pos.x) && ball.pos.y >= TOP);
                }
                // The tracking input is indexed by active play time.
                for _ in 0..300 {
                    if g.miss.is_none() {
                        break;
                    }
                    g.step();
                }
                if g.phase == Phase::Ready && g.stage == stage {
                    g.action();
                }
            }
            assert_eq!(g.stage, stage + 1, "stage {stage}, {} left", g.bricks.len());
        }
    }
}
