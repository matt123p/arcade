//! One continuous route per course. Distances are measured along the centre line,
//! so reversing over the stripe cannot award laps.
use super::{
    pinball::{BONUS_TIME, HIT_POINTS, PAD_POINTS, Pinball},
    tracks::{Location, TRACKS},
};
use glam::{Vec2, vec2};
use std::f32::consts::PI;

pub const LAPS: usize = 3;
pub const WIDTH: f32 = 67.;
pub const STEP: f32 = 1. / 120.;
pub const NAMES: [&str; 4] = ["Roadster", "Tank", "Buggy", "Pickup"];
pub const PAINT: [u32; 4] = [0xff473b, 0x268bff, 0xffbc19, 0x1ccb91];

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
    pub location: Location,
    pub crossings: [f32; 3],
    pub path: Vec<Vec2>,
    distance: Vec<f32>,
    pub length: f32,
    pub pads: Vec<Pad>,
    pub ramps: Vec<f32>,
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
            location: TRACKS[id].location,
            crossings: [0.; 3],
            path,
            distance,
            length,
            pads: Vec::new(),
            ramps: Vec::new(),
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
        // Leave room for animals on the inside of the tighter hairpins.
        for (i, s) in track.crossings.iter_mut().enumerate() {
            let start = track.pads[i].s;
            let offset = match (track.location, i) {
                (Location::Blackboard, 2) => -70.,
                (Location::Candy, 2) => 40.,
                (Location::Space, 2) => -25.,
                _ => 0.,
            };
            *s = start + (track.pads[i + 1].s - start) * 0.53 + offset;
        }
        for &i in TRACKS[id].jumps {
            track.ramps.push(track.crossings[i] - 55.);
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
    pub direction: Option<Vec2>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Difficulty {
    Relaxed,
    #[default]
    Sport,
    Expert,
}
impl Difficulty {
    pub fn next(self) -> Self {
        match self {
            Self::Relaxed => Self::Sport,
            Self::Sport => Self::Expert,
            Self::Expert => Self::Relaxed,
        }
    }
}

// Draw a field once at the grid. Separate shuffles keep a fast driver from
// always having the inside lane, even when everyone chooses the same toy.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rival {
    pace: f32,
    lane: f32,
    reaction: f32,
    rhythm: f32,
    phase: f32,
    turn_in: f32,
    pickups: f32,
    aggression: f32,
}

impl Rival {
    fn grid(seed: u64, players: usize) -> [Self; 4] {
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut ranks = [0.; 4];
        let count = 4 - players;
        for (i, rank) in ranks[players..].iter_mut().enumerate() {
            *rank = if count == 1 {
                0.
            } else {
                2. * i as f32 / (count - 1) as f32 - 1.
            };
        }
        let mut lanes = ranks;
        rng.shuffle(&mut ranks[players..]);
        rng.shuffle(&mut lanes[players..]);
        std::array::from_fn(|i| Self {
            pace: ranks[i] + 0.6 * rng.f32() - 0.3,
            lane: 22. * lanes[i] + 14. * rng.f32() - 7.,
            reaction: 0.06 + 0.5 * rng.f32() - 0.055 * ranks[i],
            rhythm: 0.006 + 0.005 * rng.f32(),
            phase: 2. * PI * rng.f32(),
            turn_in: rng.f32() * 18. - 9.,
            pickups: rng.f32(),
            aggression: rng.f32(),
        })
    }
}

struct Controls {
    steering: f32,
    throttle: f32,
}
impl Input {
    fn controls(self, auto: bool, driver: &Driver) -> Controls {
        if let Some(direction) = self.direction {
            // Aim the nose along the shortest arc. Ease off the steering near
            // the target and slow down for tight bends without snapping the car.
            let forward = Vec2::from_angle(driver.angle);
            let error = forward.perp_dot(direction).atan2(forward.dot(direction));
            let bend = (error.abs() / std::f32::consts::FRAC_PI_2).min(1.);
            return Controls {
                steering: (error / 0.35).clamp(-1., 1.),
                throttle: if self.brake {
                    -0.36
                } else {
                    1. - 0.55 * bend * bend
                },
            };
        }
        // Keyboard input turns the wheels. AI requests a change in heading
        // directly, even when a bumper briefly pushes the car backwards.
        let reverse = driver.velocity.dot(Vec2::from_angle(driver.angle)) < -5.;
        let turn = (self.right as i32 - self.left as i32) as f32;
        Controls {
            steering: if reverse { -turn } else { turn },
            throttle: if self.brake {
                -0.36
            } else if self.gas {
                1.
            } else if auto {
                0.81
            } else {
                0.
            },
        }
    }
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
    pub height: f32,
    pub vertical_speed: f32,
    pub score: u32,
    pub spin: f32,
    pub bonus: u32,
    pub bonus_time: f32,
    attack_delay: f32,
    steering: f32,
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
        if self.height > 0. {
            return false;
        }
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

    fn ai(
        &self,
        track: &Track,
        i: usize,
        grid: &[Driver; 4],
        difficulty: Difficulty,
        style: Rival,
    ) -> Controls {
        let (here, tangent) = track.sample(self.progress);
        let (cruise, spread, error) = match difficulty {
            Difficulty::Relaxed => (0.77, 0.065, 17.),
            Difficulty::Sport => (0.878, 0.084, 12.),
            Difficulty::Expert => (0.978, 0.082, 4.),
        };
        // A rival can misjudge its line over a stretch of road. Tie the
        // error to progress so that it varies smoothly, including across laps.
        let phase = self.progress * style.rhythm + style.phase;
        let mut pace = cruise + spread * style.pace + 0.045 * (phase * 0.47).sin();
        let wander = phase.sin();
        let late = (((phase * 0.59).sin() - 0.45) * 2.).clamp(0., 1.);
        let lookahead = self.progress + 66. + style.turn_in - error * late;
        let ahead = track.sample(lookahead).0;
        // Average the tangent across several track segments, including at
        // the lap seam, so the lane offset moves continuously around a bend.
        let dir =
            (track.sample(lookahead + 14.).0 - track.sample(lookahead - 14.).0).normalize_or_zero();
        let bend = ((1. - tangent.dot(dir)) * 12.).clamp(0., 1.);
        pace -= bend * error * (0.002 + late * 0.007);
        let mut lane = style.lane;
        for pad in &track.pads {
            let gap = (pad.s - self.progress).rem_euclid(track.length);
            if gap < 200. {
                // Ease onto the pickup line, then back towards the usual lane.
                let weight = ((200. - gap) / 90.).min(gap / 55.).clamp(0., 1.);
                let attention = match difficulty {
                    Difficulty::Relaxed => (0.35 + 0.65 * style.pickups) * (1. - late),
                    Difficulty::Sport => (0.55 + 0.45 * style.pickups) * (1. - 0.8 * late),
                    Difficulty::Expert => 0.85 + 0.15 * style.pickups,
                };
                lane += (pad.lane - lane) * weight * attention;
                break;
            }
        }
        lane += wander * error;
        // Choose nearby targets equally, with fewer attacks on easier settings.
        let attack = match difficulty {
            Difficulty::Relaxed => wander > 1.15 - style.aggression * 0.45,
            Difficulty::Sport => wander > 0.95 - style.aggression * 0.85,
            Difficulty::Expert => wander > -0.25 - style.aggression,
        };
        let attack = attack && self.attack_delay <= 0.;
        if self.velocity.length() > 85. && tangent.dot(dir) > 0.78 {
            let mut best = f32::INFINITY;
            for (j, rival) in grid.iter().enumerate() {
                if i == j || (self.height - rival.height).abs() > 18. || rival.finish.is_some() {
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
                let priority = delta.length_squared();
                if priority >= best {
                    continue;
                }
                if !attack || rival.power == Some(Power::Shield) {
                    if along <= 0. || side.abs() >= 40. {
                        continue;
                    }
                    // Pick the wider gap, keeping our current side if both fit.
                    let other_lane = (rival.pos - here).dot(tangent.perp());
                    let pass = if other_lane.abs() > 12. {
                        -other_lane.signum()
                    } else if side.abs() > 4. {
                        -side.signum()
                    } else {
                        style.lane.signum()
                    };
                    lane = (other_lane + pass * 44.).clamp(-46., 46.);
                    best = priority;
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
        // Small heading errors need small corrections. Smooth even a sudden
        // target change (e.g. a rival leaving attack range) at the wheel.
        let desired = (diff * 2.6).clamp(-1., 1.);
        let steering = self.steering + (desired - self.steering) * STEP * 15.;
        Controls {
            steering,
            throttle: pace.min(1.),
        }
    }

    // Resolve penetration even at walking speed. A fresh hit also breaks tyre
    // traction briefly, allowing the momentum to carry the lighter toy sideways.
    fn bump(&mut self, other: &mut Self) -> bool {
        let offset = self.pos - other.pos;
        let depth = 36. - offset.length();
        if depth <= 0. || (self.height - other.height).abs() > 18. {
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

    fn take_off(&mut self, track: &Track, previous: f32) -> bool {
        if self.height > 0. || self.progress <= previous {
            return false;
        }
        for &ramp in &track.ramps {
            let since = (self.progress - ramp).rem_euclid(track.length);
            if since >= self.progress - previous {
                continue;
            }
            let speed = self.velocity.dot(track.sample(ramp).1);
            if speed > 65. {
                self.vertical_speed = 180. + speed.min(300.) * 0.32;
                return true;
            }
        }
        false
    }

    fn steer(&mut self, controls: Controls) {
        self.steering = controls.steering;
        self.remaining = (self.remaining - STEP).max(0.);
        if self.remaining == 0. {
            self.power = None;
        }
        self.slide = (self.slide - STEP).max(0.);
        self.spin = (self.spin - STEP).max(0.);
        self.bonus_time = (self.bonus_time - STEP).max(0.);
        self.attack_delay = (self.attack_delay - STEP).max(0.);
        if self.height > 0. || self.vertical_speed > 0. {
            // Momentum carries the car off the lip. Allow a small amount of
            // air steering, but no braking or acceleration until touchdown.
            self.vertical_speed -= 840. * STEP;
            self.height = (self.height + self.vertical_speed * STEP).max(0.);
            if self.height == 0. {
                self.vertical_speed = 0.;
            }
            let turn = self.steering * 1.6 * STEP;
            self.angle += turn;
            self.velocity = Vec2::from_angle(turn).rotate(self.velocity);
            self.pos += self.velocity * STEP;
            return;
        }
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
        let forward = Vec2::from_angle(self.angle);
        let speed = forward.dot(self.velocity);
        self.angle += self.steering * handling * STEP * (0.6 + speed.abs() / 125.).min(1.);
        let forward = Vec2::from_angle(self.angle);
        let turbo = self.power == Some(Power::Turbo);
        let target = controls.throttle * top * if turbo { 1.48 } else { 1. };
        let accel = if controls.throttle < 0. {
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
    Jump,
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
    pub difficulty: Difficulty,
    rivals: [Rival; 4],
    pub auto: bool,
    pub cues: Vec<Cue>,
    bump_delay: f32,
    pub marks: std::collections::VecDeque<(f32, [Vec2; 4])>,
}
impl Race {
    pub fn new(course: usize, players: usize, models: [usize; 4], auto: bool, seed: u64) -> Self {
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
                height: 0.,
                vertical_speed: 0.,
                spin: 0.,
                score: 0,
                bonus: 0,
                bonus_time: 0.,
                attack_delay: 0.,
                steering: 0.,
                finish: None,
                model: models[i],
                stuck: 0.,
                best: progress,
            }
        });
        Self {
            pinball: Pinball::new(&track),
            track,
            drivers,
            time: -3.,
            players,
            difficulty: Difficulty::default(),
            rivals: Rival::grid(seed, players),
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
            let controls = if i >= self.players {
                let style = self.rivals[i];
                if self.time < style.reaction {
                    Controls {
                        steering: 0.,
                        throttle: 0.,
                    }
                } else {
                    d.ai(&self.track, i, &grid, self.difficulty, style)
                }
            } else {
                inputs[i].controls(self.auto, d)
            };
            let braking = controls.throttle < 0.;
            let old = d.pos;
            let prev = Vec2::from_angle(d.angle);
            d.steer(controls);
            let dir = Vec2::from_angle(d.angle);
            if grid[i].height == 0.
                && (dir.perp_dot(d.velocity).abs() > 36. || (braking && d.velocity.length() > 110.))
            {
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
            if d.take_off(&self.track, grid[i].progress) && i < self.players {
                self.cues.push(Cue::Jump);
            }
            if d.collect(&self.track) && i < self.players {
                self.cues.push(Cue::Boost);
            }
            if progress > d.best + 5. {
                d.best = progress;
                d.stuck = 0.;
            } else if self.auto
                || i >= self.players
                || inputs[i].gas
                || inputs[i].brake
                || inputs[i].direction.is_some()
            {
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
    fn ramps_launch_once_per_forward_pass_and_land_on_the_road() {
        let mut jumping = 0;
        for (id, course) in TRACKS.iter().enumerate() {
            assert!(TRACKS[..id].iter().all(|c| c.location != course.location));
            let mut race = Race::new(id, 1, [0; 4], true, 0);
            jumping += usize::from(!race.track.ramps.is_empty());
            race.time = 0.;
            for d in &mut race.drivers[1..] {
                d.finish = Some(0.);
            }
            for ramp in race.track.ramps.clone() {
                let d = &mut race.drivers[0];
                let s = ramp + race.track.length;
                let (pos, dir) = race.track.sample(s - 1.);
                d.progress = s + 1.;
                d.velocity = -dir * 190.;
                assert!(!d.take_off(&race.track, s - 1.));
                d.velocity = dir * 190.;
                assert!(!d.take_off(&race.track, s + 2.));
                d.progress = s - 1.;
                d.pos = pos;
                d.angle = dir.to_angle();
                race.cues.clear();
                let mut peak = 0.0_f32;
                for _ in 0..95 {
                    race.step(&[Input::default(); 4]);
                    let d = &race.drivers[0];
                    peak = peak.max(d.height);
                    if d.height > 18. {
                        let mut air = *d;
                        let mut ground = *d;
                        ground.height = 0.;
                        assert!(!air.bump(&mut ground));
                        assert_eq!(air.pos, ground.pos);
                    }
                }
                assert!(peak > 28., "{}", course.name);
                assert_eq!(race.cues.iter().filter(|&&c| c == Cue::Jump).count(), 1);
                assert_eq!(race.drivers[0].height, 0.);
                assert!(race.drivers[0].progress > s + 65.);
            }
        }
        assert!((2..TRACKS.len()).contains(&jumping));
    }

    #[test]
    fn touch_driver_can_finish_every_course() {
        for course in 0..TRACKS.len() {
            let mut race = Race::new(course, 1, [0, 1, 2, 3], false, 0);
            let mut inputs = [Input::default(); 4];
            for tick in 0..120 * 100 {
                // Point along the road eight times per second, without gas or brake.
                if tick % 15 == 0 {
                    let d = race.drivers[0];
                    let target = race.track.sample(d.progress + 70.).0;
                    inputs[0].direction = Some((target - d.pos).normalize_or_zero());
                }
                race.step(&inputs);
                if race.drivers[0].finish.is_some() {
                    break;
                }
            }
            assert!(race.drivers[0].finish.is_some(), "course {course}");
        }
    }

    #[test]
    fn held_touch_direction_straightens_every_car_and_brake_overrides_gas() {
        let race = Race::new(0, 1, [0, 1, 2, 3], false, 0);
        for mut d in race.drivers {
            for heading in [Vec2::Y, -Vec2::Y, Vec2::new(-0.7, -0.3), Vec2::X] {
                let mut input = Input {
                    direction: Some(heading),
                    ..Default::default()
                };
                let distance = |angle| Vec2::from_angle(angle).distance(heading.normalize());
                let mut previous = distance(d.angle);
                for _ in 0..360 {
                    let controls = input.controls(false, &d);
                    if previous > 1. {
                        assert!(controls.throttle < 0.8);
                    }
                    d.steer(controls);
                    let error = distance(d.angle);
                    assert!(
                        error <= previous + 1e-5,
                        "{heading:?} {previous} -> {error}"
                    );
                    previous = error;
                }
                assert!(previous < 0.001);
                let speed = d.velocity.length();
                d.steer(Input::default().controls(false, &d));
                assert!(speed > 150. && d.velocity.length() < speed && d.velocity.length() > 0.);
                input.brake = true;
                for _ in 0..120 {
                    d.steer(input.controls(false, &d));
                }
                assert!(d.velocity.dot(heading) < 0.);
            }
        }
    }

    #[test]
    fn pads_require_accurate_forward_driving_and_reset_each_lap() {
        for course in 0..TRACKS.len() {
            let race = Race::new(course, 1, [0, 1, 2, 3], true, 0);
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
                    d.steer(Input::default().controls(false, &d));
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
        let race = Race::new(0, 2, [0; 4], false, 0);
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
                b.steer(Input::default().controls(true, &b));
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
        let mut race = Race::new(0, 1, [0, 1, 2, 3], true, 0);
        let (pos, dir) = race.track.sample(0.);
        for (i, d) in race.drivers.iter_mut().enumerate().take(2) {
            d.angle = dir.to_angle();
            d.progress = 0.;
            d.pos = pos + dir.perp() * if i == 0 { -40. } else { 0. };
            d.velocity = dir * 160.;
        }
        let cpu = race.drivers[1];
        let style = Rival {
            lane: 18.,
            aggression: 1.,
            ..race.rivals[1]
        };
        let steer = |grid: &[Driver; 4]| {
            cpu.ai(&race.track, 1, grid, Difficulty::Expert, style)
                .steering
        };
        assert!(steer(&race.drivers) < 0.);
        race.drivers[0].power = Some(Power::Shield);
        assert!(steer(&race.drivers) > 0.);
    }

    #[test]
    fn throttle_alone_cannot_beat_the_field() {
        for (course, info) in TRACKS.iter().enumerate() {
            let mut race = Race::new(course, 1, [0, 1, 2, 3], true, 0);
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
    fn rivals_turn_smoothly_across_all_courses() {
        // Measure heading changes away from walls, pinball kicks and power
        // transitions. A snap from straight to full lock exceeds 3 rad/s.
        for difficulty in [Difficulty::Relaxed, Difficulty::Sport, Difficulty::Expert] {
            let mut abrupt = 0;
            let mut frames = 0;
            let mut total = 0.;
            for course in 0..TRACKS.len() {
                let mut r = Race::new(course, 0, [0, 1, 2, 3], true, 0);
                r.difficulty = difficulty;
                r.time = 0.;
                let mut previous = [None; 4];
                for _ in 0..120 * 25 {
                    let before = r.drivers;
                    r.step(&[Input::default(); 4]);
                    for (i, d) in r.drivers.iter().enumerate() {
                        let last = before[i];
                        let offset = d.pos.distance(r.track.sample(d.progress).0);
                        if d.finish.is_some()
                            || d.slide > 0.
                            || offset > WIDTH - 17.
                            || d.velocity.length() < 80.
                            || d.power() != last.power()
                        {
                            previous[i] = None;
                            continue;
                        }
                        let rate =
                            Vec2::from_angle(last.angle).angle_to(Vec2::from_angle(d.angle)) / STEP;
                        if let Some(old) = previous[i] {
                            let change = f32::abs(rate - old);
                            if change > 3. {
                                abrupt += 1;
                            }
                            total += change;
                            frames += 1;
                        }
                        previous[i] = Some(rate);
                    }
                }
            }
            let mean = total / frames as f32;
            println!(
                "{difficulty:?}: {abrupt} abrupt turns in {frames} samples, mean change {mean:.3} rad/s"
            );
            assert!(
                frames > 0 && mean < 0.12 && abrupt * 1000 < frames,
                "{difficulty:?}"
            );
        }
    }
    #[test]
    fn race_seed_varies_only_the_rivals() {
        for players in 0..=4 {
            let a = Rival::grid(25, players);
            assert_eq!(a, Rival::grid(25, players));
            let b = Rival::grid(73, players);
            for i in players..4 {
                assert_ne!(a[i], b[i]);
                for j in i + 1..4 {
                    assert!((a[i].lane - a[j].lane).abs() > 0.5);
                    assert!((a[i].pace - a[j].pace).abs() > 0.06);
                }
            }
        }
        let mut a = Race::new(0, 4, [0, 1, 2, 3], true, 25);
        let mut b = Race::new(0, 4, [0, 1, 2, 3], true, 73);
        for _ in 0..600 {
            a.step(&[Input::default(); 4]);
            b.step(&[Input::default(); 4]);
        }
        assert_eq!(a.drivers.map(|d| d.pos), b.drivers.map(|d| d.pos));
    }

    // The same player checks the centre line eight times per second and
    // occasionally misses a turn-in. The second run adds gas on straights.
    const RUNS: usize = 4 * TRACKS.len();
    fn benchmark(accelerate: bool) -> [usize; 3] {
        let mut wins = [0; 3];
        for (index, difficulty) in [Difficulty::Relaxed, Difficulty::Sport, Difficulty::Expert]
            .into_iter()
            .enumerate()
        {
            let mut leader = 0.;
            let mut pairs = 0;
            let mut close = 0;
            let mut leaders = [0; 4];
            let mut fastest = [[false; 4]; TRACKS.len()];
            let mut spread = 0.;
            for run in 0..RUNS {
                let course = run % TRACKS.len();
                let mut race = Race::new(course, 1, [0, 1, 2, 3], true, run as u64);
                race.difficulty = difficulty;
                let mut keys = [Input::default(); 4];
                let mut first = 0.;
                for tick in 0..120 * 85 {
                    if tick % 15 == 0 {
                        let d = race.drivers[0];
                        let target = race.track.sample(d.progress + 70.).0;
                        let error = Vec2::from_angle(d.angle).angle_to(target - d.pos);
                        keys[0].left = error < -0.10;
                        keys[0].right = error > 0.10;
                        keys[0].gas = accelerate && error.abs() < 0.25;
                        if tick % 660 < 45 {
                            keys[0] = Input::default();
                        }
                    }
                    race.step(&keys);
                    if first == 0. && race.drivers[1..].iter().any(|d| d.finish.is_some()) {
                        first = race.time;
                    }
                    // Sample pairs within two car lengths every quarter second,
                    // excluding the standing start and any finished drivers.
                    if race.time >= 3. && first == 0. && tick % 30 == 0 {
                        for i in 1..4 {
                            for j in i + 1..4 {
                                pairs += 1;
                                close += usize::from(
                                    race.drivers[i].pos.distance(race.drivers[j].pos) < 72.,
                                );
                            }
                        }
                    }
                    if race.drivers.iter().all(|d| d.finish.is_some()) {
                        break;
                    }
                }
                assert!(race.drivers.iter().all(|d| d.finish.is_some()));
                let order = race.order();
                wins[index] += usize::from(order[0] == 0);
                leader += first;
                let mut ai = order.into_iter().filter(|&id| id != 0);
                let winner = ai.next().unwrap();
                leaders[winner] += 1;
                fastest[course][winner] = true;
                spread += race.drivers[ai.next_back().unwrap()].finish.unwrap() - first;
            }
            let nearby = close as f32 / pairs as f32;
            let varied = fastest
                .iter()
                .filter(|ids| ids.iter().filter(|&&v| v).count() > 1)
                .count();
            println!(
                "{difficulty:?} wins {}, CPU leaders {leaders:?}, varied {varied}, close {:.1}%, leader {:.2}s, spread {:.2}s",
                wins[index],
                nearby * 100.,
                leader / RUNS as f32,
                spread / RUNS as f32
            );
            if difficulty == Difficulty::Sport {
                assert!(leaders[1..].iter().all(|&n| n > 0));
                assert!(varied >= TRACKS.len() / 2);
                assert!(nearby < 0.14);
            }
        }
        wins
    }

    #[test]
    fn sport_rewards_acceleration_and_sits_between_relaxed_and_expert() {
        let auto = benchmark(false);
        let gas = benchmark(true);
        assert!(auto[0] >= RUNS * 6 / 10 && auto[0] > auto[1], "{auto:?}");
        assert!(auto[1] >= RUNS / 5, "{auto:?}");
        assert!(gas[1] > auto[1] && gas[1] > gas[2], "{gas:?} vs {auto:?}");
        assert!(auto[1] + gas[1] < RUNS * 3 / 2, "{gas:?} vs {auto:?}");
    }

    #[test]
    fn grid_finishes_all_courses() {
        for course in 0..TRACKS.len() {
            for shift in 0..4 {
                let mut race =
                    Race::new(course, 0, std::array::from_fn(|i| (i + shift) % 4), true, 0);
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
        let mut r = Race::new(0, 4, [0, 1, 2, 3], false, 0);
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
