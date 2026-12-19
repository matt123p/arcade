use glam::{Vec2, vec2};

pub const TOP: usize = 4;
pub const GOAL: f32 = 235.;
pub const START: f32 = 1070.;
const GRAVITY: f32 = 1480.;
const RADIUS: f32 = 16.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
}
#[derive(Clone, Copy, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump: bool,
}

pub fn direction(deck: usize) -> f32 {
    if deck.is_multiple_of(2) { -1. } else { 1. }
}
pub fn height(deck: usize, x: f32) -> f32 {
    702. - deck as f32 * 125. + (x - 600.) * direction(deck) * 0.032
}
pub fn ends(deck: usize) -> (f32, f32) {
    if deck == 0 {
        (64., 1136.)
    } else if direction(deck) < 0. {
        (160., 1136.)
    } else {
        (64., 1040.)
    }
}
pub fn ladders(stage: u32, deck: usize) -> [f32; 2] {
    const ROUTES: [[[f32; 2]; 4]; 4] = [
        [[358., 806.], [528., 907.], [276., 661.], [454., 851.]],
        [[230., 653.], [389., 917.], [551., 781.], [325., 678.]],
        [[475., 937.], [246., 635.], [428., 830.], [580., 952.]],
        [[278., 719.], [514., 835.], [334., 932.], [625., 786.]],
    ];
    ROUTES[(stage as usize - 1) % ROUTES.len()][deck]
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Motion {
    Ground,
    Air(f32),
    Ladder(usize),
}
pub struct Acorn {
    pub pos: Vec2,
    pub angle: f32,
    deck: usize,
    fall: f32,
    jumped: bool,
}
impl Acorn {
    fn new(deck: usize, x: f32) -> Self {
        Self {
            pos: vec2(x, height(deck, x) - RADIUS),
            angle: x / RADIUS,
            deck,
            fall: 0.,
            jumped: false,
        }
    }
    fn step(&mut self, dt: f32, speed: f32) -> bool {
        let d = direction(self.deck);
        self.angle += d * speed * dt / RADIUS;
        if self.fall > 0. {
            self.fall += GRAVITY * dt;
            self.pos.y += self.fall * dt;
            if self.deck == 0 {
                return self.pos.y < 748.;
            }
            let landing = height(self.deck - 1, self.pos.x) - RADIUS;
            if self.pos.y >= landing {
                self.deck -= 1;
                self.pos.y = landing;
                self.fall = 0.;
                self.jumped = false;
            }
        } else {
            self.pos.x += speed * d * dt;
            self.pos.y = height(self.deck, self.pos.x) - RADIUS;
            let (left, right) = ends(self.deck);
            if self.pos.x < left - 10. || self.pos.x > right + 10. {
                self.fall = 1.;
            }
        }
        true
    }
}
#[derive(Clone, Copy)]
pub enum Cue {
    Jump,
    Collect,
    Hurt,
    Clear,
    Dodge,
}
pub struct Game {
    pub phase: Phase,
    pub time: f32,
    pub elapsed: f32,
    pub stage: u32,
    pub score: u32,
    pub lives: u8,
    pub input: Input,
    pub hero: Vec2,
    pub facing: f32,
    pub stride: f32,
    pub nuts: Vec<Acorn>,
    pub carrots: Vec<Vec2>,
    pub immune: f32,
    pub next_nut: f32,
    pub clear: f32,
    pub sounds: Vec<Cue>,
    motion: Motion,
    deck: usize,
    highest: usize,
    jump_buffer: f32,
}

impl Game {
    pub fn new() -> Self {
        let mut g = Self {
            phase: Phase::Ready,
            time: 0.,
            elapsed: 0.,
            stage: 1,
            score: 0,
            lives: 3,
            input: Input::default(),
            hero: Vec2::ZERO,
            facing: -1.,
            stride: 0.,
            nuts: vec![],
            carrots: vec![],
            immune: 0.,
            next_nut: 0.,
            clear: 0.,
            sounds: vec![],
            motion: Motion::Ground,
            deck: 0,
            highest: 0,
            jump_buffer: 0.,
        };
        g.setup();
        g
    }
    fn setup(&mut self) {
        self.deck = 0;
        self.highest = 0;
        self.motion = Motion::Ground;
        self.hero = vec2(START, height(0, START));
        self.stride = 0.;
        self.facing = -1.;
        self.jump_buffer = 0.;
        self.immune = 0.;
        self.elapsed = 0.;
        self.next_nut = 1.55;
        self.nuts = vec![
            Acorn::new(1, 816.),
            Acorn::new(2, 493.),
            Acorn::new(3, 269.),
            Acorn::new(4, 664.),
        ];
        self.carrots.clear();
        for deck in 0..=TOP {
            let x = [554., 204., 954., 413., 551.][deck];
            self.carrots.push(vec2(x, height(deck, x) - 28.));
        }
    }
    pub fn climbing(&self) -> bool {
        matches!(self.motion, Motion::Ladder(_))
    }
    pub fn airborne(&self) -> bool {
        matches!(self.motion, Motion::Air(_))
    }
    pub fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
        }
        self.input = Input::default();
        self.jump_buffer = 0.;
    }
    pub fn start(&mut self) {
        if self.phase == Phase::Over {
            *self = Self::new();
        }
        self.phase = Phase::Playing;
    }
    fn enter_ladder(&mut self, dy: f32) {
        let lower = if dy < 0. && self.deck < TOP {
            self.deck
        } else if dy > 0. && self.deck > 0 {
            self.deck - 1
        } else {
            return;
        };
        for x in ladders(self.stage, lower) {
            if (x - self.hero.x).abs() < 24. {
                self.hero.x = x;
                self.motion = Motion::Ladder(lower);
                break;
            }
        }
    }
    fn move_hero(&mut self, dt: f32) {
        let input = self.input;
        let dx = (input.right as i8 - input.left as i8) as f32;
        let dy = (input.down as i8 - input.up as i8) as f32;
        self.jump_buffer = if input.jump {
            0.11
        } else {
            self.jump_buffer - dt
        };
        self.input.jump = false;
        if self.motion == Motion::Ground {
            if self.jump_buffer > 0. {
                self.motion = Motion::Air(-470.);
                self.jump_buffer = 0.;
                self.sounds.push(Cue::Jump);
            } else if dy != 0. {
                self.enter_ladder(dy);
            }
        }
        if let Motion::Ladder(lower) = self.motion {
            self.hero.y += dy * dt * 181.;
            self.stride += dy * dt * 15.;
            let top = height(lower + 1, self.hero.x);
            let bottom = height(lower, self.hero.x);
            if self.hero.y <= top || self.hero.y >= bottom {
                self.deck = if self.hero.y <= top { lower + 1 } else { lower };
                self.hero.y = height(self.deck, self.hero.x);
                self.motion = Motion::Ground;
                if self.deck > self.highest {
                    self.highest = self.deck;
                    self.score += 100;
                    self.sounds.push(Cue::Collect);
                }
            }
            return;
        }
        if dx != 0. {
            self.facing = dx;
            self.stride += dt * 16.;
        } else {
            self.stride = 0.;
        }
        self.hero.x = (self.hero.x + dx * dt * 272.).clamp(74., 1126.);
        let (left, right) = ends(self.deck);
        if self.deck > 0 && (self.hero.x < left - 5. || self.hero.x > right + 5.) {
            self.deck -= 1;
            if self.motion == Motion::Ground {
                self.motion = Motion::Air(0.);
            }
        }
        let floor = height(self.deck, self.hero.x);
        if let Motion::Air(mut vy) = self.motion {
            vy += GRAVITY * dt;
            self.hero.y += vy * dt;
            if vy > 0. && self.hero.y >= floor {
                self.motion = Motion::Ground;
                self.hero.y = floor;
            } else {
                self.motion = Motion::Air(vy);
            }
        } else {
            self.hero.y = floor;
        }
    }
    fn hazards(&mut self, dt: f32) {
        let level = (self.stage - 1).min(10) as f32;
        self.next_nut -= dt;
        if self.next_nut <= 0. {
            self.nuts.push(Acorn::new(TOP, 1010.));
            self.next_nut = 2.95 - level * 0.145;
        }
        self.nuts.retain_mut(|nut| nut.step(dt, 176. + level * 16.));
        self.immune = (self.immune - dt).max(0.);
        for nut in &mut self.nuts {
            let delta = nut.pos - self.hero;
            if self.immune <= 0. && delta.x.abs() < 26. && (-50. ..12.).contains(&delta.y) {
                self.sounds.push(Cue::Hurt);
                self.lives -= 1;
                if self.lives == 0 {
                    self.phase = Phase::Over;
                    return;
                }
                self.immune = 2.1;
                break;
            }
            if !nut.jumped
                && self.immune <= 0.
                && nut.deck == self.deck
                && nut.fall == 0.
                && matches!(self.motion, Motion::Air(_))
                && delta.x.abs() < 6.
                && delta.y > 12.
            {
                nut.jumped = true;
                self.score += 75;
                self.sounds.push(Cue::Dodge);
            }
        }
    }
    pub fn step(&mut self, dt: f32) {
        if self.phase == Phase::Paused {
            return;
        }
        self.time += dt;
        if self.phase != Phase::Playing {
            return;
        }
        if self.clear > 0. {
            self.clear = (self.clear - dt).max(0.);
            if self.clear == 0. {
                self.stage += 1;
                self.setup();
            }
            return;
        }
        self.elapsed += dt;
        self.move_hero(dt);
        self.hazards(dt);
        if self.phase == Phase::Over {
            return;
        }
        self.carrots.retain(|p| {
            if (*p - self.hero + vec2(0., 21.)).length() < 34. {
                self.score += 200;
                self.sounds.push(Cue::Collect);
                false
            } else {
                true
            }
        });
        if self.deck == TOP && self.motion == Motion::Ground && (self.hero.x - GOAL).abs() < 40. {
            self.score += 500 + 1000u32.saturating_sub(self.elapsed as u32 * 20);
            self.clear = 1.65;
            self.sounds.push(Cue::Clear);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::STEP;
    use super::*;
    #[test]
    fn every_layout_has_a_playable_route_with_rolling_acorns() {
        for stage in 1..=4 {
            let mut g = Game::new();
            g.stage = stage;
            g.start();
            for _ in 0..1800 {
                let target = if g.deck < TOP {
                    ladders(stage, g.deck)[[1, 0, 0, 0][g.deck]]
                } else {
                    GOAL
                };
                let delta = target - g.hero.x;
                g.input.left = delta < -1.;
                g.input.right = delta > 1.;
                g.input.up = g.deck < TOP && delta.abs() < 18.;
                if g.motion == Motion::Ground {
                    g.input.jump = g.nuts.iter().any(|n| {
                        let approach = delta.signum() * 272.
                            - direction(g.deck) * (176. + (stage - 1) as f32 * 16.);
                        n.deck == g.deck
                            && (0.21..0.28).contains(&((n.pos.x - g.hero.x) / approach))
                    });
                }
                g.step(STEP);
                if g.clear > 0. {
                    break;
                }
            }
            assert!(
                g.clear > 0.,
                "stage {stage}, deck {}, position {:?}, lives {}",
                g.deck,
                g.hero,
                g.lives
            );
            assert!(g.score >= 900);
            g.input = Input::default();
            for _ in 0..205 {
                g.step(STEP);
            }
            assert_eq!(g.stage, stage + 1);
            assert_eq!(g.deck, 0);
            assert_eq!(g.carrots.len(), 5);
        }
    }
    #[test]
    fn acorns_drop_reverse_and_leave_the_screen() {
        let mut a = Acorn::new(TOP, 1010.);
        let mut decks = vec![TOP];
        for _ in 0..4000 {
            if !a.step(STEP, 180.) {
                break;
            }
            if decks.last() != Some(&a.deck) {
                decks.push(a.deck);
            }
        }
        assert_eq!(decks, [4, 3, 2, 1, 0]);
        assert!(a.pos.y >= 748.);
    }
    #[test]
    fn no_farming_ladder_points_and_pause_freezes_motion() {
        let mut g = Game::new();
        g.start();
        g.nuts.clear();
        g.next_nut = 12.;
        g.hero.x = ladders(1, 0)[0];
        g.hero.y = height(0, g.hero.x);
        for up in [true, false, true] {
            g.input.up = up;
            g.input.down = !up;
            for _ in 0..110 {
                g.step(STEP);
            }
            assert_eq!(g.deck, up as usize);
            assert_eq!(g.score, 100);
        }
        g.pause();
        let pos = g.hero;
        let time = g.time;
        g.step(STEP);
        assert_eq!(g.hero, pos);
        assert_eq!(g.time, time);
    }
    #[test]
    fn clearing_an_acorn_awards_points_and_lands_on_slope() {
        let mut g = Game::new();
        g.start();
        g.hero = vec2(600., height(0, 600.));
        g.carrots.clear();
        g.nuts = vec![Acorn::new(0, 653.)];
        g.input.jump = true;
        for _ in 0..100 {
            g.step(STEP);
        }
        assert_eq!(g.score, 75);
        assert_eq!(g.lives, 3);
        assert_eq!(g.motion, Motion::Ground);
        assert_eq!(g.hero.y, height(0, g.hero.x));
    }
}
