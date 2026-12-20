use super::{Events, Input, Outcome, STEP, art::*};
use crate::{
    canvas::{Canvas, rounded},
    model::{color, streak},
    render::Scene,
};
use glam::{IVec2, Vec2, ivec2, vec2};
use std::collections::VecDeque;
use winit::keyboard::KeyCode;
const COLS: i32 = 32;
const ROWS: i32 = 18;
const CELL: f32 = 34.;
const START: IVec2 = ivec2(10, 9);
fn pos(cell: IVec2) -> Vec2 {
    vec2(73., 128.) + cell.as_vec2() * CELL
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
        unreachable!("eight fruits cannot fill the garden")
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
                if self.eaten == 8 {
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
    pub fn backdrop(&self, c: &mut Canvas, stage: u32) {
        let (grass, light) = [
            (0x236557, 0x2a705d),
            (0x285174, 0x2c5a78),
            (0x614576, 0x704d7c),
            (0x805442, 0x895c42),
        ][(stage as usize - 1) % 4];
        c.fill(&rounded(0., 0., 1200., 800., 0.), 0x103b37, 255);
        for i in 0..86 {
            let x = (i * 137 % 1200) as f32;
            let y = if i % 2 == 0 { 89. } else { 748. };
            c.dot(x, y, 25., 0x368253, 255);
            c.dot(x - 3., y - 3., 19., 0x409651, 255);
        }
        for i in 0..22 {
            for x in [21., 1179.] {
                let y = 105. + i as f32 * 30.;
                c.dot(x, y, 26., 0x3f8e46, 255);
                c.dot(x - 3., y - 3., 18., 0x61aa50, 255);
                if i % 3 == 1 {
                    for k in 0..5 {
                        let d = Vec2::from_angle(k as f32 * 1.257) * 8.;
                        c.dot(x + d.x, y + d.y, 5.5, 0xffedd5, 255);
                    }
                    c.dot(x, y, 5., 0xffb52e, 255);
                }
            }
        }
        let fence = rounded(50., 105., 1100., 624., 7.);
        c.stroke(&fence, 17., 0x583921, 255);
        c.stroke(&fence, 11., 0xe8ac5c, 255);
        c.stroke(&fence, 3., 0xffdc81, 255);
        for y in 0..ROWS {
            for x in 0..COLS {
                let cell = ivec2(x, y);
                let p = pos(cell);
                c.fill(
                    &rounded(p.x - 17., p.y - 17., 34., 34., 0.),
                    if (x + y) % 2 == 0 { grass } else { light },
                    255,
                );
                if (x * 13 + y * 9) % 17 == 1 {
                    c.line(
                        &[
                            (p.x - 6., p.y - 3.),
                            (p.x - 2., p.y + 4.),
                            (p.x + 2., p.y - 5.),
                        ],
                        2.,
                        0xb9ed94,
                        56,
                    );
                }
                if self.stones.contains(&cell) {
                    for (dy, r, col) in [
                        (3., 16., 0x19363d),
                        (0., 15., 0x68748b),
                        (-3., 12., 0x9aaabd),
                    ] {
                        c.fill(
                            &rounded(p.x - r, p.y - r + dy, r * 2., r * 2., 6.),
                            col,
                            255,
                        );
                    }
                    c.dot(p.x - 5., p.y - 7., 3., 0xd0dece, 255);
                    c.dot(p.x + 5., p.y - 1., 4., 0x818798, 255);
                }
            }
        }
    }
    pub fn draw(&self, s: &mut Scene, t: f32, hit: Option<crate::impact::Impact<Vec2>>) {
        // Butterflies stay outside the fence.
        for i in 0..6 {
            let u = t * 0.77 + i as f32 * 2.4;
            let p = vec2(
                138. + i as f32 * 176. + 65. * u.sin(),
                (if i % 2 == 0 { 95. } else { 737. }) + u.cos() * 5.,
            );
            for side in [-1., 1.] {
                let wing = side * (4. + 2.3 * (u * 14.).cos());
                disk(s, p + vec2(wing, -2.), wing.abs(), 45., 0x91eafa);
                disk(
                    s,
                    p + vec2(wing * 0.7, 3.),
                    wing.abs() * 0.68,
                    46.,
                    0x698dff,
                );
            }
            streak(
                s,
                p - Vec2::Y * 4.,
                p + Vec2::Y * 4.,
                3.,
                47.,
                color(0x143136, 1.),
            );
        }
        for i in 0..13 {
            let p = vec2(
                89. + (i * 191 % 1030) as f32 + 7. * (t + i as f32).sin(),
                160. + (i * 107 % 510) as f32 + 11. * (t * 1.5 + i as f32).cos(),
            );
            disk(s, p, 1.6 + 1.2 * (t * 2. + i as f32).cos(), 53., 0xffdd7d);
        }
        fruit(s, pos(self.fruit), self.eaten % 3, t, 1.);
        if let Some((p, life)) = self.bonus
            && (life > 1. || (t * 16.).sin() > 0.)
        {
            fruit(s, pos(p), 3, t, 1.);
        }
        let mut last = None;
        for i in (0..self.body.len()).rev() {
            let cell = self.body[i];
            let to = if i == 0 {
                cell + self.dir
            } else {
                self.body[i - 1]
            };
            let mut p = pos(cell).lerp(pos(to), self.fraction);
            if let Some(h) = hit {
                p += vec2(
                    (h.progress * 27. + i as f32).sin() * 6.,
                    -18. * (h.progress * std::f32::consts::PI).sin(),
                );
            }
            if let Some(prev) = last {
                streak(s, prev, p, 21., 68., color(0x84bf37, 1.));
            }
            last = Some(p);
            if i == 0 {
                head(
                    s,
                    p,
                    self.dir.as_vec2(),
                    t,
                    1. + self.bite * 0.34,
                    hit.is_some(),
                );
            } else {
                segment(s, p, i, 1.);
            }
        }
    }
}
fn segment(s: &mut Scene, p: Vec2, i: usize, k: f32) {
    disk(s, p + vec2(0., 3. * k), 15.8 * k, 70., 0x144237);
    disk(s, p, 15. * k, 71., 0x5eac35);
    disk(
        s,
        p - vec2(1., 2.) * k,
        13.5 * k,
        72.,
        if i.is_multiple_of(2) {
            0xa2db43
        } else {
            0xc4ee57
        },
    );
    disk(s, p + vec2(-5., -7.) * k, 4. * k, 73., 0xe1ff8d);
}
fn head(s: &mut Scene, p: Vec2, d: Vec2, t: f32, k: f32, hurt: bool) {
    let at = |x, y| p + (d * x + d.perp() * y) * k;
    if !hurt && (t * 3.).sin() > 0.35 {
        for side in [-1., 1.] {
            streak(
                s,
                at(14., 0.),
                at(23., 0.),
                3. * k,
                76.,
                color(0xff6784, 1.),
            );
            streak(
                s,
                at(23., 0.),
                at(27., side * 3.),
                2. * k,
                77.,
                color(0xff6784, 1.),
            );
        }
    }
    disk(s, p, 18. * k, 80., 0x183c37);
    disk(s, p, 16. * k, 81., 0x91d93e);
    disk(s, at(4., 0.), 12. * k, 82., 0xd7f96c);
    for side in [-1., 1.] {
        let eye = at(3., side * 9.);
        disk(s, eye, 6.5 * k, 83., 0xfffcec);
        if hurt {
            for h in [-1., 1.] {
                let v = vec2(3., h * 3.) * k;
                streak(s, eye - v, eye + v, 2. * k, 85., color(0x16253a, 1.));
            }
        } else {
            disk(s, eye + d * 2. * k, 3.8 * k, 84., 0x193244);
            disk(s, eye + d * k - vec2(0., 1.) * k, 1.4 * k, 85., 0xffffff);
        }
    }
}
fn fruit(s: &mut Scene, p: Vec2, kind: usize, t: f32, k: f32) {
    let p = p + vec2(0., (t * 3.).sin() * 2.);
    let at = |x, y| p + vec2(x, y) * k;
    let (base, lit) = [
        (0xbd1948, 0xff4561),
        (0xe55818, 0xff992a),
        (0x7130c5, 0xd573ff),
        (0xee9006, 0xffea40),
    ][kind];
    disk(s, at(0., 3.), 15. * k, 57., 0x183e38);
    disk(s, p, 14. * k, 58., base);
    disk(s, at(-1., -2.), 12. * k, 59., lit);
    if kind == 3 {
        disk(s, at(0., -8.), 9. * k, 59., lit);
    }
    streak(
        s,
        at(0., -10.),
        at(2., -19.),
        3. * k,
        60.,
        color(0x753622, 1.),
    );
    facet(
        s,
        [at(1., -14.), at(11., -20.), at(10., -13.)],
        61.,
        0x75ee5b,
    );
    disk(s, at(-5., -6.), 3.4 * k, 62., 0xfff2c5);
}
pub fn attract(s: &mut Scene, x: f32, t: f32) {
    for i in 0..5 {
        let p = vec2(
            x - 76. + i as f32 * 26.,
            382. + (i as f32 * 1.25 + t * 2.).sin() * 19.,
        );
        if i == 4 {
            head(s, p, Vec2::X, t, 1.37, false);
        } else {
            segment(s, p, i, 1.18);
        }
    }
    fruit(s, vec2(x + 71., 359.), 0, t, 1.35);
}

#[cfg(test)]
mod tests {
    use super::*;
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
