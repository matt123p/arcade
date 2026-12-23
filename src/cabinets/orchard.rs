mod garden;
pub use garden::{attract, marquee};

use super::{Events, Input, Outcome, STEP};
use glam::{IVec2, Vec2, ivec2, vec2};
use std::collections::VecDeque;
use winit::keyboard::KeyCode;
const COLS: i32 = 32;
const ROWS: i32 = 18;
const GOAL: usize = 8;
const CELL: f32 = 28.;
const START: IVec2 = ivec2(10, 9);
fn pos(cell: IVec2) -> Vec2 {
    vec2(600., 417.) + (cell.as_vec2() - vec2((COLS - 1) as f32, (ROWS - 1) as f32) * 0.5) * CELL
}

pub struct Garden {
    body: VecDeque<IVec2>,
    dir: IVec2,
    turns: VecDeque<IVec2>,
    stones: Vec<IVec2>,
    fruit: IVec2,
    bonus: Option<(IVec2, f32)>,
    rng: fastrand::Rng,
    pub eaten: usize,
    fraction: f32,
    speed: f32,
    wait: f32,
    bite: f32,
}
impl Garden {
    pub fn new(stage: u32) -> Self {
        let mut stones = vec![];
        for y in 1..ROWS - 1 {
            for x in 1..COLS - 1 {
                let a = x.min(COLS - 1 - x);
                let b = y.min(ROWS - 1 - y);
                let blocked = match (stage - 1) % 5 {
                    0 => a == 4 && (3..=4).contains(&b),
                    1 => b == 4 && (4..=10).contains(&a),
                    2 => a == 7 && (2..=6).contains(&b) || x == 16 && (6..=11).contains(&y),
                    3 => a == 3 && b < 5 || b == 5 && (3..=7).contains(&a) || b == 3 && a >= 13,
                    _ => a == 5 && (5..=8).contains(&b) || b == 3 && (9..=14).contains(&a),
                };
                if blocked {
                    stones.push(ivec2(x, y));
                }
            }
        }
        let mut g = Self {
            body: VecDeque::new(),
            dir: IVec2::X,
            turns: VecDeque::new(),
            stones,
            fruit: ivec2(14, 9),
            bonus: None,
            rng: fastrand::Rng::with_seed(175 * stage as u64),
            eaten: 0,
            fraction: 0.,
            speed: 5.7 + stage.min(10) as f32 * 0.49,
            wait: 0.,
            bite: 0.,
        };
        g.respawn();
        g
    }
    pub fn respawn(&mut self) {
        self.body = (0..5).map(|i| START - IVec2::X * i).collect();
        self.dir = IVec2::X;
        self.clear_input();
        self.wait = 0.78;
        self.fraction = 0.;
        self.bite = 0.;
        self.bonus = None;
        if self.body.contains(&self.fruit) {
            self.fruit = self.free();
        }
    }
    fn free(&mut self) -> IVec2 {
        let start = self.rng.i32(0..COLS * ROWS);
        // A coprime stride visits every cell even when the garden is crowded.
        for i in 0..COLS * ROWS {
            let n = (start + 137 * i) % (COLS * ROWS);
            let cell = ivec2(n % COLS, n / COLS);
            if !self.stones.contains(&cell)
                && !self.body.contains(&cell)
                && cell != self.fruit
                && !self.bonus.is_some_and(|(p, _)| p == cell)
            {
                return cell;
            }
        }
        unreachable!("eight fruit cannot fill the garden")
    }
    pub fn clear_input(&mut self) {
        self.turns.clear();
    }
    fn turn(&mut self, dir: IVec2) {
        let prev = *self.turns.back().unwrap_or(&self.dir);
        if self.turns.len() < 2 && prev.dot(dir) == 0 {
            if self.wait > 0. {
                self.dir = dir;
                self.wait = 0.;
            } else {
                self.turns.push_back(dir);
            }
        }
    }
    pub fn key(&mut self, key: KeyCode) {
        use KeyCode::*;
        match key {
            ArrowLeft | KeyA => self.turn(-IVec2::X),
            ArrowRight | KeyD => self.turn(IVec2::X),
            ArrowUp | KeyW => self.turn(-IVec2::Y),
            ArrowDown | KeyS => self.turn(IVec2::Y),
            _ => {}
        }
    }
    pub fn click(&mut self, p: Vec2) {
        if !(84. ..750.).contains(&p.y) {
            return;
        }
        let delta = p - pos(self.body[0]);
        if delta.x.abs() > delta.y.abs() {
            self.turn(ivec2(delta.x.signum() as i32, 0));
        } else {
            self.turn(ivec2(0, delta.y.signum() as i32));
        }
    }
    pub fn chase_fruit(&mut self) {
        if self.wait > 0. || !self.turns.is_empty() {
            return;
        }
        let head = self.body[0];
        let next = [self.dir, self.dir.perp(), -self.dir.perp()]
            .into_iter()
            .filter(|&d| {
                let p = head + d;
                (0..COLS).contains(&p.x)
                    && (0..ROWS).contains(&p.y)
                    && !self.stones.contains(&p)
                    && !self.body.contains(&p)
            })
            .min_by_key(|&d| (head + d - self.fruit).length_squared());
        if let Some(d) = next {
            self.dir = d;
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn demo(&mut self, i: u32) {
        match i {
            215 => self.turn(-IVec2::Y),
            272 => self.turn(IVec2::X),
            413 => self.turn(IVec2::Y),
            520 => self.turn(-IVec2::X),
            _ => {}
        }
    }
    pub fn step(&mut self, input: &Input, e: &mut Events) -> Outcome {
        if self.wait > 0. {
            self.wait -= STEP;
            return Outcome::Play;
        }
        if let Some((_, t)) = &mut self.bonus {
            *t -= STEP;
            if *t <= 0. {
                self.bonus = None;
            }
        }
        self.bite = (self.bite - STEP).max(0.);
        self.fraction +=
            STEP * (self.speed + self.eaten as f32 * 0.16) * if input.fire { 1.65 } else { 1. };

        let next = self.body[0] + self.dir;
        let fruit = next == self.fruit;
        let bonus = self.bonus.is_some_and(|(p, _)| p == next);
        let occupied = self.body.len() - usize::from(!fruit && !bonus);
        if next.x < 0
            || next.x >= COLS
            || next.y < 0
            || next.y >= ROWS
            || self.stones.contains(&next)
            || self.body.iter().take(occupied).any(|&b| b == next)
        {
            if self.fraction < 0.18 {
                return Outcome::Play;
            }
            self.fraction = 0.18;
            return Outcome::Crash(pos(self.body[0]).lerp(pos(next), 0.5));
        }
        if self.fraction < 1. {
            return Outcome::Play;
        }
        self.fraction -= 1.;
        self.body.push_front(next);
        if fruit || bonus {
            self.bite = 0.25;
            if bonus {
                e.award(400, pos(next));
                self.bonus = None;
            } else {
                e.award(100, pos(next));
                self.eaten += 1;
                if self.eaten == GOAL {
                    return Outcome::Clear;
                }
                self.fruit = self.free();
                if self.eaten.is_multiple_of(3) {
                    self.bonus = Some((self.free(), 5.));
                }
            }
        } else {
            self.body.pop_back();
        }
        if let Some(dir) = self.turns.pop_front() {
            self.dir = dir;
        }
        Outcome::Play
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn centered_grid_and_clicks_follow_the_smaller_board() {
        let first = pos(IVec2::ZERO);
        let last = pos(ivec2(COLS - 1, ROWS - 1));
        assert_eq!((first + last) * 0.5, vec2(600., 417.));
        assert_eq!(last - first, vec2(31., 17.) * CELL);
        let mut g = Garden::new(1);
        g.click(pos(START - IVec2::Y));
        assert_eq!(g.dir, -IVec2::Y);
        g.click(pos(START + IVec2::X));
        assert_eq!(g.turns.front(), Some(&IVec2::X));
    }

    #[test]
    fn garden_spawns_are_clear_and_connected() {
        for stage in 1..=10 {
            let mut g = Garden::new(stage);
            assert!(g.body.iter().all(|p| !g.stones.contains(p)));
            assert!(!g.stones.contains(&g.fruit));
            let mut seen = std::collections::HashSet::new();
            let mut queue = vec![START];
            while let Some(p) = queue.pop() {
                if p.x >= 0
                    && p.y >= 0
                    && p.x < COLS
                    && p.y < ROWS
                    && !g.stones.contains(&p)
                    && seen.insert(p)
                {
                    queue.extend([p + IVec2::X, p - IVec2::X, p + IVec2::Y, p - IVec2::Y]);
                }
            }
            assert_eq!(seen.len() + g.stones.len(), (ROWS * COLS) as usize);
            for _ in 0..100 {
                let p = g.free();
                assert!(seen.contains(&p) && !g.body.contains(&p));
            }
        }
    }
    #[test]
    fn buffered_turns_reject_reversals_and_tail_can_vacate() {
        let mut g = Garden::new(1);
        g.wait = 0.;
        g.turn(-IVec2::X);
        g.turn(-IVec2::Y);
        g.turn(IVec2::Y);
        g.turn(-IVec2::X);
        assert_eq!(g.turns.len(), 2);
        let mut e = Events::default();
        for _ in 0..2 {
            g.fraction = 0.999;
            g.step(&Input::default(), &mut e);
        }
        assert_eq!(g.dir, -IVec2::X);
        g.body = [ivec2(9, 8), ivec2(9, 9), ivec2(8, 9), ivec2(8, 8)].into();
        g.fraction = 0.999;
        assert!(matches!(g.step(&Input::default(), &mut e), Outcome::Play));
        g.dir = IVec2::Y;
        g.body.push_back(ivec2(7, 9));
        g.fraction = 0.4;
        assert!(matches!(
            g.step(&Input::default(), &mut e),
            Outcome::Crash(_)
        ));
    }
    #[test]
    fn golden_pear_adds_a_segment_without_advancing_the_goal() {
        let mut g = Garden::new(1);
        let mut e = Events::default();
        g.wait = 0.;
        for _ in 0..3 {
            g.fruit = g.body[0] + g.dir;
            g.fraction = 0.999;
            g.step(&Input::default(), &mut e);
        }
        let next = g.body[0] + g.dir;
        g.bonus.as_mut().unwrap().0 = next;
        g.fruit = next + g.dir;
        g.fraction = 0.999;
        g.step(&Input::default(), &mut e);
        assert_eq!((e.points, g.eaten, g.body.len()), (700, 3, 9));
        assert!(g.bonus.is_none());
        g.respawn();
        assert_eq!((g.eaten, g.body.len()), (3, 5));
        assert_eq!(g.fruit, next + g.dir);
    }

    #[test]
    fn growth_bonus_expiry_and_stage_goal() {
        let mut g = Garden::new(1);
        let mut e = Events::default();
        g.wait = 0.;
        for i in 1..=8 {
            g.fruit = g.body[0] + g.dir;
            g.fraction = 0.999;
            let out = g.step(&Input::default(), &mut e);
            assert_eq!(matches!(out, Outcome::Clear), i == 8);
            assert_eq!(g.body.len(), 5 + i);
            if i == 3 {
                assert!(g.bonus.is_some());
                g.bonus.as_mut().unwrap().1 = STEP;
                g.step(&Input::default(), &mut e);
                assert!(g.bonus.is_none());
            }
        }
        assert_eq!(e.points, 800);
    }
}
