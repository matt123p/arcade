//! One continuous route per course. Distances are measured along the centre line,
//! so reversing over the stripe cannot award laps.
use super::{
    pinball::{BONUS_TIME, HIT_POINTS, PAD_POINTS, Pinball},
    tracks::TRACKS,
};
use glam::{Vec2, vec2};
use std::f32::consts::PI;

pub const LAPS: usize = 3;
pub const WIDTH: f32 = 67.;
pub const STEP: f32 = 1. / 120.;
pub const NAMES: [&str; 4] = ["Roadster", "Tank", "Buggy", "Pickup"];
pub const PAINT: [u32; 4] = [0xff473b, 0x268bff, 0xffbc19, 0x1ccb91];
pub const KEYS: [&str; 4] = ["Arrows", "W A S D", "I J K L", "T F G H"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Turbo,
    Shield,
    Ram,
    Grip,
}
impl Power {
    pub const ALL: [Self; 4] = [Self::Turbo, Self::Shield, Self::Ram, Self::Grip];
    pub fn name(self) -> &'static str {
        match self {
            Self::Turbo => "Turbo",
            Self::Shield => "Shield",
            Self::Ram => "Ram",
            Self::Grip => "Grip",
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Self::Turbo => 0x6fffe0,
            Self::Shield => 0x6ebaff,
            Self::Ram => 0xffa34f,
            Self::Grip => 0xef94ff,
        }
    }
    pub fn duration(self) -> f32 {
        match self {
            Self::Turbo => 1.15,
            Self::Shield => 3.,
            Self::Ram => 3.,
            Self::Grip => 2.5,
        }
    }
}

pub const PAD_RADIUS: f32 = 15.;
#[derive(Clone, Copy)]
pub struct Pad {
    pub s: f32,
    pub center: Vec2,
    pub dir: Vec2,
    pub lane: f32,
    pub power: Power,
}

pub struct Track {
    pub path: Vec<Vec2>,
    distance: Vec<f32>,
    pub length: f32,
    pub pads: Vec<Pad>,
}
impl Track {
    pub fn new(id: usize) -> Self {
        let corners = TRACKS[id].corners;
        let n = corners.len();
        let at = |i: usize| {
            let (x, y) = corners[i % n];
            vec2(x as f32, y as f32)
        };
        let mut path = Vec::new();
        let mut distance = vec![0.];
        for i in 0..n {
            let [a, b, c, d] = [i + n - 1, i, i + 1, i + 2].map(at);
            for j in 0..24 {
                let t = j as f32 / 24.;
                let pt = b + 0.5
                    * t
                    * ((c - a)
                        + t * ((2. * a - 5. * b + 4. * c - d) + t * (-a + 3. * b - 3. * c + d)));
                if let Some(&prev) = path.last() {
                    distance.push(distance.last().unwrap() + pt.distance(prev));
                }
                path.push(pt);
            }
        }
        path.push(path[0]);
        let length = distance.last().unwrap() + path[path.len() - 2].distance(path[0]);
        distance.push(length);
        let mut track = Self {
            path,
            distance,
            length,
            pads: Vec::new(),
        };
        // Prefer straight approaches so the outside edge of a pad stays on the road.
        for (i, fraction) in [0.09, 0.34, 0.59, 0.84].into_iter().enumerate() {
            let target = length * fraction;
            let mut s = target;
            let mut best = f32::INFINITY;
            for step in -10..=10 {
                let offset = step as f32 * 9.;
                let turn = track
                    .sample(target + offset - 35.)
                    .1
                    .angle_to(track.sample(target + offset + 35.).1)
                    .abs();
                let cost = turn + offset.abs() * 0.002;
                if cost < best {
                    best = cost;
                    s = target + offset;
                }
            }
            let (p, dir) = track.sample(s);
            let lane = if (i + id / 2).is_multiple_of(2) {
                -41.
            } else {
                41.
            };
            track.pads.push(Pad {
                s,
                center: p + dir.perp() * lane,
                dir,
                lane,
                power: Power::ALL[(i + id) % Power::ALL.len()],
            });
        }
        track
    }

    pub fn sample(&self, s: f32) -> (Vec2, Vec2) {
        let s = s.rem_euclid(self.length);
        let i = self
            .distance
            .partition_point(|&d| d <= s)
            .saturating_sub(1)
            .min(self.path.len() - 2);
        let dir = (self.path[i + 1] - self.path[i]).normalize();
        (self.path[i] + dir * (s - self.distance[i]), dir)
    }

    fn locate(&self, pos: Vec2, progress: f32) -> (f32, Vec2) {
        let mut best = f32::INFINITY;
        let mut found = (progress, pos);
        for (i, pair) in self.path.windows(2).enumerate() {
            let delta = pair[1] - pair[0];
            let t = ((pos - pair[0]).dot(delta) / delta.length_squared()).clamp(0., 1.);
            let point = pair[0] + delta * t;
            let d = point.distance_squared(pos);
            if d < best {
                let s = self.distance[i] + t * (self.distance[i + 1] - self.distance[i]);
                let nearest = s + ((progress - s) / self.length).round() * self.length;
                if (nearest - progress).abs() < 100. {
                    best = d;
                    found = (nearest, point);
                }
            }
        }
        found
    }
}

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub gas: bool,
    pub brake: bool,
}

#[derive(Clone, Copy)]
pub struct Driver {
    pub pos: Vec2,
    pub angle: f32,
    pub velocity: Vec2,
    pub progress: f32,
    power: Option<Power>,
    pub remaining: f32,
    collected: [usize; 4],
    pub slide: f32,
    pub score: u32,
    pub spin: f32,
    pub bonus: u32,
    pub bonus_time: f32,
    attack_delay: f32,
    pub finish: Option<f32>,
    pub model: usize,
    stuck: f32,
    best: f32,
}
impl Driver {
    pub fn lap(&self, track: &Track) -> usize {
        (self.progress / track.length)
            .floor()
            .clamp(0., (LAPS - 1) as f32) as usize
            + 1
    }
    pub fn power(&self) -> Option<Power> {
        self.power
    }

    pub fn award(&mut self, points: u32) {
        self.score += points;
        self.bonus = if self.bonus_time > 0. {
            self.bonus + points
        } else {
            points
        };
        self.bonus_time = BONUS_TIME;
    }

    pub fn launch(&mut self, axis: Vec2, speed: f32, slide: f32) {
        let force = if self.power == Some(Power::Shield) {
            0.58
        } else {
            1.
        };
        let forward = Vec2::from_angle(self.angle);
        self.velocity = axis * speed * force + self.velocity * 0.28;
        self.angle += forward.angle_to(axis) * 0.44 * force;
        self.slide = slide * force;
        self.attack_delay = 1.;
    }

    fn collect(&mut self, track: &Track) -> bool {
        let lap = self.lap(track);
        for (index, pad) in track.pads.iter().enumerate() {
            if self.collected[index] < lap
                && self.pos.distance_squared(pad.center) <= PAD_RADIUS * PAD_RADIUS
                && self.velocity.dot(pad.dir) > 30.
            {
                self.collected[index] = lap;
                self.award(PAD_POINTS);
                self.power = Some(pad.power);
                self.remaining = pad.power.duration();
                return true;
            }
        }
        false
    }

    fn ai(&self, track: &Track, i: usize, grid: &[Driver; 4], players: usize) -> Input {
        let (here, tangent) = track.sample(self.progress);
        let (ahead, dir) = track.sample(self.progress + 63.);
        let mut lane = [-10., 14., -17., 8.][i];
        // On a clear approach take a line through the next pickup.
        for pad in &track.pads {
            let gap = (pad.s - self.progress).rem_euclid(track.length);
            if gap < 178. && gap > 9. {
                lane = pad.lane;
                break;
            }
        }
        // Cut into the other lane to shoulder a nearby opponent. Prefer humans,
        // but only when travelling together on the same section of road.
        if self.attack_delay <= 0. && self.velocity.length() > 85. && tangent.dot(dir) > 0.78 {
            let mut best = f32::INFINITY;
            for (j, rival) in grid.iter().enumerate() {
                if i == j || rival.finish.is_some() || rival.power == Some(Power::Shield) {
                    continue;
                }
                let delta = rival.pos - self.pos;
                let along = delta.dot(tangent);
                let side = delta.dot(tangent.perp());
                if !(-26. ..80.).contains(&along)
                    || side.abs() > 85.
                    || rival.velocity.dot(tangent) < 40.
                {
                    continue;
                }
                let priority = delta.length() + if j < players { 0. } else { 48. };
                if priority >= best {
                    continue;
                }
                best = priority;
                let predicted = rival.pos + rival.velocity * 0.16;
                let cross = if side.abs() > 10. {
                    side.signum() * 19.
                } else if i.is_multiple_of(2) {
                    -27.
                } else {
                    27.
                };
                lane = ((predicted - here).dot(tangent.perp()) + cross).clamp(-46., 46.);
            }
        }
        let diff = Vec2::from_angle(self.angle).angle_to(ahead + dir.perp() * lane - self.pos);
        Input {
            left: diff < -0.028,
            right: diff > 0.028,
            gas: true,
            brake: false,
        }
    }

    // Resolve penetration even at walking speed. A fresh hit also breaks tyre
    // traction briefly, allowing the momentum to carry the lighter toy sideways.
    fn bump(&mut self, other: &mut Self) -> bool {
        let offset = self.pos - other.pos;
        let depth = 36. - offset.length();
        if depth <= 0. {
            return false;
        }
        let n = offset.try_normalize().unwrap_or(Vec2::X);
        let mass = |d: &Self| {
            [1., 1.7, 0.85, 1.25][d.model]
                * match d.power {
                    Some(Power::Shield) => 9.,
                    Some(Power::Ram) => 2.2,
                    _ => 1.,
                }
        };
        let share = mass(other) / (mass(self) + mass(other));
        self.pos += n * depth * share;
        other.pos -= n * depth * (1. - share);
        let closing = (other.velocity - self.velocity).dot(n).max(0.);
        let hard = closing > 32. && self.slide <= 0. && other.slide <= 0.;
        let mut impulse = closing * 1.35;
        if hard {
            // Credit the driver travelling into the contact, not the one being shoved.
            let attacker = if self.velocity.dot(-n) > other.velocity.dot(n) {
                &mut *self
            } else {
                &mut *other
            };
            if attacker.attack_delay <= 0. {
                attacker.award(HIT_POINTS);
            }
            let ram = self.power == Some(Power::Ram) || other.power == Some(Power::Ram);
            impulse += if ram { 215. } else { 100. };
            for (d, part) in [(&mut *self, share), (&mut *other, 1. - share)] {
                d.attack_delay = 1.2;
                if d.power != Some(Power::Shield) {
                    d.slide = 0.09 + part * 0.32;
                }
            }
        }
        // A bumper catching a rear corner should kick the leader out of line,
        // instead of handing them the entire impact as free forward speed.
        let mut kick = n * impulse;
        if hard {
            let forward = Vec2::from_angle(self.angle) + Vec2::from_angle(other.angle);
            let along = forward.normalize_or_zero();
            let side = along.perp();
            if n.dot(along).abs() > 0.74 && forward.length() > 1.6 {
                let sign = if n.dot(side) >= 0. { 1. } else { -1. };
                kick = kick * 0.76 + side * sign * impulse * 0.82;
            }
        }
        self.velocity += kick * share;
        other.velocity -= kick * (1. - share);
        hard
    }

    fn steer(&mut self, keys: Input, auto: bool, cpu: bool, i: usize) {
        let turn = keys.right as i32 - keys.left as i32;
        self.remaining = (self.remaining - STEP).max(0.);
        if self.remaining == 0. {
            self.power = None;
        }
        self.slide = (self.slide - STEP).max(0.);
        self.spin = (self.spin - STEP).max(0.);
        self.bonus_time = (self.bonus_time - STEP).max(0.);
        self.attack_delay = (self.attack_delay - STEP).max(0.);
        let [top, mut handling, mut grip] = [
            [240., 3.55, 8.5],
            [211., 4.4, 15.],
            [222., 4.05, 10.5],
            [231., 3.75, 12.],
        ][self.model];
        if self.power == Some(Power::Grip) {
            handling *= 1.32;
            grip *= 2.2;
        }
        if self.slide > 0. {
            grip *= 0.16;
        }
        let throttle = if keys.brake {
            -0.36
        } else if keys.gas {
            1.
        } else if auto {
            0.81
        } else {
            0.
        };
        let forward = Vec2::from_angle(self.angle);
        let speed = forward.dot(self.velocity);
        self.angle += turn as f32
            * handling
            * STEP
            * (0.6 + speed.abs() / 125.).min(1.)
            * if speed < -5. { -1. } else { 1. };
        let forward = Vec2::from_angle(self.angle);
        let turbo = self.power == Some(Power::Turbo);
        let target = throttle
            * top
            * if cpu { [0.97, 1., 0.99, 0.96][i] } else { 1. }
            * if turbo { 1.48 } else { 1. };
        let accel = if keys.brake {
            580.
        } else if turbo {
            610.
        } else {
            295.
        };
        let next = speed + (target - speed).clamp(-accel * STEP, accel * STEP);
        self.velocity = forward * next
            + forward.perp() * forward.perp().dot(self.velocity) * (1. - grip * STEP);
        self.pos += self.velocity * STEP;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Tick,
    Go,
    Boost,
    Lap,
    Finish,
    Bump,
    Bell,
    Spring,
    Boing,
}

pub struct Race {
    pub track: Track,
    pub pinball: Pinball,
    pub drivers: [Driver; 4],
    pub time: f32,
    pub players: usize,
    pub auto: bool,
    pub cues: Vec<Cue>,
    bump_delay: f32,
    pub marks: std::collections::VecDeque<(f32, [Vec2; 4])>,
}
impl Race {
    pub fn new(course: usize, players: usize, models: [usize; 4], auto: bool) -> Self {
        let track = Track::new(course);
        let drivers = std::array::from_fn(|i| {
            let progress = -34. - (i / 2) as f32 * 62.;
            let (p, dir) = track.sample(progress);
            Driver {
                pos: p + dir.perp() * if i % 2 == 0 { -23. } else { 23. },
                angle: dir.to_angle(),
                velocity: Vec2::ZERO,
                progress,
                power: None,
                remaining: 0.,
                collected: [0; 4],
                slide: 0.,
                spin: 0.,
                score: 0,
                bonus: 0,
                bonus_time: 0.,
                attack_delay: 0.,
                finish: None,
                model: models[i],
                stuck: 0.,
                best: progress,
            }
        });
        Self {
            pinball: Pinball::new(&track, course),
            track,
            drivers,
            time: -3.,
            players,
            auto,
            cues: vec![Cue::Tick],
            bump_delay: 0.,
            marks: Default::default(),
        }
    }
    pub fn order(&self) -> [usize; 4] {
        let mut order = [0, 1, 2, 3];
        order.sort_by(|&a, &b| {
            let (a, b) = (&self.drivers[a], &self.drivers[b]);
            match (a.finish, b.finish) {
                (Some(a), Some(b)) => a.total_cmp(&b),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                _ => b.progress.total_cmp(&a.progress),
            }
        });
        order
    }
    pub fn complete(&self) -> bool {
        self.drivers[..self.players]
            .iter()
            .all(|d| d.finish.is_some())
    }
    pub fn step(&mut self, inputs: &[Input; 4]) {
        let before = self.time;
        self.time += STEP;
        if before < 0. {
            if self.time >= 0. {
                self.cues.push(Cue::Go)
            } else if before.floor() != self.time.floor() {
                self.cues.push(Cue::Tick)
            }
            return;
        }
        self.bump_delay -= STEP;
        while self.marks.front().is_some_and(|(t, _)| self.time - t > 2.) {
            self.marks.pop_front();
        }
        let grid = self.drivers;
        for (i, d) in self.drivers.iter_mut().enumerate() {
            if d.finish.is_some() {
                continue;
            }
            let cpu = i >= self.players;
            let keys = if cpu {
                d.ai(&self.track, i, &grid, self.players)
            } else {
                inputs[i]
            };
            let old = d.pos;
            let prev = Vec2::from_angle(d.angle);
            d.steer(keys, self.auto, cpu, i);
            let dir = Vec2::from_angle(d.angle);
            if dir.perp_dot(d.velocity).abs() > 36. || (keys.brake && d.velocity.length() > 110.) {
                for offset in [-10., 10.] {
                    let wheel =
                        |p: Vec2, f: Vec2, edge: f32| p - f * 12. + f.perp() * (offset + edge);
                    self.marks.push_back((
                        self.time,
                        [
                            wheel(old, prev, -1.55),
                            wheel(old, prev, 1.55),
                            wheel(d.pos, dir, 1.55),
                            wheel(d.pos, dir, -1.55),
                        ],
                    ));
                }
            }
        }
        let mut bump = false;
        for i in 1..4 {
            let (prev, rest) = self.drivers.split_at_mut(i);
            let a = &mut rest[0];
            if a.finish.is_some() {
                continue;
            }
            for b in prev.iter_mut().filter(|d| d.finish.is_none()) {
                bump |= a.bump(b);
            }
        }
        for (i, d) in self.drivers.iter_mut().enumerate() {
            if d.finish.is_some() {
                continue;
            }
            let old_lap = d.lap(&self.track);
            let (progress, center) = self.track.locate(d.pos, d.progress);
            d.progress = progress;
            let offset = d.pos - center;
            if offset.length() > WIDTH - 11. {
                let n = offset.normalize();
                d.pos = center + n * (WIDTH - 11.);
                let impact = d.velocity.dot(n).max(0.);
                d.velocity -= n * impact * 1.22;
                if impact > 95. {
                    bump = true;
                    d.velocity *= 0.72;
                }
                // Scrubbing along the rail costs speed even on a glancing hit.
                if impact > 0. {
                    d.velocity *= 1. - 2.4 * STEP;
                    let dir = self.track.sample(progress).1;
                    let f = Vec2::from_angle(d.angle);
                    d.angle += f.angle_to(if f.dot(dir) > 0. { dir } else { -dir }) * STEP * 5.;
                }
            }
            if d.collect(&self.track) && i < self.players {
                self.cues.push(Cue::Boost);
            }
            if progress > d.best + 5. {
                d.best = progress;
                d.stuck = 0.;
            } else if self.auto || i >= self.players || inputs[i].gas || inputs[i].brake {
                d.stuck += STEP
            }
            if d.stuck > 3. {
                let (pos, dir) = self.track.sample(progress);
                d.pos = pos;
                d.angle = dir.to_angle();
                d.velocity = dir * 50.;
                d.stuck = 0.;
                d.best = progress;
            }
            if progress >= self.track.length * LAPS as f32 {
                d.finish = Some(self.time);
                if i < self.players {
                    self.cues.push(Cue::Finish)
                }
            } else if i < self.players && d.lap(&self.track) > old_lap {
                self.cues.push(Cue::Lap)
            }
            d.angle = (d.angle + PI).rem_euclid(2. * PI) - PI;
        }
        self.pinball.step(
            &self.track,
            self.time,
            &mut self.drivers,
            self.players,
            &mut self.cues,
        );
        if bump && self.bump_delay <= 0. {
            self.cues.push(Cue::Bump);
            self.bump_delay = 0.32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pads_require_accurate_forward_driving_and_reset_each_lap() {
        for course in 0..TRACKS.len() {
            let race = Race::new(course, 1, [0, 1, 2, 3], true);
            for pad in &race.track.pads {
                let mut d = race.drivers[0];
                d.progress = pad.s;
                d.pos = race.track.sample(pad.s).0;
                d.velocity = pad.dir * 160.;
                assert!(!d.collect(&race.track));
                d.pos = pad.center;
                d.velocity = -d.velocity;
                assert!(!d.collect(&race.track));
                d.velocity = -d.velocity;
                assert!(d.collect(&race.track));
                assert_eq!(d.power(), Some(pad.power));
                assert_eq!(d.score, PAD_POINTS);
                assert!(!d.collect(&race.track));
                for _ in 0..370 {
                    d.steer(Input::default(), false, false, 0);
                }
                assert_eq!(d.power(), None);
                d.pos = pad.center;
                d.velocity = pad.dir * 160.;
                assert!(!d.collect(&race.track));
                d.progress += race.track.length;
                assert!(d.collect(&race.track));
            }
        }
    }

    #[test]
    fn hard_side_impacts_move_the_victim_and_respect_powers() {
        let race = Race::new(0, 2, [0; 4], false);
        let travel = |attack, defence| {
            let [mut a, mut b, ..] = race.drivers;
            a.power = attack;
            b.power = defence;
            a.remaining = 2.;
            b.remaining = 2.;
            a.pos = Vec2::ZERO;
            b.pos = Vec2::Y * 35.;
            a.angle = 0.;
            b.angle = 0.;
            a.velocity = vec2(175., 125.);
            b.velocity = vec2(175., 0.);
            assert!(a.bump(&mut b));
            assert_eq!((a.score, b.score), (HIT_POINTS, 0));
            for _ in 0..24 {
                b.steer(Input::default(), true, false, 0);
            }
            b.pos.y - 35.
        };
        let normal = travel(None, None);
        let ram = travel(Some(Power::Ram), None);
        let shield = travel(None, Some(Power::Shield));
        println!("side displacement: normal {normal:.1}, ram {ram:.1}, shield {shield:.1}");
        assert!(normal > 20. && ram > normal * 1.5 && shield < normal * 0.25);
    }

    #[test]
    fn computer_steers_into_a_neighbour_but_avoids_shields() {
        let mut race = Race::new(0, 1, [0, 1, 2, 3], true);
        let (pos, dir) = race.track.sample(0.);
        for (i, d) in race.drivers.iter_mut().enumerate().take(2) {
            d.angle = dir.to_angle();
            d.progress = 0.;
            d.pos = pos + dir.perp() * if i == 0 { -40. } else { 0. };
            d.velocity = dir * 160.;
        }
        let cpu = race.drivers[1];
        assert!(cpu.ai(&race.track, 1, &race.drivers, 1).left);
        race.drivers[0].power = Some(Power::Shield);
        assert!(cpu.ai(&race.track, 1, &race.drivers, 1).right);
    }

    #[test]
    fn throttle_alone_cannot_beat_the_field() {
        for (course, info) in TRACKS.iter().enumerate() {
            let mut race = Race::new(course, 1, [0, 1, 2, 3], true);
            let mut keys = [Input::default(); 4];
            keys[0].gas = true;
            let mut impacts = 0;
            for _ in 0..120 * 75 {
                let old = race.drivers[0].slide;
                race.step(&keys);
                if old == 0. && race.drivers[0].slide > 0. {
                    impacts += 1;
                }
                if race.drivers.iter().any(|d| d.finish.is_some()) {
                    break;
                }
            }
            println!(
                "{}: first {}, hits {}, lap {}, progress {}",
                info.name,
                race.order()[0],
                impacts,
                race.drivers[0].lap(&race.track),
                race.drivers[0].progress / race.track.length
            );
            let leader = race.order()[0];
            assert!(
                leader != 0 && race.drivers[leader].finish.is_some(),
                "{}",
                info.name
            );
        }
    }
    #[test]
    fn grid_finishes_all_courses() {
        for course in 0..TRACKS.len() {
            for shift in 0..4 {
                let mut race = Race::new(course, 0, std::array::from_fn(|i| (i + shift) % 4), true);
                for _ in 0..120 * 90 {
                    race.step(&[Input::default(); 4]);
                    if race.drivers.iter().all(|d| d.finish.is_some()) {
                        break;
                    }
                }
                let times = race.drivers.map(|d| d.finish.unwrap_or(0.));
                println!("{course} {shift} {times:?}");
                assert!(times.iter().all(|&t| t > 20. && t < 90.));
            }
        }
    }
    #[test]
    fn driving_backwards_over_the_line_never_scores() {
        let mut r = Race::new(0, 4, [0, 1, 2, 3], false);
        let l = r.track.length;
        for (s, previous) in [(-15., 5.), (5., -15.), (l + 5., l - 10.)] {
            let p = r.track.sample(s).0;
            assert!((r.track.locate(p, previous).0 - s).abs() < 0.01);
        }
        let inputs = [Input {
            gas: true,
            ..Input::default()
        }; 4];
        let start = r.drivers[0].pos;
        for _ in 0..300 {
            r.step(&inputs);
        }
        assert_eq!(start, r.drivers[0].pos);
        for _ in 0..190 {
            r.step(&inputs);
        }
        assert!(
            r.drivers
                .iter()
                .all(|d| d.progress > 0. && d.lap(&r.track) == 1)
        );
    }
}
