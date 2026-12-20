use glam::{Vec2, vec2};

pub const PADS: [f32; 3] = [205., 600., 995.];
pub const STEP: f32 = 1. / 120.;
pub const TRAIN_LENGTH: f32 = 640.;
const HOP: f32 = 0.155;
const EDGE: f32 = 36.;
const START: Vec2 = vec2(600., 717.);
pub fn y(row: usize) -> f32 {
    START.y - 60. * row as f32
}

pub use crate::stage_ui::Phase;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    Crash,
    Splash,
    Home,
    Clear,
}
impl Effect {
    pub fn duration(self, lives: u8) -> f32 {
        match self {
            Self::Crash | Self::Splash => crate::impact::duration(lives == 0),
            Self::Home => 0.82,
            Self::Clear => 1.55,
        }
    }
}
#[derive(Clone)]
pub enum Cue {
    Hop,
    Bell,
    Splash,
    Crash,
    Home,
    Clear,
}

#[derive(Clone, Copy)]
pub struct Lane {
    pub row: usize,
    pub speed: f32,
    pub length: f32,
    spacing: f32,
    offset: f32,
}
impl Lane {
    // Generate the same centres for the collision system and for the meshes,
    // including objects that are only partially visible at the banks.
    pub fn centres(self, time: f32) -> impl Iterator<Item = f32> {
        let start = (self.offset + self.speed * time).rem_euclid(self.spacing) - self.spacing;
        (0..)
            .map(move |i| start + i as f32 * self.spacing)
            .take_while(move |x| *x < 1200. + self.length / 2.)
            .filter(move |x| *x > -self.length / 2.)
    }
    fn overlaps(self, time: f32, x: f32, margin: f32) -> bool {
        self.centres(time)
            .any(|cx| (x - cx).abs() < self.length / 2. + margin)
    }
}

#[derive(Clone, Copy)]
struct Jump {
    from: Vec2,
    to: Vec2,
    elapsed: f32,
    row: usize,
}

#[derive(Clone)]
pub struct Game {
    pub phase: Phase,
    pub stage: u32,
    pub lives: u8,
    pub score: u32,
    pub homes: [bool; 3],
    pub pos: Vec2,
    pub facing: Direction,
    pub clock: f32,
    pub weather: f32,
    pub effect: Option<Effect>,
    pub delay: f32,
    pub lanes: [Lane; 6],
    pub sounds: Vec<Cue>,
    row: usize,
    furthest: usize,
    crossing_time: f32,
    jump: Option<Jump>,
    queued: Option<Direction>,
    held: Option<Direction>,
    repeat: f32,
}

impl Game {
    pub fn new() -> Self {
        Self {
            phase: Phase::Ready,
            stage: 1,
            lives: 3,
            score: 0,
            homes: [false; 3],
            pos: START,
            facing: Direction::Up,
            clock: 0.,
            weather: 0.,
            effect: None,
            delay: 0.,
            lanes: Self::layout(1),
            sounds: vec![],
            row: 0,
            furthest: 0,
            crossing_time: 0.,
            jump: None,
            queued: None,
            held: None,
            repeat: 0.,
        }
    }
    fn layout(stage: u32) -> [Lane; 6] {
        let level = (stage - 1).min(9) as f32;
        let sign = if stage.is_multiple_of(2) { -1. } else { 1. };
        [
            (1, 162., 91., 356., 102.),
            (2, -202., 128., 420., 255.),
            (3, 237., 87., 369., 292.),
            (7, -84., 225., 363., 150.),
            (8, 109., 190., 338., 45.),
            (9, -73., 232., 395., 252.),
        ]
        .map(|(row, speed, length, spacing, offset)| Lane {
            row,
            speed: speed * sign * (1. + level * 0.065),
            length,
            spacing,
            offset: offset + level * row as f32 * 23.,
        })
    }
    pub fn train_front(&self) -> f32 {
        let speed = 620. + (self.stage - 1).min(9) as f32 * 28.;
        let cycle = 7.2 - (self.stage - 1).min(9) as f32 * 0.23;
        (self.clock.rem_euclid(cycle) - 1.45) * speed
    }
    pub fn warning(&self) -> bool {
        let front = self.train_front();
        front > -760. && front < 1200. + TRAIN_LENGTH
    }
    pub fn altitude(&self) -> f32 {
        self.jump.map_or(0., |j| {
            let t = j.elapsed / HOP;
            4. * t * (1. - t)
        })
    }
    pub fn start(&mut self) {
        if self.phase == Phase::Over {
            *self = Self::new();
        }
        self.phase = Phase::Playing;
    }
    fn release(&mut self) {
        self.held = None;
        self.queued = None;
    }
    pub fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
        }
        self.release();
    }
    pub fn input(&mut self, d: Direction, down: bool) {
        if !down {
            if self.held == Some(d) {
                self.held = None;
            }
        } else if self.phase == Phase::Playing && self.effect.is_none() {
            self.held = Some(d);
            self.queued = Some(d);
            self.repeat = 0.25;
        }
    }
    fn hop(&mut self, d: Direction) {
        use Direction::*;
        let mut x = self.pos.x;
        let row = match d {
            Up => self.row + 1,
            Down => self.row.saturating_sub(1),
            Left | Right => {
                x = (x + if d == Left { -60. } else { 60. }).clamp(EDGE, 1200. - EDGE);
                self.row
            }
        };
        if row == 10 {
            let Some((_, pad)) = PADS
                .iter()
                .enumerate()
                .find(|(i, cx)| !self.homes[*i] && (x - **cx).abs() <= 84.)
            else {
                return;
            };
            x = *pad;
        }
        let to = vec2(x, y(row));
        if to == self.pos {
            return;
        }
        self.facing = d;
        self.jump = Some(Jump {
            from: self.pos,
            to,
            elapsed: 0.,
            row,
        });
        self.sounds.push(Cue::Hop);
    }
    fn result(&mut self, e: Effect) {
        self.jump = None;
        self.release();
        self.effect = Some(e);
        self.sounds.push(match e {
            Effect::Crash => Cue::Crash,
            Effect::Splash => Cue::Splash,
            Effect::Home => Cue::Home,
            Effect::Clear => Cue::Clear,
        });
        if matches!(e, Effect::Crash | Effect::Splash) {
            self.lives -= 1;
        }
        self.delay = e.duration(self.lives);
    }
    fn reset_frog(&mut self) {
        if self.effect == Some(Effect::Clear) {
            self.stage += 1;
            self.lanes = Self::layout(self.stage);
            self.clock = 0.;
            self.homes = [false; 3];
        }
        self.effect = None;
        if self.lives == 0 {
            self.phase = Phase::Over;
            return;
        }
        self.pos = START;
        self.facing = Direction::Up;
        self.row = 0;
        self.furthest = 0;
        self.crossing_time = 0.;
    }
    fn check_landing(&mut self) {
        if self.row == 10 {
            let i = PADS.iter().position(|&x| x == self.pos.x).unwrap();
            self.homes[i] = true;
            self.score += 500 + 500u32.saturating_sub(self.crossing_time as u32 * 10);
            if self.homes.iter().all(|v| *v) {
                self.score += 1000;
                self.result(Effect::Clear);
            } else {
                self.result(Effect::Home);
            }
            return;
        }
        if self.row >= 7 {
            let log = self.lanes[self.row - 4];
            if !log.overlaps(self.clock, self.pos.x, -6.) {
                self.result(Effect::Splash);
                return;
            }
        }
        if self.row > self.furthest {
            self.score += 25;
            self.furthest = self.row;
        }
    }
    fn traffic(&self) -> bool {
        let p = self.pos;
        let front = self.train_front();
        ((p.y - y(5)).abs() < 28. && p.x > front - TRAIN_LENGTH - 13. && p.x < front + 13.)
            || self.lanes[..3]
                .iter()
                .any(|lane| (p.y - y(lane.row)).abs() < 26. && lane.overlaps(self.clock, p.x, 12.))
    }
    pub fn step(&mut self) {
        if self.phase == Phase::Paused {
            return;
        }
        self.weather += STEP;
        if self.phase != Phase::Playing {
            return;
        }
        // Keep the exact vehicle or gap between logs visible through a loss.
        if !matches!(self.effect, Some(Effect::Crash | Effect::Splash)) {
            let warning = self.warning();
            self.clock += STEP;
            if !warning && self.warning() {
                self.sounds.push(Cue::Bell);
            }
        }
        if self.effect.is_some() {
            self.delay -= STEP;
            if self.delay <= 0. {
                self.reset_frog();
            }
            return;
        }
        self.crossing_time += STEP;
        self.repeat -= STEP;
        if self.jump.is_none() {
            if let Some(d) = self.queued.take() {
                self.hop(d);
            } else if self.repeat <= 0.
                && let Some(d) = self.held
            {
                self.repeat = 0.19;
                self.hop(d);
            }
        }
        let mut landed = false;
        if let Some(j) = &mut self.jump {
            j.elapsed += STEP;
            self.pos = j.from.lerp(j.to, (j.elapsed / HOP).min(1.));
            if j.elapsed >= HOP {
                self.row = j.row;
                self.pos = j.to;
                self.jump = None;
                landed = true;
            }
        } else if self.row >= 7 {
            self.pos.x += self.lanes[self.row - 4].speed * STEP;
            if !(16. ..=1184.).contains(&self.pos.x) {
                self.result(Effect::Splash);
                return;
            }
        }
        if self.traffic() {
            self.result(Effect::Crash);
        } else if landed {
            self.check_landing();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Direction::*;

    fn advance(g: &mut Game, n: usize) {
        for _ in 0..n {
            g.step();
        }
    }
    fn tap(g: &mut Game, d: Direction) {
        g.input(d, true);
        g.input(d, false);
        advance(g, 19);
    }
    #[test]
    fn all_pads_reachable_using_only_hops_and_waits() {
        // Try departures from each safe verge at tenth-second intervals.
        let mut g = Game::new();
        g.start();
        for (pad, dir) in [Left, Up, Right].into_iter().enumerate() {
            if dir != Up {
                for _ in 0..7 {
                    tap(&mut g, dir);
                }
            }
            for hops in [4, 2, 4] {
                let mut success = false;
                for _ in 0..600 {
                    let mut trial = g.clone();
                    for _ in 0..hops {
                        tap(&mut trial, Up);
                    }
                    if trial.lives == 3 && trial.row == g.row + hops {
                        g = trial;
                        success = true;
                        break;
                    }
                    advance(&mut g, 12);
                }
                assert!(success, "failed to cross from row {} to pad {pad}", g.row);
            }
            assert!(g.homes[pad]);
            advance(&mut g, 190);
            assert_eq!(g.pos, START);
        }
        assert_eq!(g.stage, 2);
        assert_eq!(g.homes, [false; 3]);
        assert!(g.score >= 3 * (500 + 9 * 25) + 1000);
        assert!(g.lanes[0].speed < -162.);
    }
    #[test]
    fn a_log_carries_the_frog_until_it_leaves_the_bank() {
        let mut g = Game::new();
        g.start();
        g.row = 6;
        g.pos = vec2(150., y(6));
        tap(&mut g, Up);
        assert_eq!(g.effect, None);
        advance(&mut g, 120);
        assert!((g.pos.x - 66.).abs() < 0.1);
        advance(&mut g, 78);
        assert_eq!(g.effect, Some(Effect::Splash));
        assert_eq!(g.lives, 2);
        advance(&mut g, 120);
        assert_eq!(g.pos, START);
    }
    #[test]
    fn missing_log_costs_life_and_full_pad_rejects_hop() {
        let mut g = Game::new();
        g.start();
        g.row = 6;
        g.pos = vec2(300., y(6));
        tap(&mut g, Up);
        assert_eq!(g.effect, Some(Effect::Splash));
        let clock = g.clock;
        advance(&mut g, 60);
        assert_eq!(g.clock, clock);
        assert!(!g.lanes[3].overlaps(g.clock, g.pos.x, -6.));
        advance(&mut g, 60);
        g.row = 9;
        g.pos = vec2(PADS[1], y(9));
        g.homes[1] = true;
        tap(&mut g, Up);
        assert_eq!(g.row, 9);
        assert_eq!(g.score, 0);
    }
    #[test]
    fn train_warns_before_arrival_and_collides_while_moving() {
        let mut g = Game::new();
        g.start();
        advance(&mut g, 90);
        assert!(g.warning() && g.train_front() < 0.);
        assert_eq!(
            g.sounds.iter().filter(|s| matches!(s, Cue::Bell)).count(),
            1
        );
        g.row = 5;
        g.pos.y = y(5);
        advance(&mut g, 204);
        assert_eq!(g.effect, Some(Effect::Crash));
        let front = g.train_front();
        advance(&mut g, 60);
        assert_eq!(front, g.train_front());
        assert_eq!(g.lives, 2);
        advance(&mut g, 60);
        assert!(g.train_front() > front);
        assert_eq!(g.pos, START);
    }
    #[test]
    fn pause_stops_clock_and_clears_held_key() {
        let mut g = Game::new();
        g.start();
        g.input(Right, true);
        advance(&mut g, 5);
        g.pause();
        let (pos, clock) = (g.pos, g.clock);
        advance(&mut g, 120);
        assert_eq!((pos, clock), (g.pos, g.clock));
        g.start();
        advance(&mut g, 120);
        assert_eq!(g.pos.x, START.x + 60.);
    }
}
