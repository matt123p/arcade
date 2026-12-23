use super::weather::Weather;
use glam::{Vec2, vec2};

pub(super) const TICKS_PER_SECOND: u32 = 120;
pub const STEP: f32 = 1. / TICKS_PER_SECOND as f32;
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
    Thunder,
    Splash,
    Crash,
    Home,
    Clear,
}

#[derive(Clone, Copy)]
pub struct Lane {
    pub row: usize,
    pub speed: f32,
    length: f32,
    spacing: f32,
    offset: f32,
    pattern: usize,
    weather: Weather,
}

#[derive(Clone, Copy)]
pub struct Object {
    pub x: f32,
    pub length: f32,
    pub variant: usize,
    pub croc: bool,
}

impl Object {
    pub fn jaws(self, x: f32, direction: f32) -> bool {
        self.croc && (x - self.x) * direction > self.length * 0.5 - 55.
    }
}

impl Lane {
    // Integrate the surge once for drawing, landing and carrying the frog.
    fn travel(self, time: f32) -> f32 {
        let surge = if self.weather == Weather::Rain && self.row == 8 {
            33. * (time * 1.8).sin()
        } else {
            0.
        };
        self.speed * time + surge
    }

    // Stable identities around a repeating four-object pattern. Vary both
    // lengths and gaps, retaining the same footprint through the screen edges.
    pub fn objects(self, time: f32) -> impl Iterator<Item = Object> {
        let travel = self.offset + self.travel(time);
        let first = ((-travel - 300.) / self.spacing).floor() as i32;
        (first..first + 9).filter_map(move |i| {
            let id = (i + self.pattern as i32).rem_euclid(4) as usize;
            let river = self.row >= 7;
            let shift = if !river && self.weather == Weather::Sun {
                [0., -0.51, 0.09, -0.4][id]
            } else {
                [0., -0.095, 0.09, -0.05][id]
            };
            let x = travel + (i as f32 + shift) * self.spacing;
            let length = self.length
                * if river {
                    [1., 0.74, 1.09, 0.88][id]
                } else {
                    [1., 0.91, 1.08, 0.95][id]
                };
            let croc_row = 7 + (self.weather as usize + 1) % 3;
            (x > -length * 0.5 && x < 1200. + length * 0.5).then_some(Object {
                x,
                length,
                variant: id,
                croc: self.row == croc_row && id == 2,
            })
        })
    }

    fn overlaps(self, time: f32, x: f32, margin: f32) -> bool {
        self.objects(time)
            .any(|o| (x - o.x).abs() < o.length / 2. + margin)
    }
}

#[derive(Clone, Copy)]
struct Jump {
    from: Vec2,
    to: Vec2,
    elapsed: f32,
    duration: f32,
    row: usize,
}

#[derive(Clone)]
pub struct Game {
    pub phase: Phase,
    pub stage: u32,
    pub lives: u8,
    pub score: u32,
    pub(super) played_ticks: u32,
    pub homes: [bool; 3],
    pub pos: Vec2,
    pub facing: Direction,
    pub clock: f32,
    pub time: f32,
    pub idle: f32,
    pub snow: f32,
    pub slide: f32,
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
            played_ticks: 0,
            homes: [false; 3],
            pos: START,
            facing: Direction::Up,
            clock: 0.,
            time: 0.,
            idle: 0.,
            snow: 0.,
            slide: 0.,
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
    pub fn weather(&self) -> Weather {
        Weather::at(self.stage)
    }
    pub(super) fn set_stage(&mut self, stage: u32) {
        self.stage = stage;
        self.lanes = Self::layout(stage);
        self.homes = [false; 3];
        self.clock = 0.;
    }
    fn layout(stage: u32) -> [Lane; 6] {
        let weather = Weather::at(stage);
        let layout = weather.layout();
        let level = (stage - 1).min(9) as f32;
        std::array::from_fn(|i| {
            let (speed, length, spacing, offset) = layout[i];
            Lane {
                row: [1, 2, 3, 7, 8, 9][i],
                speed: speed * (1. + level * 0.047),
                length,
                spacing,
                offset,
                pattern: (i + stage as usize) % 4,
                weather,
            }
        })
    }
    pub fn train_direction(&self) -> f32 {
        if matches!(self.weather(), Weather::Sun | Weather::Ice | Weather::Storm) {
            -1.
        } else {
            1.
        }
    }
    // Distance travelled from the entrance, whichever side the train enters.
    pub fn train_front(&self) -> f32 {
        let speed = 620. + (self.stage - 1).min(9) as f32 * 28.;
        let cycle = 7.2 - (self.stage - 1).min(9) as f32 * 0.23;
        let elapsed = if self.weather() == Weather::Cold {
            let transit = (1200. + TRAIN_LENGTH) / speed;
            let interval = transit + 0.82;
            let t = self.clock.rem_euclid(cycle + interval);
            if t < transit + 1.45 { t } else { t - interval }
        } else {
            self.clock.rem_euclid(cycle)
        };
        (elapsed - 1.45) * speed
    }
    pub fn warning(&self) -> bool {
        let front = self.train_front();
        front > -760. && front < 1200. + TRAIN_LENGTH
    }
    pub fn gust(&self) -> f32 {
        if self.weather() == Weather::Wind {
            (self.clock * 1.2).sin()
        } else {
            0.
        }
    }
    // Telegraph one river column for two seconds before the short strike.
    pub fn lightning(&self) -> Option<(f32, bool)> {
        let t = self.clock.rem_euclid(5.);
        if self.weather() != Weather::Storm || t < 2.55 {
            return None;
        }
        let i = (self.clock / 5.) as usize;
        Some(([600., 980., 372., 801., 209.][i % 5], t >= 4.55))
    }
    pub fn nervous(&self) -> bool {
        (self.warning() && (4..=6).contains(&self.row))
            || (self.row >= 7
                && self.row < 10
                && self.lanes[self.row - 4]
                    .objects(self.clock)
                    .any(|o| o.croc && (self.pos.x - o.x).abs() < o.length * 0.5))
    }
    pub fn snow_burst(&self) -> Option<(Vec2, f32)> {
        self.jump
            .filter(|j| j.duration > HOP + 0.02)
            .map(|j| (j.from, j.elapsed / j.duration))
    }
    pub fn altitude(&self) -> f32 {
        self.jump.map_or(0., |j| {
            let t = j.elapsed / j.duration;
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
        if row < 10 && row != self.row {
            x = (x + self.gust() * 17.).clamp(EDGE, 1200. - EDGE);
        }
        if row == 10 {
            let Some((_, pad)) = self
                .weather()
                .pads()
                .into_iter()
                .enumerate()
                .find(|(i, cx)| !self.homes[*i] && (x - *cx).abs() <= 84.)
            else {
                return;
            };
            x = pad;
        }
        let to = vec2(x, y(row));
        if to == self.pos {
            return;
        }
        self.idle = 0.;
        let duration = HOP + self.snow * 0.095;
        self.snow = (self.snow - 0.55).max(0.);
        self.facing = d;
        self.jump = Some(Jump {
            from: self.pos,
            to,
            elapsed: 0.,
            duration,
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
            self.set_stage(self.stage + 1);
        }
        self.effect = None;
        if self.lives == 0 {
            self.phase = Phase::Over;
            return;
        }
        self.pos = START;
        self.slide = 0.;
        self.snow = 0.;
        self.idle = 0.;
        self.facing = Direction::Up;
        self.row = 0;
        self.furthest = 0;
        self.crossing_time = 0.;
    }
    fn check_landing(&mut self) {
        if self.row == 10 {
            let i = self
                .weather()
                .pads()
                .iter()
                .position(|&x| x == self.pos.x)
                .unwrap();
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
        if self.row > self.furthest {
            self.score += 25;
            self.furthest = self.row;
        }
    }
    fn traffic(&self) -> bool {
        let p = self.pos;
        let front = self.train_front();
        let along = 600. + (p.x - 600.) * self.train_direction();
        ((p.y - y(5)).abs() < 28. && along > front - TRAIN_LENGTH - 13. && along < front + 13.)
            || self.lanes[..3]
                .iter()
                .any(|lane| (p.y - y(lane.row)).abs() < 26. && lane.overlaps(self.clock, p.x, 12.))
    }
    pub fn step(&mut self) {
        if self.phase == Phase::Paused {
            return;
        }
        self.time += STEP;
        if self.phase != Phase::Playing {
            if self.phase == Phase::Ready {
                self.idle += STEP;
            }
            return;
        }
        // Keep the exact vehicle or gap between logs visible through a loss.
        if !matches!(self.effect, Some(Effect::Crash | Effect::Splash)) {
            let warning = self.warning();
            let striking = matches!(self.lightning(), Some((_, true)));
            self.clock += STEP;
            if !striking && matches!(self.lightning(), Some((_, true))) {
                self.sounds.push(Cue::Thunder);
            }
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
        self.played_ticks += 1;
        self.crossing_time += STEP;
        self.repeat -= STEP;
        if self.jump.is_none() && self.slide == 0. {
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
            self.pos = j.from.lerp(j.to, (j.elapsed / j.duration).min(1.));
            if j.elapsed >= j.duration {
                if Weather::at(self.stage) == Weather::Ice && self.row == j.row {
                    self.slide = (j.to.x - j.from.x).signum() * 32.;
                }
                self.row = j.row;
                self.pos = j.to;
                self.jump = None;
                landed = true;
            }
        } else {
            if self.slide != 0. {
                let dx = self.slide.clamp(-2.5, 2.5);
                self.pos.x = (self.pos.x + dx).clamp(EDGE, 1200. - EDGE);
                self.slide -= dx;
            } else {
                self.idle += STEP;
                if self.weather() == Weather::Snow {
                    self.snow = (self.snow + STEP * 0.23).min(1.);
                }
            }
            if self.row >= 7 {
                let lane = self.lanes[self.row - 4];
                self.pos.x += lane.travel(self.clock) - lane.travel(self.clock - STEP);
            }
        }
        if self.jump.is_none() && (7..=9).contains(&self.row) {
            let lane = self.lanes[self.row - 4];
            let x = self.pos.x;
            let safe = lane
                .objects(self.clock)
                .any(|o| (o.x - x).abs() < o.length * 0.5 - 6. && !o.jaws(x, lane.speed.signum()));
            if !safe
                || !(16. ..=1184.).contains(&x)
                || self
                    .lightning()
                    .is_some_and(|(cx, live)| live && (cx - x).abs() <= 64.)
            {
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
    fn cross_every_weather_at_normal_and_max_speed() {
        // Walk across each verge, then look for a window to hop straight
        // through the next section. Use actual hop times, including snow.
        // After stage 10 the seven weathers and four traffic phases repeat every 28 stages.
        for stage in 1..=37 {
            let mut g = Game::new();
            g.set_stage(stage);
            g.start();
            for (pad, x) in g.weather().pads().into_iter().enumerate() {
                let dx = x - g.pos.x;
                let dir = if dx < 0. { Left } else { Right };
                let stride = if g.weather() == Weather::Ice {
                    92.
                } else {
                    60.
                };
                for _ in 0..(dx.abs() / stride).round() as usize {
                    tap(&mut g, dir);
                    while g.slide != 0. {
                        g.step();
                    }
                }
                for hops in [4, 2, 4] {
                    let mut success = false;
                    for _ in 0..400 {
                        let mut trial = g.clone();
                        for _ in 0..hops {
                            tap(&mut trial, Up);
                            while trial.jump.is_some() {
                                trial.step();
                            }
                            if trial.lives != 3 {
                                break;
                            }
                        }
                        if trial.lives == 3 && trial.row == g.row + hops {
                            g = trial;
                            success = true;
                            break;
                        }
                        advance(&mut g, 12);
                    }
                    assert!(
                        success,
                        "stage {stage} row {} x {} pad {pad}",
                        g.row, g.pos.x
                    );
                }
                assert!(g.homes[pad]);
                advance(&mut g, 190);
            }
            assert_eq!(g.stage, stage + 1);
        }
    }

    #[test]
    fn crocodile_carries_on_its_back_but_bites_at_the_leading_end() {
        for stage in 1..=7 {
            let mut g = Game::new();
            g.set_stage(stage);
            g.start();
            let (lane, croc) = (0..20)
                .find_map(|t| {
                    g.clock = t as f32;
                    g.lanes[3..].iter().find_map(|&l| {
                        l.objects(g.clock)
                            .find(|o| o.croc && (220. ..980.).contains(&o.x))
                            .map(|o| (l, o))
                    })
                })
                .unwrap();
            g.row = lane.row;
            g.pos = vec2(croc.x, y(lane.row));
            g.step();
            assert_eq!(g.effect, None);
            assert!((g.pos.x - croc.x) * lane.speed > 0.);
            g.pos.x += lane.speed.signum() * (croc.length * 0.5 - 22.);
            g.step();
            assert_eq!(g.effect, Some(Effect::Splash));
            assert_eq!(g.lives, 2);
        }
    }

    #[test]
    fn snow_load_slip_gust_and_pause() {
        let mut g = Game::new();
        g.start();
        g.set_stage(5);
        advance(&mut g, 600);
        assert_eq!(g.snow, 1.);
        tap(&mut g, Right);
        assert!(g.jump.is_some() && g.snow < 0.5);
        advance(&mut g, 13);
        g.set_stage(6);
        g.snow = 0.;
        tap(&mut g, Left);
        assert_eq!(g.pos, START);
        g.pause();
        let time = g.time;
        advance(&mut g, 60);
        assert_eq!(g.pos, START);
        assert_eq!(g.time, time);
        g.start();
        advance(&mut g, 20);
        assert_eq!(g.pos.x, START.x - 32.);
        g.set_stage(3);
        g.clock = 1.;
        g.hop(Up);
        assert!(g.jump.unwrap().to.x > g.pos.x + 10.);
    }

    #[test]
    fn storm_warns_before_live_water_and_only_hits_riders_in_range() {
        let mut g = Game::new();
        g.set_stage(7);
        g.start();
        g.clock = 3.;
        assert_eq!(g.lightning(), Some((600., false)));
        g.clock = 4.6;
        assert_eq!(g.lightning(), Some((600., true)));
        g.row = 7;
        g.pos = vec2(600., y(7));
        g.lanes[3].offset = 600. - g.lanes[3].travel(g.clock);
        g.lanes[3].pattern = 0;
        let mut dry = g.clone();
        dry.pos.x += 79.;
        dry.step();
        assert_eq!(dry.effect, None);
        g.step();
        assert_eq!(g.effect, Some(Effect::Splash));
    }

    #[test]
    fn cold_signal_stays_red_until_both_trains_pass() {
        for stage in [4, 11] {
            let mut g = Game::new();
            g.set_stage(stage);
            g.start();
            let mut passes = 0;
            for _ in 0..120 * 9 {
                let before = g.train_front();
                g.step();
                if before < 0. && g.train_front() >= 0. {
                    passes += 1;
                }
                if passes == 1 {
                    assert!(g.warning());
                } else if passes == 2 && !g.warning() {
                    break;
                }
            }
            assert_eq!(passes, 2);
            assert!(!g.warning());
        }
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
        g.pos = vec2(g.weather().pads()[1], y(9));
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
