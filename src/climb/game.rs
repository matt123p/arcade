use super::levels::{Level, Power, Trap, stage_level};
use crate::impact::Impact;
use glam::{Vec2, vec2};

const GRAVITY: f32 = 1480.;
const RADIUS: f32 = 16.;

pub use crate::stage_ui::Phase;
#[derive(Clone, Copy, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump: bool,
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
    toss: f32,
    jumped: bool,
    pub golden: bool,
}
impl Acorn {
    fn new(level: &Level, deck: usize, x: f32, golden: bool) -> Self {
        Self {
            pos: vec2(x, level.rows[deck].height(x) - RADIUS),
            angle: x / RADIUS,
            deck,
            fall: 0.,
            toss: 0.,
            jumped: false,
            golden,
        }
    }
    pub fn thrown(level: &Level, golden: bool) -> Self {
        let mut nut = Self::new(level, level.top(), level.release(), golden);
        nut.angle = 0.;
        nut.toss = 0.30;
        nut.pos.y -= nut.lift();
        nut
    }
    // Ballistic height above the sloping branch, measured backwards from landing.
    fn lift(&self) -> f32 {
        self.toss * (330. - 0.5 * GRAVITY * self.toss)
    }
    fn step(&mut self, dt: f32, speed: f32, level: &Level) -> bool {
        let row = level.rows[self.deck];
        let travel = row.direction() * speed * dt * if self.golden { 1.16 } else { 1. };
        self.angle += travel / RADIUS;
        if self.fall > 0. {
            self.fall += GRAVITY * dt;
            self.pos.y += self.fall * dt;
            if self.deck == 0 {
                return self.pos.y < 748.;
            }
            let below = level.rows[self.deck - 1];
            let landing = below.height(self.pos.x) - RADIUS;
            if self.pos.y >= landing {
                self.deck -= 1;
                self.jumped = false;
                if below.supports(self.pos.x) {
                    self.pos.y = landing;
                    self.fall = 0.;
                }
            }
        } else {
            self.pos.x += travel;
            self.pos.y = row.height(self.pos.x) - RADIUS;
            if self.toss > 0. {
                self.toss = (self.toss - dt).max(0.);
                self.pos.y -= self.lift();
            } else if self.golden
                && let Some((a, b)) = row.gap
                && (a..b).contains(&self.pos.x)
            {
                let t = (self.pos.x - a) / (b - a);
                self.pos.y -= 4. * t * (1. - t) * 36.;
            } else if !row.supports(self.pos.x) {
                self.fall = 1.;
            }
        }
        true
    }
}
#[derive(Clone, Copy)]
pub enum Cue {
    Jump,
    Bounce,
    Collect,
    Hurt,
    Clear,
    Dodge,
}
pub const BOOST_TIME: f32 = 6.;
pub struct Game {
    pub pickup: Option<Vec2>,
    pub boost: f32,
    pub pops: Vec<(Vec2, f32)>,
    pub ricochets: Vec<(Vec2, Vec2, bool)>,
    pub shield: Vec2,
    pub warp: f32,
    pub phase: Phase,
    pub time: f32,
    pub elapsed: f32,
    pub stage: u32,
    pub level: &'static Level,
    wave: u32,
    pub score: u32,
    pub(super) played_ticks: u32,
    pub lives: u8,
    pub input: Input,
    pub hero: Vec2,
    pub facing: f32,
    pub stride: f32,
    pub nuts: Vec<Acorn>,
    pub prizes: Vec<Vec2>,
    pub immune: f32,
    pub hit: Option<Impact<Vec2>>,
    pub next_nut: f32,
    pub since_throw: f32,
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
            pickup: None,
            boost: 0.,
            pops: vec![],
            ricochets: vec![],
            shield: Vec2::NEG_Y,
            warp: 0.,
            time: 0.,
            elapsed: 0.,
            stage: 1,
            level: stage_level(1),
            wave: 0,
            score: 0,
            played_ticks: 0,
            lives: 3,
            input: Input::default(),
            hero: Vec2::ZERO,
            facing: -1.,
            stride: 0.,
            nuts: vec![],
            prizes: vec![],
            immune: 0.,
            hit: None,
            next_nut: 0.,
            since_throw: 0.,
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
    pub(super) fn setup(&mut self) {
        self.level = stage_level(self.stage);
        let level = self.level;
        self.wave = 0;
        self.deck = 0;
        self.highest = 0;
        self.motion = Motion::Ground;
        self.hero = vec2(level.start, level.rows[0].height(level.start));
        self.stride = 0.;
        self.facing = (600. - self.hero.x).signum();
        self.jump_buffer = 0.;
        self.immune = 0.;
        self.elapsed = 0.;
        self.next_nut = 1.25;
        self.since_throw = 1.;
        self.nuts.clear();
        self.prizes.clear();
        let (_, branch, x) = level.boost;
        self.pickup = Some(vec2(x, level.rows[branch].height(x) - 32.));
        self.boost = 0.;
        self.warp = 0.;
        self.pops.clear();
        self.ricochets.clear();
        for (deck, row) in level.rows.iter().enumerate() {
            if deck > 0 {
                let t = if deck == 1 {
                    0.12
                } else if deck % 2 == 0 {
                    0.35
                } else {
                    0.68
                };
                let mut x = row.left + (row.right - row.left) * t;
                if !row.supports(x) {
                    x = row.left + 80.;
                }
                self.nuts
                    .push(Acorn::new(level, deck, x, self.stage >= 3 && deck % 3 == 0));
            }
            self.prizes
                .push(vec2(row.prize, row.height(row.prize) - 28.));
        }
    }
    fn reached(&mut self, deck: usize) {
        self.deck = deck;
        self.motion = Motion::Ground;
        self.hero.y = self.level.rows[deck].height(self.hero.x);
        if deck > self.highest {
            self.highest = deck;
            self.score += 100;
            self.sounds.push(Cue::Collect);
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
    pub(super) fn demo_input(&mut self) {
        let target = self.level.rows[self.deck]
            .ladders
            .iter()
            .min_by_key(|&&x| (self.hero.x - x).abs() as i32)
            .copied()
            .unwrap_or(600.);
        self.input.left = self.hero.x > target + 10.;
        self.input.right = self.hero.x < target - 10.;
        self.input.up = true;
        self.input.jump = self.motion == Motion::Ground
            && self.nuts.iter().any(|n| {
                (n.pos.y - self.hero.y).abs() < 36. && (n.pos.x - self.hero.x).abs() < 78.
            });
    }
    fn enter_ladder(&mut self, dy: f32) {
        let lower = if dy < 0. && self.deck < self.level.top() {
            self.deck
        } else if dy > 0. && self.deck > 0 {
            self.deck - 1
        } else {
            return;
        };
        for &x in self.level.rows[lower].ladders {
            if (x - self.hero.x).abs() < 24. {
                self.hero.x = x;
                self.motion = Motion::Ladder(lower);
                break;
            }
        }
    }
    pub fn powered(&self, power: Power) -> bool {
        self.boost > 0. && self.level.boost.0 == power
    }
    pub fn ear_offset(&self, side: f32) -> Vec2 {
        vec2(
            side * 9.,
            -60. + side
                * if self.airborne() {
                    5.
                } else {
                    self.stride.sin() * 2.
                },
        )
    }
    fn touches(&self, delta: Vec2) -> bool {
        (delta.x.abs() < 26. && (-50. ..12.).contains(&delta.y))
            || [-1., 1.].into_iter().any(|side| {
                let d = delta - self.ear_offset(side);
                vec2(d.x, d.y - d.y.clamp(-8., 8.)).length_squared() < (RADIUS + 5.).powi(2)
            })
    }
    pub fn beetle(&self) -> Option<(Vec2, f32)> {
        let Trap::Beetle(i, a, b) = self.level.trap? else {
            return None;
        };
        let width = b - a;
        let u = (self.elapsed * 365.) % (2. * width);
        let x = a + width - (u - width).abs();
        Some((
            vec2(x, self.level.rows[i].height(x) - 14.),
            if u < width { 1. } else { -1. },
        ))
    }
    fn hurt(&mut self, pos: Vec2) {
        self.sounds.push(Cue::Hurt);
        self.lives -= 1;
        self.hit = Some(Impact::new(pos, self.lives == 0));
        self.jump_buffer = 0.;
        self.boost = 0.;
    }
    fn move_hero(&mut self, dt: f32) {
        let input = self.input;
        let pace = if self.powered(Power::Snack) { 1.36 } else { 1. };
        let dx = (input.right as i8 - input.left as i8) as f32;
        let dy = (input.down as i8 - input.up as i8) as f32;
        self.jump_buffer = if input.jump {
            0.11
        } else {
            self.jump_buffer - dt
        };
        self.input.jump = false;
        // Give a held climb direction priority over the next balloon jump.
        if self.motion == Motion::Ground && dy != 0. && self.jump_buffer <= 0. {
            self.enter_ladder(dy);
        }
        if self.motion == Motion::Ground {
            let jump = self.jump_buffer > 0. || self.powered(Power::Balloon);
            if (jump || dy < 0.)
                && let Some(x) = self.level.rows[self.deck].spring
                && (x - self.hero.x).abs() < 29.
            {
                self.hero.x = x;
                self.deck += 1;
                let rise = self.hero.y - self.level.rows[self.deck].height(x) + 38.;
                self.motion = Motion::Air(-(2. * GRAVITY * rise).sqrt());
                self.jump_buffer = 0.;
                self.sounds.push(Cue::Bounce);
            } else if jump {
                self.motion = Motion::Air(-470.);
                self.jump_buffer = 0.;
                self.sounds.push(Cue::Jump);
            }
        }
        if let Motion::Ladder(lower) = self.motion {
            self.hero.y += dy * dt * pace * 181.;
            self.stride += dy * dt * 15.;
            let top = self.level.rows[lower + 1].height(self.hero.x);
            let bottom = self.level.rows[lower].height(self.hero.x);
            if self.hero.y <= top || self.hero.y >= bottom {
                self.reached(if self.hero.y <= top { lower + 1 } else { lower });
            }
            return;
        }
        if dx != 0. {
            self.facing = dx;
            self.stride += dt * 16.;
        } else {
            self.stride = 0.;
        }
        // A mushroom carries the rabbit vertically through the branch above.
        // Allow steering again once the rabbit clears the landing.
        let rising_through = matches!(self.motion, Motion::Air(v) if v < 0.)
            && self.hero.y > self.level.rows[self.deck].height(self.hero.x);
        if !rising_through {
            self.hero.x = (self.hero.x + dx * dt * pace * 272.).clamp(74., 1126.);
        }
        let row = self.level.rows[self.deck];
        if self.motion == Motion::Ground && !row.supports(self.hero.x) {
            self.motion = Motion::Air(0.);
        }
        let floor = row.height(self.hero.x);
        if let Motion::Air(mut vy) = self.motion {
            vy += GRAVITY * dt;
            self.hero.y += vy * dt;
            self.motion = Motion::Air(vy);
            // Only check support on descent. Jumping across a gap must not
            // commit the rabbit to the floor below while still in the air.
            if vy > 0. && self.hero.y >= floor {
                if row.supports(self.hero.x) {
                    self.reached(self.deck);
                } else {
                    self.deck = self.deck.saturating_sub(1);
                }
            }
        } else {
            self.hero.y = floor;
        }
    }
    fn speed(&self) -> f32 {
        202. + (self.stage - 1).min(10) as f32 * 12.
    }
    pub fn next_golden(&self) -> bool {
        self.stage >= 2 && self.wave % 3 == 1
    }
    fn hazards(&mut self, dt: f32) {
        let level = self.level;
        let speed = self.speed();
        self.since_throw += dt;
        self.next_nut -= dt;
        if self.next_nut <= 0. {
            self.nuts.push(Acorn::thrown(level, self.next_golden()));
            self.since_throw = 0.;
            let cadence = 2.35 - (self.stage - 1).min(10) as f32 * 0.09;
            self.next_nut = cadence * [1., 0.83, 1.14, 0.94][self.wave as usize % 4];
            self.wave += 1;
        }
        self.nuts.retain_mut(|nut| nut.step(dt, speed, level));
        self.immune = (self.immune - dt).max(0.);
        if self.immune <= 0.
            && let Some((p, _)) = self.beetle()
            && self.touches(p - self.hero)
        {
            self.hurt(p);
            return;
        }
        if self.powered(Power::Balloon) {
            return;
        }
        if self.powered(Power::Umbrella) {
            let center = self.hero - vec2(0., 37.);
            let mut nearest = Vec2::NEG_Y * 110.;
            self.nuts.retain(|nut| {
                let d = nut.pos - center;
                if d.length_squared() < nearest.length_squared() {
                    nearest = d;
                }
                if d.length_squared() > 60. * 60. {
                    return true;
                }
                let dir = if d.x.abs() < 1. {
                    self.facing
                } else {
                    d.x.signum()
                };
                self.ricochets
                    .push((nut.pos, vec2(dir * 315., -385.), nut.golden));
                self.sounds.push(Cue::Bounce);
                false
            });
            // Keep the canopy above or beside the rabbit, even mid-jump.
            nearest.y = nearest.y.min(-2.);
            self.shield = self
                .shield
                .lerp(nearest.normalize_or(Vec2::NEG_Y), dt * 20.)
                .normalize_or(Vec2::NEG_Y);
            return;
        }
        for i in 0..self.nuts.len() {
            let pos = self.nuts[i].pos;
            let delta = pos - self.hero;
            if self.immune <= 0. && self.touches(delta) {
                self.hurt(pos);
                return;
            }
            let nut = &mut self.nuts[i];
            if !nut.jumped
                && self.immune <= 0.
                && nut.deck == self.deck
                && nut.fall == 0.
                && nut.toss == 0.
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
        if let Some(hit) = &mut self.hit {
            self.input.jump = false;
            if hit.advance(dt) {
                self.hit = None;
                if self.lives == 0 {
                    self.phase = Phase::Over;
                } else {
                    self.immune = 1.35;
                }
            }
            return;
        }
        self.pops.retain_mut(|(_, age)| {
            *age += dt;
            *age < 0.55
        });
        self.ricochets.retain_mut(|(p, v, _)| {
            v.y += GRAVITY * dt;
            *p += *v * dt;
            p.y < 760. && v.y < 385.
        });
        if self.warp > 0. {
            self.warp = (self.warp - dt).max(0.);
            if self.warp == 0. {
                self.hero.x = self.level.start;
                self.reached(0);
                self.immune = 1.35;
                self.jump_buffer = 0.;
                self.input.jump = false;
            }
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
        self.played_ticks += 1;
        self.elapsed += dt;
        self.move_hero(dt);
        self.boost = (self.boost - dt).max(0.);
        if let Some(Trap::Pipe(i, x)) = self.level.trap
            && self.deck == i
            && self.motion == Motion::Ground
            && (self.hero.x - x).abs() < 20.
        {
            self.warp = 0.42;
            self.boost = 0.;
            self.sounds.push(Cue::Bounce);
            return;
        }
        if let Some(p) = self.pickup
            && self.deck == self.level.boost.1
            && p.distance(self.hero - vec2(0., 21.)) < 34.
        {
            self.pickup = None;
            self.boost = BOOST_TIME;
            self.shield = Vec2::NEG_Y;
            self.sounds.push(Cue::Collect);
        }
        self.hazards(dt);
        if self.hit.is_some() {
            return;
        }
        self.prizes.retain(|p| {
            if (*p - self.hero + vec2(0., 21.)).length() < 34. {
                self.pops.push((*p, 0.));
                self.score += 200;
                self.sounds.push(Cue::Collect);
                false
            } else {
                true
            }
        });
        if self.deck == self.level.top()
            && self.motion == Motion::Ground
            && (self.hero.x - self.level.goal).abs() < 40.
        {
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
    fn isolated(stage: u32) -> Game {
        let mut g = Game::new();
        g.stage = stage;
        g.setup();
        g.start();
        g.nuts.clear();
        g.next_nut = 20.;
        g
    }

    #[test]
    fn ears_follow_air_pose_and_leave_space_beside_the_head() {
        let mut g = isolated(1);
        g.motion = Motion::Air(0.);
        assert!(g.touches(vec2(-9., -93.)));
        assert!(!g.touches(vec2(9., -93.)));
        assert!(!g.touches(vec2(33., -69.)));
        for side in [-1., 1.] {
            let mut g = isolated(1);
            let mut nut = Acorn::new(g.level, 1, g.hero.x + side * 9., false);
            nut.fall = 30.;
            nut.pos.y = g.hero.y - 85.;
            g.nuts.push(nut);
            g.step(STEP);
            assert_eq!(g.lives, 2);
        }
    }
    #[test]
    fn pickups_are_reachable_above_the_start() {
        for stage in 1..=super::super::levels::LEVELS.len() as u32 {
            let mut g = isolated(stage);
            let (_, branch, x) = g.level.boost;
            assert!(branch > 0);
            let row = g.level.rows[branch];
            assert!(row.supports(x - 25.) && row.supports(x + 25.));
            g.hero.x = x;
            g.reached(branch);
            g.step(STEP);
            assert_eq!(g.boost, BOOST_TIME, "stage {stage}");
        }
    }

    #[test]
    fn powers_activate_once_and_expire() {
        for stage in [1, 2, 4] {
            let mut g = isolated(stage);
            g.hero.x = g.pickup.unwrap().x;
            g.reached(g.level.boost.1);
            g.step(STEP);
            assert!(g.pickup.is_none());
            assert_eq!(g.boost, BOOST_TIME);
            g.pause();
            g.step(1.);
            assert_eq!(g.boost, BOOST_TIME);
            g.start();
            if stage == 2 {
                let x = g.hero.x;
                g.input.right = true;
                g.step(STEP);
                assert!(g.hero.x - x > 3.);
            } else {
                g.nuts.push(Acorn::new(g.level, g.deck, g.hero.x, false));
                g.step(STEP);
                assert_eq!(g.lives, 3);
                assert_eq!(g.ricochets.len(), usize::from(stage == 1));
                if stage == 4 {
                    assert!(g.airborne());
                    for _ in 0..85 {
                        g.step(STEP);
                    }
                    assert_eq!(
                        g.sounds
                            .iter()
                            .filter(|cue| matches!(cue, Cue::Jump))
                            .count(),
                        2
                    );
                    assert!(matches!(g.motion, Motion::Air(v) if v < 0.));
                }
            }
            g.nuts.clear();
            g.input = Input::default();
            for _ in 0..730 {
                g.step(STEP);
            }
            assert_eq!(g.boost, 0.);
        }
    }
    #[test]
    fn balloon_allows_climbing_and_stops_after_expiry() {
        let mut g = isolated(4);
        g.hero.x = g.level.rows[0].ladders[0];
        g.reached(0);
        g.boost = BOOST_TIME;
        g.input.up = true;
        g.step(STEP);
        assert!(g.climbing());
        while g.climbing() {
            g.step(STEP);
        }
        assert_eq!(g.deck, 1);
        g.input = Input::default();
        g.boost = STEP;
        g.step(STEP);
        assert!(g.airborne());
        for _ in 0..100 {
            g.step(STEP);
        }
        assert_eq!(g.motion, Motion::Ground);
    }
    #[test]
    fn pipe_preserves_progress_and_beetle_costs_one_life() {
        let mut g = isolated(2);
        g.hero.x = 766.;
        g.reached(2);
        for _ in 0..60 {
            g.step(STEP);
        }
        assert_eq!(g.deck, 0);
        assert_eq!(g.hero.x, g.level.start);
        assert_eq!(g.lives, 3);
        g.reached(2);
        assert_eq!(g.score, 100);
        let mut g = isolated(3);
        g.hero.x = g.beetle().unwrap().0.x;
        g.reached(1);
        g.step(STEP);
        assert_eq!(g.lives, 2);
        assert!(g.hit.is_some());
    }
    #[test]
    fn pickup_animates_once_and_freezes_on_pause() {
        let mut g = isolated(1);
        g.hero.x = g.prizes[0].x;
        g.reached(0);
        g.step(STEP);
        g.pause();
        g.step(1.);
        assert_eq!(g.pops.len(), 1);
        g.start();
        for _ in 0..75 {
            g.step(STEP);
        }
        assert!(g.pops.is_empty());
        assert_eq!(g.score, 200);
    }
    fn play_stage(stage: u32, delay: usize) -> Game {
        let mut g = Game::new();
        g.stage = stage;
        g.setup();
        g.start();
        for frame in 0..4200 {
            if frame >= delay {
                let row = g.level.rows[g.deck];
                let target =
                    row.spring
                        .or_else(|| {
                            row.ladders.iter().copied().min_by(|a, b| {
                                (a - g.hero.x).abs().total_cmp(&(b - g.hero.x).abs())
                            })
                        })
                        .unwrap_or(g.level.goal);
                let delta = target - g.hero.x;
                g.input.left = delta < -2.;
                g.input.right = delta > 2.;
                g.input.up = g.deck < g.level.top() && delta.abs() < 18.;
                if g.motion == Motion::Ground && !g.input.up {
                    let pipe = match g.level.trap {
                        Some(Trap::Pipe(i, x)) if i == g.deck => Some((x - 20., x + 20.)),
                        _ => None,
                    };
                    let beetle = g.beetle().is_some_and(|(p, dir)| {
                        (p.y - row.height(p.x)).abs() < 25.
                            && (0.12..0.25).contains(
                                &((p.x - g.hero.x) / (delta.signum() * 272. - dir * 365.)),
                            )
                    });
                    let gap_distance = match row.gap.or(pipe) {
                        Some((a, b)) if g.hero.x < a && target > b => a - g.hero.x,
                        Some((a, b)) if g.hero.x > b && target < a => g.hero.x - b,
                        _ => f32::INFINITY,
                    };
                    g.input.jump = beetle
                        || gap_distance < 42.
                        || (g.boost == 0.
                            && gap_distance > 174.
                            && g.nuts.iter().any(|n| {
                                let approach = delta.signum() * 272.
                                    - row.direction()
                                        * g.speed()
                                        * if n.golden { 1.16 } else { 1. };
                                n.deck == g.deck
                                    && n.fall == 0.
                                    && (0.21..0.28).contains(&((n.pos.x - g.hero.x) / approach))
                            }));
                }
            }
            g.step(STEP);
            if g.clear > 0. || g.phase == Phase::Over {
                break;
            }
        }
        g
    }
    #[test]
    fn every_layout_has_a_playable_route_with_rolling_acorns() {
        let layouts = super::super::levels::LEVELS.len() as u32;
        for stage in 1..=2 * layouts {
            // Vary departure time, keeping the acorns moving. Require a
            // damage-free route on every layout and a clear on the faster lap.
            let mut g = (0..1200)
                .step_by(3)
                .map(|delay| play_stage(stage, delay))
                .find(|g| g.clear > 0. && (stage > layouts || g.lives == 3))
                .unwrap_or_else(|| panic!("no clear on stage {stage}"));
            assert!(g.score >= 900);
            g.input = Input::default();
            for _ in 0..205 {
                g.step(STEP);
            }
            assert_eq!(g.stage, stage + 1);
            assert_eq!(g.deck, 0);
            assert_eq!(g.prizes.len(), g.level.rows.len());
        }
    }

    #[test]
    fn every_climb_has_a_solid_landing() {
        for level in &super::super::levels::LEVELS {
            assert!(level.rows[0].supports(level.start));
            assert!(level.rows[level.top()].supports(level.goal));
            for (i, row) in level.rows.iter().enumerate() {
                assert!(row.supports(row.prize));
                for x in row.ladders.iter().copied().chain(row.spring) {
                    assert!(
                        row.supports(x) && level.rows[i + 1].supports(x),
                        "{}",
                        level.name
                    );
                }
            }
        }
    }

    #[test]
    fn throws_leave_the_paw_then_land_on_the_top_branch_in_both_directions() {
        for stage in 1..=8 {
            let mut g = Game::new();
            g.stage = stage;
            g.setup();
            g.start();
            g.nuts.clear();
            g.wave = 1;
            g.next_nut = STEP;
            let release = Acorn::thrown(g.level, g.next_golden());
            let roof = g.level.rows[g.level.top()];
            g.step(STEP);
            assert_eq!(g.nuts.len(), 1);
            assert_eq!(g.nuts[0].golden, stage >= 2);
            assert!(g.nuts[0].pos.distance(release.pos) < 4.);
            assert!(g.nuts[0].pos.y < release.pos.y);
            g.pause();
            let pos = g.nuts[0].pos;
            g.step(0.5);
            assert_eq!(g.nuts[0].pos, pos);
            assert_eq!(g.since_throw, 0.);
            g.start();
            for _ in 0..40 {
                g.step(STEP);
            }
            let a = &g.nuts[0];
            assert!((a.pos.x - release.pos.x) * roof.direction() > 60.);
            assert_eq!(a.pos.y, roof.height(a.pos.x) - RADIUS);
            assert_eq!(a.toss, 0.);
        }
    }

    #[test]
    fn golden_acorns_jump_the_same_gap_that_drops_normal_acorns() {
        let level = stage_level(2);
        for golden in [false, true] {
            let mut nut = Acorn::new(level, 1, 780., golden);
            for _ in 0..90 {
                nut.step(STEP, 214., level);
            }
            assert_eq!(nut.deck, usize::from(golden));
            assert!(nut.pos.x < 676. || !golden);
        }
    }

    #[test]
    fn a_running_jump_clears_the_gap_but_walking_drops_a_deck() {
        for jump in [false, true] {
            let mut g = Game::new();
            g.stage = 2;
            g.setup();
            g.hero.x = 636.;
            g.reached(1);
            g.input.right = true;
            g.input.jump = jump;
            for _ in 0..96 {
                g.move_hero(STEP);
            }
            assert_eq!(g.deck, usize::from(jump));
            assert_eq!(g.motion, Motion::Ground);
        }
    }
    #[test]
    fn mushroom_launches_to_the_next_deck_with_jump_or_up() {
        for jump in [false, true] {
            let mut g = Game::new();
            g.stage = 3;
            g.setup();
            g.hero.x = g.level.rows[0].spring.unwrap();
            g.reached(0);
            g.input.jump = jump;
            g.input.up = !jump;
            for _ in 0..120 {
                g.move_hero(STEP);
            }
            assert_eq!(g.deck, 1);
            assert_eq!(g.motion, Motion::Ground);
            assert_eq!(g.score, 100);
        }
    }
    #[test]
    fn acorns_drop_reverse_and_leave_the_screen() {
        let mut a = Acorn::new(stage_level(1), 4, 1010., false);
        let mut decks = vec![4];
        for _ in 0..4000 {
            if !a.step(STEP, 180., stage_level(1)) {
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
        g.hero.x = g.level.rows[0].ladders[0];
        g.hero.y = g.level.rows[0].height(g.hero.x);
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
    fn hit_keeps_the_acorn_in_place_until_recovery_or_game_over() {
        for lives in [1, 2] {
            let mut g = Game::new();
            g.start();
            g.lives = lives;
            g.nuts = vec![Acorn::new(g.level, 0, g.hero.x, true)];
            g.step(STEP);
            let pos = g.nuts[0].pos;
            let hero = g.hero;
            assert_eq!(g.hit.unwrap().cause, pos);
            g.input.left = true;
            for _ in 0..72 {
                g.step(STEP);
            }
            assert_eq!(g.phase, Phase::Playing);
            assert_eq!(g.hero, hero);
            assert_eq!(g.nuts[0].pos, pos);
            assert_eq!(g.score, 0);
            for _ in 0..72 {
                g.step(STEP);
            }
            assert!(g.hit.is_none());
            assert_eq!(g.lives, lives - 1);
            if lives == 1 {
                assert_eq!(g.phase, Phase::Over);
            } else {
                assert!(g.immune > 0.);
                assert!(g.hero.x < hero.x);
            }
        }
    }

    #[test]
    fn clearing_an_acorn_awards_points_and_lands_on_slope() {
        let mut g = Game::new();
        g.start();
        g.hero = vec2(600., g.level.rows[0].height(600.));
        g.prizes.clear();
        g.nuts = vec![Acorn::new(g.level, 0, 653., false)];
        g.input.jump = true;
        for _ in 0..100 {
            g.step(STEP);
        }
        assert_eq!(g.score, 75);
        assert_eq!(g.lives, 3);
        assert_eq!(g.motion, Motion::Ground);
        assert_eq!(g.hero.y, g.level.rows[0].height(g.hero.x));
    }
}
