use crate::impact::Impact;
use glam::{Vec2, vec2};

pub const SHIP_Y: f32 = 706.;
pub const LIMIT: f32 = 674.;
pub const COLUMNS: usize = 10;
pub const TRIPLE: f32 = 6.;
const LEFT: f32 = 62.;
const RIGHT: f32 = 1200. - LEFT;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
}

#[derive(Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub fire: bool,
    pub target: Option<f32>,
}

pub struct Bot {
    pub pos: Vec2,
    pub kind: usize,
    col: usize,
}
pub enum Damage {
    Bolt(Bolt),
    Breach(Vec2),
}
pub struct Bolt {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub enemy: bool,
}
pub struct Spark {
    pub pos: Vec2,
    velocity: Vec2,
    pub life: f32,
    pub color: u32,
}

pub const COLORS: [u32; 4] = [0xff609a, 0xffb344, 0xa68aff, 0x43f5cb];

pub enum Sound {
    Fire,
    Crack,
    Kill,
    Hit,
    Power,
    Clear,
}

pub struct Game {
    pub phase: Phase,
    pub controls: Input,
    pub time: f32,
    pub wave: u32,
    pub score: u32,
    pub(super) played_ticks: u32,
    pub lives: u8,
    pub x: f32,
    pub bank: f32,
    pub invincible: f32,
    pub triple: f32,
    pub bots: Vec<Bot>,
    pub cover: Vec<Vec2>,
    pub bolts: Vec<Bolt>,
    pub sparks: Vec<Spark>,
    pub pickups: Vec<Vec2>,
    pub sounds: Vec<Sound>,
    pub cleared: f32,
    pub hit: Option<Impact<Damage>>,
    direction: f32,
    cooldown: f32,
    volley: f32,
    rng: fastrand::Rng,
}

impl Game {
    pub fn new() -> Self {
        let mut game = Self {
            phase: Phase::Ready,
            controls: Input::default(),
            time: 0.,
            wave: 1,
            score: 0,
            played_ticks: 0,
            lives: 3,
            x: 600.,
            bank: 0.,
            invincible: 0.,
            triple: 0.,
            bots: vec![],
            cover: vec![],
            bolts: vec![],
            sparks: vec![],
            pickups: vec![],
            sounds: vec![],
            cleared: 0.,
            hit: None,
            direction: 1.,
            cooldown: 0.,
            volley: 0.,
            rng: fastrand::Rng::with_seed(729),
        };
        game.deploy();
        game
    }
    pub(super) fn deploy(&mut self) {
        self.direction = if self.wave.is_multiple_of(2) { -1. } else { 1. };
        self.volley = 0.85;
        for row in 0..4 {
            for col in 0..COLUMNS {
                let dx = col as f32 - 4.5;
                let offset = match self.wave % 3 {
                    2 => (4.5 - dx.abs()) * 8.,
                    0 => dx.abs() * 8.,
                    _ => 0.,
                };
                self.bots.push(Bot {
                    pos: vec2(600. + dx * 87., 144. + row as f32 * 63. + offset),
                    kind: row,
                    col,
                });
            }
        }
        self.cover.clear();
        for x in [195., 465., 735., 1005.] {
            for row in 0..4 {
                for col in -4i32..=4 {
                    if (row == 0 && col.abs() == 4) || (row == 3 && col.abs() < 2) {
                        continue;
                    }
                    self.cover
                        .push(vec2(x + col as f32 * 14., 580. + row as f32 * 13.));
                }
            }
        }
    }
    pub fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
        }
        self.controls = Input::default();
    }
    pub fn start(&mut self) {
        if self.phase == Phase::Over {
            *self = Self::new();
        }
        self.phase = Phase::Playing;
    }

    fn burst(&mut self, pos: Vec2, color: u32, n: usize) {
        for i in 0..n {
            let velocity = Vec2::from_angle(self.rng.f32() * std::f32::consts::TAU)
                * (55. + self.rng.f32() * 165.);
            self.sparks.push(Spark {
                pos,
                velocity,
                life: 0.18 + self.rng.f32() * 0.32,
                color: if i % 3 == 0 { 0xfff6b3 } else { color },
            });
        }
    }
    fn move_ship(&mut self, dt: f32) {
        let step = dt * 490.;
        let dx = match self.controls.target {
            Some(x) => (x - self.x).clamp(-step, step),
            None => step * (self.controls.right as i32 - self.controls.left as i32) as f32,
        };
        self.x = (self.x + dx).clamp(LEFT, RIGHT);
        self.bank += (dx / step - self.bank) * (dt * 12.).min(1.);
        self.cooldown -= dt;
        if self.cleared <= 0.
            && self.cooldown <= 0.
            && (self.controls.fire || self.controls.target.is_some())
        {
            self.cooldown = 0.165;
            self.sounds.push(Sound::Fire);
            for i in -1i32..=1 {
                if i == 0 || self.triple > 0. {
                    self.bolts.push(Bolt {
                        pos: vec2(self.x + i as f32 * 14., SHIP_Y - 27.),
                        velocity: vec2(i as f32 * 116., -780.),
                        enemy: false,
                    });
                }
            }
        }
    }
    fn advance(&mut self, dt: f32) {
        let level = (self.wave - 1).min(15) as f32;
        let lost = 1. - self.bots.len() as f32 / (4 * COLUMNS) as f32;
        let speed = 67. + 12. * level + 205. * lost * lost;
        let mut dx = self.direction * speed * dt;
        let mut dy = 0.;
        if self
            .bots
            .iter()
            .any(|b| !(LEFT..=RIGHT).contains(&(b.pos.x + dx)))
        {
            self.direction *= -1.;
            dx = 0.;
            dy = 24.;
        }
        let mut bottom = [None; COLUMNS];
        let mut breach = None;
        for b in &mut self.bots {
            b.pos += vec2(dx, dy);
            if b.pos.y + 18. >= LIMIT {
                breach.get_or_insert(b.pos);
            }
            if b.pos.y > 545. {
                self.cover.retain(|p| !near(*p, b.pos, 31., 24.));
            }
            if bottom[b.col].is_none_or(|pos: Vec2| pos.y < b.pos.y) {
                bottom[b.col] = Some(b.pos);
            }
        }
        if let Some(pos) = breach {
            self.hit = Some(Impact::new(Damage::Breach(pos), true));
            self.sounds.push(Sound::Hit);
            return;
        }
        self.volley -= dt;
        if self.volley <= 0. {
            let mut lanes: Vec<_> = bottom.into_iter().flatten().collect();
            self.rng.shuffle(&mut lanes);
            for (i, pos) in lanes
                .into_iter()
                .take(if self.wave >= 4 { 3 } else { 2 })
                .enumerate()
            {
                let pos = pos + vec2(0., 18.);
                let speed = 235. + level * 16.;
                let vx = if i == 0 {
                    ((self.x - pos.x) * speed / (SHIP_Y - pos.y)).clamp(-105., 105.)
                } else {
                    0.
                };
                self.bolts.push(Bolt {
                    pos,
                    velocity: vec2(vx, speed),
                    enemy: true,
                });
            }
            self.volley =
                (1. - level * 0.084 - lost * 0.22).max(0.39) * (0.85 + self.rng.f32() * 0.3);
        }
    }
    fn collide(&mut self, dt: f32) {
        for i in (0..self.bolts.len()).rev() {
            let bolt = &mut self.bolts[i];
            bolt.pos += bolt.velocity * dt;
            let p = bolt.pos;
            if !(25. ..=1175.).contains(&p.x) || !(88. ..=749.).contains(&p.y) {
                self.bolts.swap_remove(i);
                continue;
            }
            if let Some(j) = self.cover.iter().position(|&brick| near(p, brick, 8., 9.)) {
                self.cover.swap_remove(j);
                self.burst(p, 0x5adeff, 6);
                self.sounds.push(Sound::Crack);
            } else if bolt.enemy {
                if !near(p, vec2(self.x, SHIP_Y), 25., 15.) {
                    continue;
                }
                if self.invincible <= 0. {
                    self.lives -= 1;
                    self.invincible = 2.;
                    self.triple = 0.;
                    self.burst(vec2(self.x, SHIP_Y), 0xff6864, 38);
                    self.sounds.push(Sound::Hit);
                    let bolt = self.bolts.swap_remove(i);
                    self.hit = Some(Impact::new(Damage::Bolt(bolt), self.lives == 0));
                    return;
                }
            } else if let Some(j) = self.bots.iter().position(|b| near(p, b.pos, 26., 18.)) {
                let bot = self.bots.swap_remove(j);
                self.score += [100, 75, 50, 25][bot.kind];
                self.burst(bot.pos, COLORS[bot.kind], 20);
                self.sounds.push(Sound::Kill);
                if !self.bots.is_empty() && self.bots.len().is_multiple_of(8) {
                    self.pickups.push(bot.pos);
                }
            } else {
                continue;
            }
            self.bolts.swap_remove(i);
        }
        if self.bots.is_empty() {
            self.score += 500 * self.wave;
            self.cleared = 1.6;
            self.bolts.clear();
            self.sounds.push(Sound::Clear);
        }
    }
    // At 120 Hz even the fastest shot moves less than one shield tile per step.
    pub fn step(&mut self, dt: f32) {
        if self.phase == Phase::Paused {
            return;
        }
        self.time += dt;
        let spark_dt = if self.hit.is_some() { dt * 0.42 } else { dt };
        self.sparks.retain_mut(|s| {
            s.life -= spark_dt;
            s.pos += s.velocity * spark_dt;
            s.velocity.y += 200. * spark_dt;
            s.life > 0.
        });
        if self.phase != Phase::Playing {
            return;
        }
        if let Some(hit) = &mut self.hit {
            if hit.advance(dt) {
                if hit.terminal {
                    self.phase = Phase::Over;
                }
                self.hit = None;
            }
            return;
        }
        self.played_ticks += 1;
        self.invincible = (self.invincible - dt).max(0.);
        self.triple = (self.triple - dt).max(0.);
        self.move_ship(dt);
        self.pickups.retain_mut(|p| {
            p.y += dt * 172.;
            if near(*p, vec2(self.x, SHIP_Y), 40., 25.) {
                self.triple = TRIPLE;
                self.score += 150;
                self.sounds.push(Sound::Power);
                return false;
            }
            p.y < 750.
        });
        if self.cleared > 0. {
            self.cleared -= dt;
            if self.cleared <= 0. {
                self.wave += 1;
                self.deploy();
            }
            return;
        }
        self.advance(dt);
        if self.hit.is_none() {
            self.collide(dt);
        }
    }
}
fn near(a: Vec2, b: Vec2, w: f32, h: f32) -> bool {
    (a - b).abs().cmple(vec2(w, h)).all()
}

#[cfg(test)]
mod tests {
    use super::super::STEP;
    use super::*;
    fn shot(pos: Vec2, enemy: bool) -> Bolt {
        Bolt {
            pos,
            enemy,
            velocity: Vec2::ZERO,
        }
    }

    #[test]
    fn front_rank_fires_then_formation_descends_at_boundary() {
        let mut g = Game::new();
        g.start();
        g.volley = 0.;
        g.step(STEP);
        assert_eq!(g.bolts.len(), 2);
        assert!(g.bolts.iter().all(|b| b.enemy && b.pos.y > 333.));
        let x = g.bots[0].pos.x;
        for _ in 0..300 {
            g.step(STEP);
        }
        assert_eq!(g.bots[0].pos.y, 168.);
        assert!(g.bots[0].pos.x > x);
        assert!(g.direction < 0.);
    }
    #[test]
    fn both_sides_can_blast_a_hole_in_cover() {
        let mut g = Game::new();
        g.start();
        let tiles = g.cover.len();
        for enemy in [true, false] {
            let p = g.cover[0];
            g.bolts.push(shot(p, enemy));
            g.step(STEP);
            assert!(!g.cover.contains(&p));
            assert!(g.bolts.is_empty());
        }
        assert_eq!(g.cover.len(), tiles - 2);
    }
    #[test]
    fn eighth_hit_drops_temporary_triple_shot() {
        let mut g = Game::new();
        g.start();
        g.bolts
            .extend(g.bots.iter().take(8).map(|b| shot(b.pos, false)));
        g.step(STEP);
        assert_eq!(g.score, 800);
        assert_eq!(g.pickups.len(), 1);
        g.pickups[0] = vec2(g.x, SHIP_Y);
        g.step(STEP);
        assert_eq!(g.score, 950);
        g.controls.fire = true;
        g.step(STEP);
        assert_eq!(g.bolts.len(), 3);
        g.controls.fire = false;
        g.volley = 10.;
        for _ in 0..730 {
            g.step(STEP);
        }
        assert_eq!(g.triple, 0.);
    }
    #[test]
    fn clearing_awards_bonus_once_and_restores_cover() {
        let mut g = Game::new();
        g.start();
        g.cover.clear();
        g.bots.truncate(1);
        g.bolts.push(shot(g.bots[0].pos, false));
        g.step(STEP);
        assert!(g.cleared > 0.);
        for _ in 0..200 {
            g.step(STEP);
        }
        assert_eq!(g.score, 600);
        assert_eq!(g.wave, 2);
        assert_eq!(g.bots.len(), 4 * COLUMNS);
        assert!(!g.cover.is_empty());
    }
    #[test]
    fn clustered_hits_cost_one_ship_and_last_ship_ends_run() {
        let mut g = Game::new();
        g.start();
        for lives in (0..3).rev() {
            g.invincible = 0.;
            for _ in 0..2 {
                g.bolts.push(shot(vec2(g.x, SHIP_Y), true));
            }
            g.step(STEP);
            assert_eq!(g.lives, lives);
            assert!(matches!(g.hit.as_ref().unwrap().cause, Damage::Bolt(_)));
            let pos = g.bots[0].pos;
            for _ in 0..75 {
                g.step(STEP);
            }
            assert_eq!(g.phase, Phase::Playing);
            assert_eq!(g.bots[0].pos, pos);
            for _ in 0..75 {
                g.step(STEP);
            }
            assert!(g.hit.is_none());
            assert_eq!(g.lives, lives);
        }
        assert_eq!(g.phase, Phase::Over);
        for _ in 0..60 {
            g.step(STEP);
        }
        g.start();
        assert_eq!(g.phase, Phase::Playing);
        assert_eq!(g.lives, 3);
        assert!(g.bolts.is_empty());
    }
    #[test]
    fn breach_ends_run_even_with_ships_left() {
        let mut g = Game::new();
        g.start();
        g.bots[0].pos.y = LIMIT - 18.;
        g.step(STEP);
        let pos = g.bots[0].pos;
        assert!(matches!(g.hit.as_ref().unwrap().cause, Damage::Breach(p) if p == pos));
        g.pause();
        g.step(2.);
        assert_eq!(g.hit.as_ref().unwrap().progress, 0.);
        g.start();
        for _ in 0..145 {
            g.step(STEP);
        }
        assert_eq!(g.bots[0].pos, pos);
        assert_eq!(g.phase, Phase::Over);
        assert_eq!(g.lives, 3);
    }
}
