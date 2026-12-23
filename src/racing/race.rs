//! One continuous route per course. Distances are measured along the centre line,
//! so reversing over the stripe cannot award laps.
use super::{
    hazards::{Hazard, Kind, Surface},
    pinball::{BONUS_TIME, HIT_POINTS, PAD_POINTS, Pinball},
    tracks::{Location, TRACKS},
};
use glam::{Vec2, vec2};
use std::f32::consts::PI;

pub const LAPS: usize = 3;
pub const WIDTH: f32 = 73.;
const PAD_COUNT: usize = 16;
pub const STEP: f32 = 1. / 120.;
pub const NAMES: [&str; 4] = ["Roadster", "Tank", "Buggy", "Pickup"];
pub const RACERS: usize = 6;
pub const SCALE: f32 = 4.;
pub const PAINT: [u32; RACERS] = [0xff473b, 0x268bff, 0xffbc19, 0x1ccb91, 0xc28cff, 0xff81bc];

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
    pub hazards: Vec<Hazard>,
    pub props: Vec<super::scenery::props::Prop>,
}
impl Track {
    pub fn new(id: usize) -> Self {
        let corners = TRACKS[id].corners;
        let n = corners.len();
        let at = |i: usize| {
            let (x, y) = corners[i % n];
            vec2(x as f32, y as f32) * SCALE
        };
        let mut path = Vec::new();
        let mut distance = vec![0.];
        for i in 0..n {
            let [a, b, c, d] = [i + n - 1, i, i + 1, i + 2].map(at);
            for j in 0..48 {
                let t = j as f32 / 48.;
                let pt = b + 0.5
                    * t
                    * ((c - a)
                        + t * ((2. * a - 5. * b + 4. * c - d) + t * (-a + 3. * b - 3. * c + d)));
                // Add a chicane on long straights, leaving the grid and seam straight.
                let span = c - b;
                let pt = if i > 0 && i + 1 < n && span.length() > 660. {
                    let wave = (PI * t).sin().powi(2) * (2. * PI * t).sin();
                    pt + span.normalize().perp() * wave * 85.
                } else {
                    pt
                };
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
            hazards: Vec::new(),
            props: Vec::new(),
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
        // The four original pads mark sector boundaries for the pinball targets.
        // Place three more between the spring, crossing and lamp bank in each.
        for i in 0..4 {
            let start = track.pads[i];
            let gap = (track.pads[(i + 1) % 4].s - start.s).rem_euclid(length);
            for (j, fraction) in [0.12, 0.39, 0.88].into_iter().enumerate() {
                let s = (start.s + gap * fraction) % length;
                let (p, dir) = track.sample(s);
                let lane = start.lane * [-0.8, 1., -1.][j];
                track.pads.push(Pad {
                    s,
                    center: p + dir.perp() * lane,
                    dir,
                    lane,
                    power: Power::ALL[(i + id + j + 1) % Power::ALL.len()],
                });
            }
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
        // Only nearby segments can count towards a lap. Wrap the search
        // across the start line without scanning the entire enlarged circuit.
        let start = (progress - 100.).rem_euclid(self.length);
        let mut i = self
            .distance
            .partition_point(|&d| d <= start)
            .saturating_sub(1)
            .min(self.path.len() - 2);
        let mut remaining = 200. + start - self.distance[i];
        while remaining >= 0. {
            let pair = &self.path[i..=i + 1];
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
            remaining -= self.distance[i + 1] - self.distance[i];
            i = (i + 1) % (self.path.len() - 1);
        }
        found
    }
}

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub gas: bool,
    pub brake: bool,
    pub jump: bool,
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
    fn grid(seed: u64, players: usize) -> [Self; RACERS] {
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut ranks = [0.; RACERS];
        let count = RACERS - players;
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
            pace: ranks[i] + 0.29 * rng.f32() - 0.145,
            lane: 22. * lanes[i] + 7. * rng.f32() - 3.5,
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
    pub(super) fn heading(self) -> Option<Vec2> {
        // A D-pad or keyboard takes priority over a displaced analog stick.
        let digital = vec2(
            (self.right as i8 - self.left as i8) as f32,
            (self.down as i8 - self.up as i8) as f32,
        );
        digital.try_normalize().or(self.direction)
    }

    fn controls(self, driver: &Driver) -> Controls {
        // Aim along the shortest arc in screen space, even when reversing.
        let heading = self.heading();
        let error = heading.map_or(0., |target| Vec2::from_angle(driver.angle).angle_to(target));
        let bend = (error.abs() / std::f32::consts::FRAC_PI_2).min(1.);
        let throttle = if self.brake {
            -0.36
        } else if self.gas {
            1. - 0.55 * bend * bend
        } else if heading.is_some() {
            0.94 - 0.49 * bend * bend
        } else {
            0.
        };
        Controls {
            steering: (error / 0.35).clamp(-1., 1.),
            throttle,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Crash {
    Fall,
    Explosion,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Coat {
    pub color: u32,
    pub amount: f32,
}
impl Coat {
    pub fn over(self, base: u32) -> u32 {
        let channel = |shift: u32| {
            let a = ((base >> shift) & 255) as f32;
            let b = ((self.color >> shift) & 255) as f32;
            ((a + (b - a) * self.amount).round() as u32) << shift
        };
        channel(16) | channel(8) | channel(0)
    }
}

pub const TOY_SCALE: f32 = 0.91;
pub const TOY_TILT: f32 = 0.46;
pub fn wheel_gauge(model: usize) -> f32 {
    match model {
        0 => 12.4,
        1 => 13.,
        _ => 14.,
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
    collected: [usize; PAD_COUNT],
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
    pub outside: f32,
    pub crash: Option<Crash>,
    pub crash_time: f32,
    pub wet: f32,
    pub spray: u32,
    surface: Option<Surface>,
    pub paint: [Coat; 4],
    pub boost: f32,
    jump_held: bool,
    jump_delay: f32,
    bumper_delay: f32,
    safe_progress: f32,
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
        grid: &[Driver; RACERS],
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

    fn jump(&mut self, pressed: bool) -> bool {
        self.jump_delay = (self.jump_delay - STEP).max(0.);
        let start = pressed
            && !self.jump_held
            && self.jump_delay == 0.
            && self.height == 0.
            && self.vertical_speed <= 0.
            && self.outside == 0.;
        self.jump_held = pressed;
        if start {
            self.vertical_speed = 275.;
            self.jump_delay = 1.1;
        }
        start
    }

    fn wreck(&mut self, crash: Crash) {
        self.crash = Some(crash);
        self.crash_time = 0.7;
        self.velocity = Vec2::ZERO;
        self.outside = 0.;
        self.height = 0.;
        self.vertical_speed = 0.;
        self.power = None;
        self.boost = 0.;
        self.wet = 0.;
        self.surface = None;
        self.paint = [Coat::default(); 4];
        self.slide = 0.;
        self.spin = 0.;
    }

    fn respawn(&mut self, track: &Track) {
        self.progress = self.safe_progress;
        let (pos, dir) = track.sample(self.progress);
        self.pos = pos;
        self.angle = dir.to_angle();
        self.velocity = dir * 50.;
        self.stuck = 0.;
        self.best = self.progress;
        self.crash = None;
    }

    pub fn yaw(&self) -> f32 {
        self.angle + self.spin / super::pinball::SPIN_TIME * 2. * PI
    }

    // Project the four ground contact points with the same transform as the
    // model. Rear pair first, then front, negative Y before positive Y.
    fn wheels(&self) -> [Vec2; 4] {
        let f = Vec2::from_angle(self.yaw());
        let gauge = wheel_gauge(self.model);
        let scale = vec2(1., TOY_TILT.cos()) * TOY_SCALE;
        [(-14., -gauge), (-14., gauge), (14., -gauge), (14., gauge)]
            .map(|(x, y)| self.pos + f.rotate(vec2(x, y)) * scale)
    }

    fn contact(&mut self, hazard: Hazard) -> Option<Cue> {
        if self.height > 0. || self.vertical_speed > 0. {
            return None;
        }
        if let Kind::Area(area) = hazard.kind
            && let Some(color) = area.residue()
        {
            if !matches!(self.power, Some(Power::Grip | Power::Shield))
                && self.pos.distance_squared(hazard.pos) < 110. * 110.
            {
                for (wheel, pos) in self.wheels().into_iter().enumerate() {
                    if hazard.touches(pos) {
                        self.paint[wheel] = Coat { color, amount: 1. };
                        self.surface = Some(area);
                        if matches!(area, Surface::Coffee | Surface::Juice) {
                            self.wet = 0.22;
                            self.spray = if area == Surface::Coffee {
                                0xd78c50
                            } else {
                                0xffcf54
                            };
                        }
                    }
                }
            }
            return None;
        }
        if !hazard.touches(self.pos) {
            return None;
        }
        match hazard.kind {
            Kind::Area(Surface::Dune) => {
                // Launch on the crest in either travel direction.
                if (self.pos - hazard.pos).perp_dot(hazard.dir).abs() < 2.
                    && self.velocity.perp_dot(hazard.dir).abs() > 65.
                {
                    self.vertical_speed = 255.;
                    return Some(Cue::Jump);
                }
            }
            Kind::Area(area) if !matches!(self.power, Some(Power::Grip | Power::Shield)) => {
                self.surface = Some(area);
                if area == Surface::Water {
                    self.spray = 0x9bedff;
                    self.wet = 0.22;
                }
            }
            Kind::Hole => {
                // Respawn past the far lip so holding gas cannot loop into the pit.
                self.safe_progress = self.progress + 54.;
                self.wreck(Crash::Fall);
                return Some(Cue::Bump);
            }
            Kind::Bumper if self.bumper_delay <= 0. => {
                let away = (self.pos - hazard.pos)
                    .try_normalize()
                    .unwrap_or(hazard.dir.perp());
                self.launch((away + hazard.dir * 0.75).normalize(), 190., 0.26);
                self.bumper_delay = 0.65;
                return Some(Cue::Bump);
            }
            Kind::Boost if self.velocity.dot(hazard.dir) > 20. && self.boost <= 0. => {
                self.boost = 0.95;
                return Some(Cue::Boost);
            }
            _ => {}
        }
        None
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
        self.bumper_delay = (self.bumper_delay - STEP).max(0.);
        self.wet = (self.wet - STEP).max(0.);
        self.boost = (self.boost - STEP).max(0.);
        self.remaining = (self.remaining - STEP).max(0.);
        if self.remaining == 0. {
            self.power = None;
        }
        self.slide = (self.slide - STEP).max(0.);
        self.spin = (self.spin - STEP).max(0.);
        self.bonus_time = (self.bonus_time - STEP).max(0.);
        self.attack_delay = (self.attack_delay - STEP).max(0.);
        if self.height > 0. || self.vertical_speed > 0. {
            self.surface = None;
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
        if self.wet > 0. {
            grip *= 0.045;
            handling *= 0.28;
        }
        // Contact is refreshed after each physics step. Oil removes steering
        // only inside the slick, so braking and jumping remain available.
        let pace = match self.surface.take() {
            Some(Surface::Oil) => {
                self.steering = 0.;
                grip *= 0.05;
                1.
            }
            Some(Surface::Water | Surface::Coffee | Surface::Juice) => 0.63,
            Some(Surface::Sand) => 0.52,
            Some(Surface::Paint(_)) => 0.6,
            Some(Surface::Chalk) => 0.75,
            Some(Surface::Syrup | Surface::Chocolate) => 0.55,
            _ => 1.,
        };
        let forward = Vec2::from_angle(self.angle);
        let speed = forward.dot(self.velocity);
        self.angle += self.steering * handling * STEP * (0.6 + speed.abs() / 125.).min(1.);
        let forward = Vec2::from_angle(self.angle);
        let turbo = self.power == Some(Power::Turbo) || self.boost > 0.;
        let target = controls.throttle * top * pace * if turbo { 1.48 } else { 1. };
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
    pub drivers: [Driver; RACERS],
    pub time: f32,
    pub players: usize,
    pub difficulty: Difficulty,
    rivals: [Rival; RACERS],
    pub cues: Vec<Cue>,
    bump_delay: f32,
    pub marks: std::collections::VecDeque<(f32, [Vec2; 4], Option<Coat>)>,
}
impl Race {
    pub fn new(course: usize, players: usize, models: [usize; RACERS], seed: u64) -> Self {
        let mut track = Track::new(course);
        let pinball = Pinball::new(&track);
        track.hazards = Hazard::layout(&track, &pinball, seed);
        track.props = super::scenery::props::scatter(&track);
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
                collected: [0; PAD_COUNT],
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
                outside: 0.,
                crash: None,
                crash_time: 0.,
                wet: 0.,
                spray: 0x9bedff,
                surface: None,
                paint: [Coat::default(); 4],
                boost: 0.,
                jump_held: false,
                jump_delay: 0.,
                bumper_delay: 0.,
                safe_progress: progress,
                stuck: 0.,
                best: progress,
            }
        });
        Self {
            pinball,
            track,
            drivers,
            time: -3.,
            players,
            difficulty: Difficulty::default(),
            rivals: Rival::grid(seed, players),
            cues: vec![Cue::Tick],
            bump_delay: 0.,
            marks: Default::default(),
        }
    }
    pub fn order(&self) -> [usize; RACERS] {
        let mut order = std::array::from_fn(|i| i);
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
        while self
            .marks
            .front()
            .is_some_and(|(t, _, _)| self.time - t > 2.)
        {
            self.marks.pop_front();
        }
        let grid = self.drivers;
        for (i, d) in self.drivers.iter_mut().enumerate() {
            if d.finish.is_some() {
                continue;
            }
            if d.crash.is_some() {
                d.crash_time -= STEP;
                if d.crash_time <= 0. {
                    d.respawn(&self.track);
                }
                continue;
            }
            let jump = if i < self.players {
                inputs[i].jump
            } else {
                // CPU drivers jump only if their current line intersects a hole.
                self.track
                    .hazards
                    .iter()
                    .any(|h| h.kind == Kind::Hole && h.touches(d.pos + d.velocity * 0.32))
            };
            if d.jump(jump) && i < self.players {
                self.cues.push(Cue::Jump);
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
                inputs[i].controls(d)
            };
            let braking = controls.throttle < 0.;
            d.steer(controls);
            if grid[i].height == 0. && d.height == 0. {
                let dir = Vec2::from_angle(d.yaw());
                let skid =
                    dir.perp_dot(d.velocity).abs() > 36. || (braking && d.velocity.length() > 110.);
                if skid || d.paint.iter().any(|p| p.amount > 0.) {
                    let prev = Vec2::from_angle(grid[i].yaw());
                    // Use only paint already picked up at the start of this
                    // step. Newly reached spills are sampled after movement.
                    for (j, (start, end)) in
                        grid[i].wheels().into_iter().zip(d.wheels()).enumerate()
                    {
                        let coat = &mut d.paint[j];
                        let distance = start.distance(end);
                        if distance == 0. {
                            continue;
                        }
                        let (width, paint) = if coat.amount > 0. {
                            let loaded = *coat;
                            coat.amount = (coat.amount - distance / 220.).max(0.);
                            (1.5 + 1.5 * loaded.amount, Some(loaded))
                        } else if skid && j < 2 {
                            (1.55, None)
                        } else {
                            continue;
                        };
                        let a = prev.perp() * width;
                        let b = dir.perp() * width;
                        self.marks.push_back((
                            self.time,
                            [start - a, start + a, end + b, end - b],
                            paint,
                        ));
                    }
                }
            }
        }
        let mut bump = false;
        for i in 1..RACERS {
            let (prev, rest) = self.drivers.split_at_mut(i);
            let a = &mut rest[0];
            if a.finish.is_some() || a.crash.is_some() {
                continue;
            }
            for b in prev
                .iter_mut()
                .filter(|d| d.finish.is_none() && d.crash.is_none())
            {
                bump |= a.bump(b);
            }
        }
        for (i, d) in self.drivers.iter_mut().enumerate() {
            if d.finish.is_some() || d.crash.is_some() {
                continue;
            }
            let old_lap = d.lap(&self.track);
            let (progress, center) = self.track.locate(d.pos, d.progress);
            d.progress = progress;
            let offset = d.pos - center;
            let distance = offset.length();
            if (d.height > 0. || d.outside > 0.) && distance > WIDTH {
                // A jump clears the rail. No pickups, lap credit or automatic
                // stuck recovery until the driver actually regains the road.
                // The table edge is solid even when the track rail is cleared.
                d.pos = d.pos.clamp(
                    Vec2::splat(34.),
                    vec2(1200., 800.) * SCALE - Vec2::splat(34.),
                );
                d.outside += STEP;
                if d.outside + 0.0001 >= 5. {
                    d.wreck(Crash::Explosion);
                    if i < self.players {
                        self.cues.push(Cue::Bump);
                    }
                }
                continue;
            } else if d.height == 0. && distance > WIDTH - 11. {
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
            d.outside = 0.;
            d.safe_progress = progress;
            for &hazard in &self.track.hazards {
                if let Some(cue) = d.contact(hazard) {
                    if i < self.players {
                        self.cues.push(cue);
                    }
                    break;
                }
            }
            if d.crash.is_some() {
                continue;
            }
            if d.take_off(&self.track, grid[i].progress) && i < self.players {
                self.cues.push(Cue::Jump);
            }
            if d.collect(&self.track) && i < self.players {
                self.cues.push(Cue::Boost);
            }
            // Only rescue the AI. Reversing, braking or turning around is a
            // valid player choice, even when it costs several seconds.
            if i >= self.players {
                if progress > d.best + 5. {
                    d.best = progress;
                    d.stuck = 0.;
                } else {
                    d.stuck += STEP;
                    if d.stuck > 3. {
                        d.respawn(&self.track);
                    }
                }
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
    fn solo() -> Race {
        let mut race = Race::new(0, 1, [0; RACERS], 3);
        race.time = 0.;
        for d in &mut race.drivers[1..] {
            d.finish = Some(0.);
        }
        race
    }

    #[test]
    fn reversing_never_recentres_a_player() {
        let mut race = solo();
        race.track.hazards.clear();
        let mut keys = [Input::default(); 4];
        keys[0].brake = true;
        for _ in 0..480 {
            let before = race.drivers[0].pos;
            race.step(&keys);
            assert!(race.drivers[0].pos.distance(before) < 1.);
        }
        assert!(race.drivers[0].progress < -300.);
    }

    #[test]
    fn jump_clears_a_hole_and_holding_does_not_repeat() {
        for jump in [false, true] {
            let mut race = solo();
            let (p, dir) = race.track.sample(0.);
            race.track.hazards = vec![Hazard {
                pos: p,
                dir,
                s: 0.,
                kind: Kind::Hole,
            }];
            let d = &mut race.drivers[0];
            d.pos = p - dir * 65.;
            d.progress = -65.;
            d.velocity = dir * 205.;
            let mut inputs = [Input::default(); 4];
            inputs[0].jump = jump;
            inputs[0].gas = true;
            for _ in 0..36 {
                race.step(&inputs);
            }
            let d = race.drivers[0];
            if jump {
                assert!(d.height > 36. && d.crash.is_none());
            } else {
                assert_eq!(d.crash, Some(Crash::Fall));
            }
            for _ in 0..132 {
                race.step(&inputs);
            }
            let d = race.drivers[0];
            assert!(d.progress > 21. && d.crash.is_none());
            assert_eq!(d.height, 0.);
            assert_eq!(
                race.cues.iter().filter(|&&c| c == Cue::Jump).count(),
                usize::from(jump)
            );
        }
    }

    #[test]
    fn leaving_the_road_by_air_gives_five_seconds_to_recover() {
        for return_early in [true, false] {
            let mut race = solo();
            let (p, dir) = race.track.sample(0.);
            let d = &mut race.drivers[0];
            d.pos = p + dir.perp() * (WIDTH - 12.);
            d.angle = dir.perp().to_angle();
            d.velocity = dir.perp() * 150.;
            d.progress = 0.;
            let mut keys = [Input::default(); 4];
            keys[0].jump = true;
            for _ in 0..30 {
                race.step(&keys);
                if race.drivers[0].outside > 0. {
                    break;
                }
            }
            assert!(race.drivers[0].outside > 0.);
            for _ in 0..598 {
                race.step(&keys);
            }
            let d = &mut race.drivers[0];
            assert!(d.outside > 4.98 && d.crash.is_none());
            if return_early {
                d.pos = p;
            }
            race.step(&keys);
            let d = race.drivers[0];
            assert_eq!(d.outside, 0.);
            assert_eq!(d.crash, (!return_early).then_some(Crash::Explosion));
            for _ in 0..90 {
                race.step(&keys);
            }
            let d = race.drivers[0];
            assert!(d.crash.is_none() && d.pos.distance(race.track.sample(d.progress).0) < WIDTH);
        }
    }

    #[test]
    fn dense_courses_leave_the_grid_and_pickups_clear() {
        for course in 0..TRACKS.len() {
            let race = Race::new(course, 1, [0, 1, 2, 3, 1, 0], 0);
            let track = &race.track;
            println!(
                "course {course}: {} props, {} hazards and boosts",
                track.props.len(),
                track.hazards.len()
            );
            assert!(track.props.len() >= 160);
            assert!(track.hazards.len() >= 40);
            for &surface in track.location.surfaces() {
                assert!(track.hazards.iter().any(|h| h.kind == Kind::Area(surface)));
            }
            for power in Power::ALL {
                assert_eq!(track.pads.iter().filter(|p| p.power == power).count(), 4);
            }
            for h in &track.hazards {
                assert!(h.s > 200. && h.s < track.length - 200.);
                assert!(track.pads.iter().all(|p| p.center.distance(h.pos) > 48.));
            }
        }
    }

    fn patch(pos: Vec2, surface: Surface) -> Hazard {
        Hazard {
            kind: Kind::Area(surface),
            pos,
            dir: Vec2::Y,
            s: 0.,
        }
    }

    #[test]
    fn spills_slow_cars_and_oil_locks_steering_only_inside() {
        let mut car = solo().drivers[0];
        car.angle = 0.;
        car.velocity = Vec2::X * 230.;
        let input = || Controls {
            steering: 1.,
            throttle: 1.,
        };
        for surface in [
            Surface::Sand,
            Surface::Water,
            Surface::Paint(0xff438b),
            Surface::Chalk,
            Surface::Syrup,
            Surface::Chocolate,
        ] {
            let mut d = car;
            let h = patch(d.pos, surface);
            assert!(!h.touches(d.pos - Vec2::Y * 55.));
            d.contact(h);
            d.steer(Controls {
                steering: 0.,
                throttle: 1.,
            });
            assert!(d.velocity.length() < 230.);
        }
        let oil = patch(car.pos, Surface::Oil);
        car.contact(oil);
        car.steer(input());
        assert_eq!(car.angle, 0.);
        car.pos += Vec2::X * 60.;
        car.contact(oil);
        car.steer(input());
        assert!(car.angle > 0.);
    }

    #[test]
    fn dune_launches_at_speed_and_jumps_bypass_spills() {
        let mut d = solo().drivers[0];
        let dune = patch(d.pos, Surface::Dune);
        assert_eq!(d.contact(dune), None);
        d.velocity = Vec2::X * 190.;
        assert_eq!(d.contact(dune), Some(Cue::Jump));
        assert!(d.vertical_speed > 0.);
        d.contact(patch(d.pos, Surface::Paint(0xff438b)));
        assert!(d.paint.iter().all(|p| p.amount == 0.));
    }

    #[test]
    fn spilled_drinks_aquaplane_and_only_coat_the_wheels_in_contact() {
        for area in [Surface::Coffee, Surface::Juice] {
            let mut d = solo().drivers[0];
            d.angle = 0.;
            let h = patch(d.pos + vec2(0., 35.), area);
            d.contact(h);
            assert!(d.wet > 0.);
            for (i, point) in d.wheels().into_iter().enumerate() {
                assert_eq!(d.paint[i].amount > 0., h.touches(point));
            }
            assert_eq!(d.paint[0].amount, 0.);
            assert_eq!(d.paint[2].amount, 0.);
            assert!(
                d.paint
                    .iter()
                    .any(|coat| Some(coat.color) == area.residue())
            );
        }
    }

    #[test]
    fn only_wheels_that_cross_paint_leave_fading_tracks() {
        let mut r = solo();
        let color = 0xff438b;
        let d = &mut r.drivers[0];
        d.angle = 0.;
        d.velocity = Vec2::X * 160.;
        // Graze the pool with only the positive-Y side of the vehicle.
        let h = patch(d.pos + vec2(51., 35.), Surface::Paint(color));
        r.track.hazards = vec![h];
        let mut input = [Input::default(); 4];
        input[0].gas = true;
        for _ in 0..60 {
            r.step(&input);
            if r.drivers[0].paint[3].amount > 0. {
                break;
            }
        }
        let d = &r.drivers[0];
        assert_eq!(d.paint.map(|p| p.amount), [0., 0., 0., 1.]);
        assert!(r.marks.is_empty());
        let first = d.wheels()[3];
        assert!(h.touches(first));
        r.step(&input);
        let (_, points, coat) = r.marks[0];
        assert!(((points[0] + points[1]) * 0.5).distance(first) < 0.001);
        assert_eq!(coat.unwrap().color, color);
        for _ in 0..125 {
            r.step(&input);
            let paint = r.drivers[0].paint;
            assert_eq!((paint[0].amount, paint[2].amount), (0., 0.));
        }
        let paint = r.drivers[0].paint;
        assert!(paint[1].amount > paint[3].amount && paint[1].amount < 1.);
        assert!(r.marks.iter().any(|m| m.2.is_some_and(|c| c.amount < 0.8)));
        for _ in 0..360 {
            r.step(&input);
        }
        assert!(r.drivers[0].paint.iter().all(|p| p.amount == 0.));
        assert!(r.marks.iter().all(|m| m.2.is_none()));
    }

    #[test]
    fn seeded_obstacles_affect_only_grounded_cars() {
        let mut race = solo();
        assert_eq!(
            race.track.hazards,
            Hazard::layout(&race.track, &race.pinball, 3)
        );
        assert_ne!(
            race.track.hazards,
            Hazard::layout(&race.track, &race.pinball, 4)
        );
        for kind in [
            Kind::Area(Surface::Water),
            Kind::Bumper,
            Kind::Boost,
            Kind::Hole,
        ] {
            let h = *race.track.hazards.iter().find(|h| h.kind == kind).unwrap();
            let d = &mut race.drivers[0];
            d.velocity = h.dir * 130.;
            d.pos = h.pos;
            d.height = 12.;
            assert_eq!(d.contact(h), None);
            d.height = 0.;
            let cue = d.contact(h);
            match kind {
                Kind::Area(_) => assert!(d.wet > 0.),
                Kind::Bumper => assert_eq!(cue, Some(Cue::Bump)),
                Kind::Boost => assert!(d.boost > 0.),
                Kind::Hole => assert_eq!(d.crash, Some(Crash::Fall)),
            }
        }
    }

    #[test]
    fn ramps_launch_once_per_forward_pass_and_land_on_the_road() {
        let mut jumping = 0;
        for (id, course) in TRACKS.iter().enumerate() {
            assert!(TRACKS[..id].iter().all(|c| c.location != course.location));
            let mut race = Race::new(id, 1, [0; RACERS], 0);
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
    fn eight_way_driver_can_finish_every_course() {
        for course in 0..TRACKS.len() {
            let mut race = Race::new(course, 1, [0, 1, 2, 3, 1, 0], 0);
            let mut inputs = [Input::default(); 4];
            for tick in 0..120 * 400 {
                if tick % 15 == 0 {
                    let d = race.drivers[0];
                    let target = race.track.sample(d.progress + 70.).0;
                    let aim = (target - d.pos).normalize_or_zero();
                    let threshold = (PI / 8.).sin();
                    inputs[0] = Input {
                        left: aim.x < -threshold,
                        right: aim.x > threshold,
                        up: aim.y < -threshold,
                        down: aim.y > threshold,
                        ..Default::default()
                    };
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
    fn touch_driver_can_finish_every_course() {
        for course in 0..TRACKS.len() {
            let mut race = Race::new(course, 1, [0, 1, 2, 3, 1, 0], 0);
            let mut inputs = [Input::default(); 4];
            for tick in 0..120 * 400 {
                // The touch stick applies gas automatically while pointing.
                if tick % 15 == 0 {
                    let d = race.drivers[0];
                    let target = race.track.sample(d.progress + 70.).0;
                    inputs[0].direction = Some((target - d.pos).normalize_or_zero());
                    inputs[0].gas = true;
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
        let race = Race::new(0, 1, [0, 1, 2, 3, 1, 0], 0);
        for mut d in race.drivers {
            for heading in [Vec2::Y, -Vec2::Y, Vec2::new(-0.7, -0.3), Vec2::X] {
                let mut input = Input {
                    direction: Some(heading),
                    gas: true,
                    ..Default::default()
                };
                let distance = |angle| Vec2::from_angle(angle).distance(heading.normalize());
                let mut previous = distance(d.angle);
                for _ in 0..360 {
                    let controls = input.controls(&d);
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
                d.steer(Input::default().controls(&d));
                assert!(speed > 150. && d.velocity.length() < speed && d.velocity.length() > 0.);
                input.brake = true;
                for _ in 0..120 {
                    d.steer(input.controls(&d));
                }
                assert!(d.velocity.dot(heading) < 0.);
            }
        }
    }

    #[test]
    fn pads_require_accurate_forward_driving_and_reset_each_lap() {
        for course in 0..TRACKS.len() {
            let race = Race::new(course, 1, [0, 1, 2, 3, 1, 0], 0);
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
                    d.steer(Input::default().controls(&d));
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
        let race = Race::new(0, 2, [0; RACERS], 0);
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
                b.steer(Input::default().controls(&b));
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
        let mut race = Race::new(0, 1, [0, 1, 2, 3, 1, 0], 0);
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
        let steer = |grid: &[Driver; RACERS]| {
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
            let mut race = Race::new(course, 1, [0, 1, 2, 3, 1, 0], 0);
            let mut keys = [Input::default(); 4];
            keys[0].gas = true;
            let mut impacts = 0;
            for _ in 0..120 * 300 {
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
                let mut r = Race::new(course, 0, [0, 1, 2, 3, 1, 0], 0);
                r.difficulty = difficulty;
                r.time = 0.;
                let mut previous = [None; RACERS];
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
            for i in players..RACERS {
                assert_ne!(a[i], b[i]);
                for j in i + 1..RACERS {
                    assert!((a[i].lane - a[j].lane).abs() > 0.5);
                    assert!((a[i].pace - a[j].pace).abs() > 0.06);
                }
            }
        }
        let mut a = Race::new(0, 4, [0, 1, 2, 3, 1, 0], 25);
        let mut b = Race::new(0, 4, [0, 1, 2, 3, 1, 0], 73);
        for _ in 0..600 {
            a.step(&[Input::default(); 4]);
            b.step(&[Input::default(); 4]);
        }
        assert_ne!(a.drivers[4].pos, b.drivers[4].pos);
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
            let mut leaders = [0; RACERS];
            let mut fastest = [[false; RACERS]; TRACKS.len()];
            let mut spread = 0.;
            for run in 0..RUNS {
                let course = run % TRACKS.len();
                let mut race = Race::new(course, 1, [0, 1, 2, 3, 1, 0], run as u64);
                race.difficulty = difficulty;
                let mut keys = [Input::default(); 4];
                let mut first = 0.;
                for tick in 0..120 * 340 {
                    if tick % 15 == 0 {
                        let d = race.drivers[0];
                        let target = race.track.sample(d.progress + 70.).0;
                        let error = Vec2::from_angle(d.angle).angle_to(target - d.pos);
                        keys[0].direction = (target - d.pos).try_normalize();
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
                        for i in 1..RACERS {
                            for j in i + 1..RACERS {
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
                let mut race = Race::new(course, 0, std::array::from_fn(|i| (i + shift) % 4), 0);
                for _ in 0..120 * 360 {
                    race.step(&[Input::default(); 4]);
                    if race.drivers.iter().all(|d| d.finish.is_some()) {
                        break;
                    }
                }
                let times = race.drivers.map(|d| d.finish.unwrap_or(0.));
                println!("{course} {shift} {times:?}");
                assert!(times.iter().all(|&t| t > 80. && t < 360.));
            }
        }
    }
    #[test]
    fn driving_backwards_over_the_line_never_scores() {
        let mut r = Race::new(0, 4, [0, 1, 2, 3, 1, 0], 0);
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
        for _ in 0..340 {
            r.step(&inputs);
        }
        assert!(
            r.drivers
                .iter()
                .all(|d| d.progress > 0. && d.lap(&r.track) == 1)
        );
    }
}
