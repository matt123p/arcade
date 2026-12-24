//! A bidirectional jet shooter. Each district ends at a moving reactor.
mod art;
#[cfg(test)]
mod playtest;
use super::{Events, Input, Outcome, STEP};
use crate::stage_ui::BossStatus;
pub use art::{attract, countdown, explosion, lineup, marquee};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

// Pair wave and guardian challenges independently of the rotating district art.
const ESCORT_LEVEL: u32 = 4;
const SPLIT_LEVEL: u32 = 6;
const REINFORCEMENT_LEVEL: u32 = 7;
const REAR_LEVEL: u32 = 8;
const LIMITS: [usize; 10] = [9, 13, 17, 20, 23, 26, 27, 28, 29, 29];

pub(super) const COUNTDOWN: u32 = 3 * super::TICKS_PER_SECOND;
const BLAST_TIME: f32 = 1.55;
pub(super) const CLEAR_TIME: f32 = BLAST_TIME + 0.25;

const ARRIVAL: f32 = 24.;
const FIRST_REINFORCEMENT: f32 = 12.;
const REINFORCEMENT_INTERVAL: f32 = 8.;
const FULL: usize = 6;

const DROP_INTERVAL: usize = 8;
const GUN_TIME: f32 = 9.;
const BREAK_TIME: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Power {
    Spread,
    Rapid,
}

struct GunBreak {
    origin: Vec2,
    spread: bool,
    rapid: bool,
    age: f32,
}

struct Pickup {
    p: Vec2,
    power: Power,
    age: f32,
}

struct Shot {
    p: Vec2,
    velocity: Vec2,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hull {
    Dart,
    Wasp,
    Squid,
    Tank,
    Cruiser,
    Escort,
    Shard,
}

impl Hull {
    fn hp(self) -> u8 {
        match self {
            Self::Dart => 1,
            Self::Wasp => 2,
            Self::Squid => 3,
            Self::Tank => 5,
            Self::Cruiser => 14,
            Self::Escort => 8,
            Self::Shard => 6,
        }
    }

    fn radius(self) -> f32 {
        match self {
            Self::Dart => 18.,
            Self::Wasp => 22.,
            Self::Squid => 24.,
            Self::Tank => 32.,
            Self::Cruiser => 37.,
            Self::Escort => 21.,
            Self::Shard => 19.,
        }
    }
}

// Plan each wave before applying rear attack and live threat limits.
fn formation(level: u32, wave: usize) -> &'static [Hull] {
    use Hull::*;
    match level {
        1 => &[Dart],
        2 => &[Dart, Wasp],
        3 => &[Wasp, Squid],
        4 => match wave % 3 {
            0 => &[Wasp, Squid],
            1 if wave == 4 => &[Dart, Cruiser],
            1 => &[Dart, Wasp],
            _ => &[Wasp],
        },
        5 if wave % 3 == 1 => &[Wasp, Tank],
        5 => &[Wasp, Squid, Cruiser],
        6.. if wave % 3 == 0 => &[Wasp, Tank],
        _ => &[Wasp, Squid, Cruiser],
    }
}

enum Path {
    Lane(f32),
    Orbit { slot: u32 },
    Bounce { vy: f32 },
}

// One unit is a live bomb. A hull also occupies flight lanes and can fire
// again. Count incoming enemies before they cross the edge, including a
// surcharge for attacks from behind.
impl Drone {
    fn threat(&self) -> usize {
        let weight = match self.hull {
            Hull::Dart => 2,
            Hull::Wasp | Hull::Escort | Hull::Shard => 3,
            Hull::Squid => 4,
            Hull::Tank => 5,
            Hull::Cruiser => 6,
        };
        weight + usize::from(matches!(self.path, Path::Lane(_)) && self.speed > 0.)
    }
}

struct Drone {
    fired: bool,
    p: Vec2,
    speed: f32,
    path: Path,
    age: f32,
    cooldown: f32,
    hull: Hull,
    hp: u8,
}
struct Guardian {
    p: Vec2,
    hp: u32,
    max: u32,
    cooldown: f32,
    volley: u32,
    flash: f32,
    escort_count: u32,
    next_reinforcement: f32,
}

impl Guardian {
    fn escort(&self, slot: u32) -> Drone {
        Drone {
            fired: false,
            p: self.p,
            speed: -1.,
            path: Path::Orbit { slot },
            age: 0.,
            cooldown: 2. + slot as f32 * 0.6,
            hull: Hull::Escort,
            hp: Hull::Escort.hp(),
        }
    }
}

// Freeze each section's pose at impact so it can fall independently of the core.
#[derive(Clone, Copy)]
struct Detachment {
    origin: Vec2,
    time: f32,
}

pub(super) struct Flight {
    district: usize,
    level: u32,
    time: f32,
    wave: usize,
    jet: Vec2,
    facing: f32,
    grace: f32,
    gun_break: Option<GunBreak>,
    spread: f32,
    rapid: f32,
    kills: usize,
    counter_ready: bool,
    stage: u32,
    pickups: Vec<Pickup>,
    reload: f32,
    charge: usize,
    pulse: f32,
    drones: Vec<Drone>,
    guardian: Option<Guardian>,
    detached: [Option<Detachment>; 4],
    split: bool,
    finale: Option<Vec2>,
    shots: Vec<Shot>,
    hostile: Vec<Shot>,
}

impl Flight {
    pub fn new(stage: u32) -> Self {
        Self {
            district: (stage as usize - 1) % 3,
            level: stage.min(LIMITS.len() as u32),
            time: 0.,
            wave: 0,
            jet: vec2(204., 417.),
            facing: 1.,
            grace: 1.6,
            gun_break: None,
            spread: 0.,
            rapid: 0.,
            kills: 0,
            counter_ready: true,
            stage,
            pickups: vec![],
            reload: 0.,
            charge: 0,
            pulse: 0.,
            drones: vec![],
            guardian: None,
            detached: [None; 4],
            split: false,
            finale: None,
            shots: vec![],
            hostile: vec![],
        }
    }

    pub(super) fn next_stage(&mut self, stage: u32) -> Self {
        Self {
            pickups: std::mem::take(&mut self.pickups),
            jet: self.jet,
            facing: self.facing,
            counter_ready: self.counter_ready,
            kills: self.kills,
            spread: self.spread.max(0.),
            rapid: self.rapid.max(0.),
            ..Self::new(stage)
        }
    }

    pub(super) fn boss_status(&self) -> Option<BossStatus> {
        if self.split && !self.drones.is_empty() {
            Some(BossStatus::Fragments(self.drones.len()))
        } else {
            self.guardian
                .as_ref()
                .map(|g| BossStatus::Guardian(g.hp, g.max))
        }
    }

    pub fn respawn(&mut self) {
        self.jet = vec2(204., 417.);
        self.grace = 2.5;
        self.gun_break = None;
        self.spread = 0.;
        self.rapid = 0.;
        self.hostile.clear();
        self.shots.clear();
    }

    pub fn meter(&self, prompts: crate::prompts::Prompts) -> (&'static str, usize) {
        (
            if self.charge == FULL {
                prompts.choose("C READY", "Y READY", "READY")
            } else {
                "CHARGE"
            },
            self.charge,
        )
    }

    fn collect(&mut self, e: &mut Events) {
        self.spread -= STEP;
        self.rapid -= STEP;
        self.pickups.retain_mut(|item| {
            item.age += STEP;
            // Pull towards the flight path, then snap in when the jet is close.
            let delta = self.jet - item.p;
            let speed = if delta.length() < 105. { 425. } else { 168. };
            item.p += vec2(delta.x, delta.y * 0.42).normalize_or_zero() * speed * STEP;
            if item.p.distance(self.jet) > 32. {
                return item.age < 7.;
            }
            // A second pickup always fills the other pair of barrels.
            let power = match (self.spread > 0., self.rapid > 0.) {
                (true, false) => Power::Rapid,
                (false, true) => Power::Spread,
                _ => item.power,
            };
            let pitch = match power {
                Power::Spread => {
                    self.spread = GUN_TIME;
                    1120.
                }
                Power::Rapid => {
                    self.rapid = GUN_TIME;
                    1480.
                }
            };
            e.tones.push((460., pitch, 0.28));
            false
        });
    }

    fn jet_scale(&self) -> f32 {
        let spread = if self.spread > 0. { 0.23 } else { 0. };
        let rapid = if self.rapid > 0. { 0.17 } else { 0. };
        1. + spread + rapid
    }

    fn split_core(&mut self, center: Vec2) {
        self.split = true;
        let count = 2 + (self.level - SPLIT_LEVEL) / 2;
        for i in 0..count {
            let angle = TAU * (i as f32 + 0.35) / count as f32;
            let dir = Vec2::from_angle(angle);
            let velocity = dir * (280. + 10. * (self.level - SPLIT_LEVEL) as f32);
            self.drones.push(Drone {
                fired: false,
                p: center + dir * 52.,
                speed: velocity.x,
                path: Path::Bounce { vy: velocity.y },
                age: 0.,
                cooldown: 1.2 + i as f32 * 0.32,
                hull: Hull::Shard,
                hp: Hull::Shard.hp(),
            });
        }
    }

    fn limit(&self) -> usize {
        LIMITS[self.level as usize - 1]
    }

    fn pressure(&self) -> usize {
        self.hostile.len()
            + self.drones.iter().map(Drone::threat).sum::<usize>()
            + if self.guardian.is_some() { 4 } else { 0 }
    }

    fn bomb_speed(&self) -> f32 {
        130. + 14. * (self.level - 1).min(4) as f32 + 4. * self.level.saturating_sub(5) as f32
    }

    fn spawn(&mut self) {
        if self.split {
            return;
        }
        if self.time >= ARRIVAL {
            let available = self.limit().saturating_sub(self.pressure());
            if let Some(g) = &mut self.guardian {
                if self.level >= REINFORCEMENT_LEVEL && self.time >= g.next_reinforcement {
                    g.next_reinforcement = self.time + REINFORCEMENT_INTERVAL;
                    // Refill only a vacant orbit. Leave surviving escorts in
                    // place with their current health and firing cooldown.
                    if let Some(slot) = (0..g.escort_count).find(|&slot| {
                        !self.drones.iter().any(|d| matches!(d.path, Path::Orbit { slot: occupied } if occupied == slot))
                    }) {
                        let escort = g.escort(slot);
                        if escort.threat() <= available {
                            self.drones.push(escort);
                        }
                    }
                }
            } else {
                self.hostile.clear();
                self.drones.clear();
                let max = 66 + 22 * (self.level - 1).min(3) + 6 * self.level.saturating_sub(4);
                let guardian = Guardian {
                    p: vec2(1330., 417.),
                    hp: max,
                    max,
                    cooldown: 1.1,
                    volley: 0,
                    flash: 0.,
                    escort_count: match self.level {
                        REAR_LEVEL.. => 2,
                        ESCORT_LEVEL.. => 1,
                        _ => 0,
                    },
                    next_reinforcement: self.time + FIRST_REINFORCEMENT,
                };
                self.drones
                    .extend((0..guardian.escort_count).map(|slot| guardian.escort(slot)));
                self.guardian = Some(guardian);
            }
            return;
        }
        if self.wave >= 9 || self.time < self.wave as f32 * 2.5 {
            return;
        }
        let group = formation(self.level, self.wave);
        let rear = match self.level {
            REAR_LEVEL | 9 => self.wave == 5,
            level if level > REAR_LEVEL => (self.wave + self.district) % 3 == 2,
            _ => false,
        };
        let group = if rear {
            // Give the player one wasp to practise reversing fire on.
            let size = if self.level == REAR_LEVEL { 1 } else { 2 };
            &group[..size]
        } else {
            group
        };
        let dir = if rear { 1. } else { -1. };
        let center = [417., 315., 510., 360., 460.][(self.wave + self.district) % 5];
        for (j, &hull) in group.iter().enumerate() {
            let lane = center + (j as f32 - (group.len() - 1) as f32 * 0.5) * 102.;
            let (speed, delay) = match hull {
                Hull::Dart => (174., f32::INFINITY),
                Hull::Wasp => (212., 1.65),
                Hull::Squid => (154., 2.25),
                Hull::Tank => (135., 2.6),
                Hull::Cruiser => (119., 2.4),
                Hull::Escort | Hull::Shard => unreachable!("guardian-only enemy"),
            };
            let drone = Drone {
                fired: false,
                p: vec2(
                    600. - dir * (if rear { 810. } else { 630. } + j as f32 * 83.),
                    lane,
                ),
                path: Path::Lane(lane),
                speed: dir * (speed * (0.85 + 0.07 * (self.level - 1).min(5) as f32)),
                age: 0.,
                cooldown: delay + j as f32 * 0.35,
                hull,
                hp: hull.hp(),
            };
            if self.pressure() + drone.threat() <= self.limit() {
                self.drones.push(drone);
            }
        }
        self.wave += 1;
    }

    fn attack(&mut self) {
        let tier = (self.level - 1) as f32;
        let speed = self.bomb_speed();
        let mut available = self.limit().saturating_sub(self.pressure());
        let t = self.time - ARRIVAL;
        if let Some(g) = &mut self.guardian {
            g.p = vec2(
                920. + 410. * (1. - t).max(0.).powi(2) + 68. * (t * 1.4).sin(),
                417. + (110. + 12. * tier.min(5.)) * (t * (0.58 + 0.06 * tier.min(4.))).sin(),
            );
        }
        for d in &mut self.drones {
            d.age += STEP;
            match &mut d.path {
                Path::Lane(lane) => {
                    d.p.x += d.speed * STEP;
                    d.p.y = *lane
                        + match d.hull {
                            Hull::Wasp => 64. * (d.age * 3.1 + *lane).sin(),
                            Hull::Squid => 82. * (d.age * 1.75).sin(),
                            Hull::Tank => 19. * (d.age * 1.4).sin(),
                            Hull::Cruiser => 43. * (d.age * 1.2).sin(),
                            _ => 0.,
                        };
                }
                Path::Orbit { slot } => {
                    let g = self.guardian.as_ref().unwrap();
                    let phase = TAU * *slot as f32 / g.escort_count as f32;
                    let angle = phase + t * (1.35 + tier * 0.075);
                    // The initial formation flies in with the guardian.
                    // Later escorts launch from the core into their own slot.
                    let radius = if t >= FIRST_REINFORCEMENT {
                        (d.age / 0.8).min(1.)
                    } else {
                        1.
                    };
                    d.p = g.p + Vec2::from_angle(angle) * vec2(180., 130.) * radius;
                    d.speed = (self.jet.x - d.p.x).signum();
                }
                Path::Bounce { vy } => {
                    d.p += vec2(d.speed, *vy) * STEP;
                    let bounded = d.p.clamp(vec2(26., 136.), vec2(1174., 713.));
                    if bounded.x != d.p.x {
                        d.speed = -d.speed;
                    }
                    if bounded.y != d.p.y {
                        *vy = -*vy;
                    }
                    d.p = bounded;
                }
            }
            d.cooldown -= STEP;
            if d.cooldown <= 0. && (10. ..1190.).contains(&d.p.x) && d.p.distance(self.jet) > 170. {
                let (angles, reload): (&[f32], f32) = match d.hull {
                    Hull::Dart => continue,
                    Hull::Wasp => (&[0.], 3.6),
                    Hull::Squid => (&[-0.19, 0.19], 3.2),
                    Hull::Tank => (&[-0.32, 0., 0.32], 2.65),
                    Hull::Cruiser => (&[-0.42, -0.14, 0.14, 0.42], 2.4),
                    Hull::Escort => (&[0.], 4.2),
                    Hull::Shard if self.level == SPLIT_LEVEL => continue,
                    Hull::Shard => (&[0.], 2.8),
                };
                if angles.len() > available {
                    d.cooldown = 0.25;
                    continue;
                }
                available -= angles.len();
                d.fired = true;
                let aim = (self.jet - d.p).to_angle();
                for offset in angles {
                    self.hostile.push(Shot {
                        p: d.p,
                        velocity: Vec2::from_angle(aim + offset) * speed,
                    });
                }
                d.cooldown = reload * (1. - tier * 0.035);
            }
        }
        self.drones.retain(|d| {
            !matches!(d.path, Path::Lane(_)) || (d.p.x - 600.) * d.speed.signum() < 640.
        });
        let Some(g) = &mut self.guardian else { return };
        g.flash -= STEP;
        g.cooldown -= STEP;
        if g.cooldown > 0. {
            return;
        }
        let aim = (self.jet - g.p).to_angle();
        let (n, start, interval, delay) = match self.level {
            1 => (1, aim, 0., 1.8),
            2 => (2, aim - 0.19, 0.38, 1.6),
            3 | 4 => (6, t * 0.55, TAU / 6., 1.6),
            6 | 7 if g.volley % 3 != 2 => (6, t, TAU / 6., 1.55),
            8 | 9 if g.volley % 3 != 2 => (8, t * 0.65, TAU / 8., 1.25),
            10 if self.district == 1 => (8, t * 0.65, TAU / 8., 1.25),
            10 if self.district == 2 && g.volley % 4 == 3 => (10, t, TAU / 10., 1.3),
            _ => (3, aim - 0.28, 0.28, 1.25),
        };
        // Keep fans and rings intact, delaying them until there is room.
        if n > available {
            g.cooldown = 0.2;
            return;
        }
        for i in 0..n {
            self.hostile.push(Shot {
                p: g.p,
                velocity: Vec2::from_angle(start + i as f32 * interval) * speed,
            });
        }
        g.cooldown = delay;
        g.volley += 1;
    }

    pub(super) fn advance_clear(&mut self) {
        self.advance_effects();
        self.shots.retain_mut(|shot| {
            shot.p += shot.velocity * STEP;
            (0. ..=1200.).contains(&shot.p.x)
        });
    }

    fn advance_effects(&mut self) {
        self.time += STEP;
        self.pulse -= STEP;
        if let Some(effect) = &mut self.gun_break {
            effect.age += STEP;
            if effect.age >= BREAK_TIME {
                self.gun_break = None;
            }
        }
    }

    pub fn step(&mut self, input: &Input, e: &mut Events) -> Outcome {
        self.advance_effects();
        self.grace -= STEP;
        self.reload -= STEP;
        let motion = vec2(
            input.right as i8 as f32 - input.left as i8 as f32,
            input.down as i8 as f32 - input.up as i8 as f32,
        );
        self.collect(e);
        let scale = self.jet_scale();
        let extra = (scale - 1.) * 34.;
        self.jet = (self.jet + motion.normalize_or_zero() * 355. * STEP)
            .clamp(vec2(32., 118.) + extra, vec2(1168., 714.) - extra);
        if self.time >= ARRIVAL && self.guardian.is_none() && !self.split {
            e.tones.push((90., 460., 0.76));
        }
        self.spawn();
        self.attack();
        if (input.fire || input.reverse) && self.reload <= 0. {
            self.facing = if input.reverse { -1. } else { 1. };
            for dir in [-1., 1.] {
                if (dir < 0. && input.reverse) || (dir > 0. && input.fire) {
                    let guns: &[(f32, f32)] = match (self.spread > 0., self.rapid > 0.) {
                        (false, false) => &[(0., 0.)],
                        (true, true) => &[(-18., -116.), (-10., -10.), (10., 10.), (18., 116.)],
                        (true, false) => &[(-12., -10.), (12., 10.)],
                        (false, true) => &[(-10., -10.), (10., 10.)],
                    };
                    for &(barrel, vy) in guns {
                        self.shots.push(Shot {
                            p: self.jet + vec2(dir * 22., barrel) * scale,
                            velocity: vec2(dir * 910., vy),
                        });
                    }
                }
            }
            self.reload = if input.fire && input.reverse {
                0.165
            } else {
                0.11
            };
            if self.rapid > 0. {
                self.reload *= 0.55;
            }
            e.tones.push((770., 265., 0.055));
        }
        let pulse = input.pulse && self.charge == FULL;
        if pulse {
            self.charge = 0;
            self.pulse = 0.5;
            self.hostile.clear();
            e.tones.push((1250., 32., 0.64));
            for d in &mut self.drones {
                d.hp = if d.hull == Hull::Shard {
                    d.hp.saturating_sub(3)
                } else {
                    0
                };
            }
        }
        let mut damage = if pulse { 18 } else { 0 };
        self.shots.retain_mut(|b| {
            b.p += b.velocity * STEP;
            if let Some(d) = self.drones.iter_mut().find(|d| {
                d.hp > 0 && (0. ..=1200.).contains(&d.p.x) && d.p.distance(b.p) < d.hull.radius()
            }) {
                d.hp -= 1;
                return false;
            }
            if let Some(g) = &self.guardian
                && g.p.distance(b.p) < 76.
            {
                damage += 1;
                return false;
            }
            (0. ..=1200.).contains(&b.p.x) && (84. ..=750.).contains(&b.p.y)
        });
        let speed = self.bomb_speed();
        self.drones.retain(|d| {
            if d.hp > 0 {
                return true;
            }
            if (0. ..=1200.).contains(&d.p.x) {
                // Alternate eligible kills so sustained fire still needs a dodge.
                // Pulses stay safe, and close kills never create unavoidable hits.
                let delta = self.jet - d.p;
                if !pulse && !d.fired && matches!(d.path, Path::Lane(_)) && delta.length() > 170. {
                    if self.counter_ready {
                        self.hostile.push(Shot {
                            p: d.p,
                            velocity: delta.normalize() * speed,
                        });
                    }
                    self.counter_ready = !self.counter_ready;
                }
                self.kills += 1;
                if self.kills.is_multiple_of(DROP_INTERVAL) {
                    self.pickups.push(Pickup {
                        p: d.p,
                        power: [Power::Rapid, Power::Spread][self.kills / DROP_INTERVAL % 2],
                        age: 0.,
                    });
                }
            }
            e.points += match d.hull {
                Hull::Cruiser => 600,
                Hull::Tank | Hull::Escort | Hull::Shard => 350,
                _ => 150,
            };
            if self.split {
                self.finale = Some(d.p);
            }
            e.bursts.push((d.p, 0.));
            e.tones.push((230., 27., 0.24));
            if !pulse {
                self.charge = (self.charge + 1).min(FULL);
            }
            false
        });
        if self.split && self.drones.is_empty() {
            self.hostile.clear();
            return Outcome::Clear;
        }
        if let Some(g) = &mut self.guardian
            && damage > 0
        {
            let previous = g.hp;
            g.hp = g.hp.saturating_sub(damage);
            // A pulse can cross more than one threshold in a single frame.
            for (part, percent) in self.detached.iter_mut().zip([80, 60, 40, 20]) {
                if part.is_none() && g.hp <= g.max * percent / 100 {
                    *part = Some(Detachment {
                        origin: g.p,
                        time: self.time,
                    });
                }
            }
            if self.kills >= DROP_INTERVAL && previous > g.max / 2 && g.hp <= g.max / 2 && g.hp > 0
            {
                self.pickups.push(Pickup {
                    p: g.p,
                    power: [Power::Rapid, Power::Spread, Power::Spread][self.district],
                    age: 0.,
                });
            }
            g.flash = 0.065;
            if g.hp == 0 {
                for i in 0..12 {
                    e.bursts.push((
                        g.p + Vec2::from_angle(i as f32 * 2.4) * (i as f32 * 8.),
                        -0.047 * i as f32,
                    ));
                }
                e.points += 3000;
                e.tones.push((380., 24., 0.8));
                self.hostile.clear();
                let center = g.p;
                self.guardian = None;
                self.drones.clear();
                if self.level >= SPLIT_LEVEL {
                    self.split_core(center);
                    self.grace = self.grace.max(0.65);
                    return Outcome::Play;
                }
                self.finale = Some(center);
                return Outcome::Clear;
            }
        }
        self.hostile.retain_mut(|b| {
            b.p += b.velocity * STEP;
            (0. ..=1200.).contains(&b.p.x) && (84. ..=750.).contains(&b.p.y)
        });
        if self.grace > 0. {
            return Outcome::Play;
        }
        // Contact takes priority, even if a bomb hits on the same frame.
        if self
            .drones
            .iter()
            .any(|d| d.p.distance(self.jet) < d.hull.radius() + 4. + extra)
            || self
                .guardian
                .as_ref()
                .is_some_and(|g| g.p.distance(self.jet) < 82. + extra)
        {
            return Outcome::Crash(self.jet);
        }
        let before = self.hostile.len();
        self.hostile
            .retain(|b| b.p.distance(self.jet) >= 15. * scale);
        if self.hostile.len() < before && self.gun_break.is_none() {
            if self.spread <= 0. && self.rapid <= 0. {
                return Outcome::Crash(self.jet);
            }
            // One volley strips the entire loadout. Ignore only bombs while
            // the broken guns fly apart, so the player can escape the volley.
            self.gun_break = Some(GunBreak {
                origin: self.jet,
                spread: self.spread > 0.,
                rapid: self.rapid > 0.,
                age: 0.,
            });
            self.spread = 0.;
            self.rapid = 0.;
            e.tones.push((880., 62., 0.32));
        }
        Outcome::Play
    }

    pub fn demo(&self) -> Input {
        let target = self
            .guardian
            .as_ref()
            .map(|g| g.p)
            .or_else(|| {
                self.drones
                    .iter()
                    .min_by_key(|d| d.p.distance(self.jet) as u32)
                    .map(|d| d.p)
            })
            .unwrap_or(vec2(900., 417.));
        Input {
            up: target.y < self.jet.y - 3.,
            down: target.y > self.jet.y + 3.,
            fire: true,
            reverse: target.x < self.jet.x,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinets::{Cabinet, Kind, World};

    #[test]
    fn level_four_introduces_one_cruiser() {
        let mut v = Flight::new(4);
        let (mut total, mut rear, mut cruisers) = (0, 0, 0);
        for wave in 0..9 {
            v.time = wave as f32 * 2.5;
            v.drones.clear();
            v.spawn();
            assert!(v.drones.len() <= 2);
            total += v.drones.len();
            rear += v.drones.iter().filter(|d| d.speed > 0.).count();
            cruisers += v
                .drones
                .iter()
                .filter(|d| d.hull == Hull::Cruiser && d.speed < 0.)
                .count();
        }
        assert_eq!((total, rear, cruisers), (15, 0, 1));
    }

    #[test]
    fn wave_enemy_and_left_entry_unlocks_follow_the_level_schedule() {
        for stage in 1..=13 {
            let mut v = Flight::new(stage);
            let mut rear = 0;
            let mut hulls = Vec::new();
            for wave in 0..9 {
                v.time = wave as f32 * 2.5;
                v.drones.clear();
                v.spawn();
                for d in &v.drones {
                    if d.p.x < 0. {
                        assert!(d.speed > 0.);
                        if stage == 8 {
                            assert_eq!(d.hull, Hull::Wasp);
                        }
                        rear += 1;
                    } else {
                        assert!(d.p.x > 1200. && d.speed < 0.);
                    }
                    hulls.push(d.hull);
                }
            }
            assert_eq!(
                rear,
                match stage {
                    1..=7 => 0,
                    8 => 1,
                    9 => 2,
                    _ => 6,
                }
            );
            for (first, hull) in [
                (2, Hull::Wasp),
                (3, Hull::Squid),
                (4, Hull::Cruiser),
                (5, Hull::Tank),
            ] {
                if stage <= first {
                    assert_eq!(hulls.contains(&hull), stage == first);
                }
            }
        }
    }

    #[test]
    fn stationary_fire_draws_a_countershot_even_on_level_one() {
        let mut v = Flight::new(1);
        let mut e = Events::default();
        let input = Input {
            fire: true,
            ..Default::default()
        };
        for _ in 0..120 * 12 {
            if matches!(v.step(&input, &mut e), Outcome::Crash(_)) {
                assert!(v.kills > 0 && v.pickups.is_empty());
                return;
            }
        }
        panic!("a stationary jet escaped");
    }

    #[test]
    fn only_alternate_eligible_kills_release_a_bomb() {
        let mut v = Flight::new(1);
        for wave in 0..4 {
            v.time = wave as f32 * 2.5;
            v.spawn();
            v.drones[0].p.x = 800.;
            v.drones[0].hp = 0;
            v.step(&Input::default(), &mut Events::default());
            assert_eq!(v.hostile.len(), usize::from(wave % 2 == 0));
            v.hostile.clear();
        }
    }

    #[test]
    fn a_close_or_already_fired_drone_does_not_counterattack() {
        for (distance, fired) in [(100., false), (500., true)] {
            let mut v = Flight::new(1);
            v.spawn();
            let d = &mut v.drones[0];
            d.p.x = v.jet.x + distance;
            d.fired = fired;
            d.hp = 0;
            v.step(&Input::default(), &mut Events::default());
            assert!(v.hostile.is_empty());
        }
    }

    #[test]
    fn a_full_budget_delays_the_whole_volley() {
        let mut v = Flight::new(3);
        v.time = ARRIVAL + 1.;
        v.spawn();
        v.guardian.as_mut().unwrap().cooldown = 0.;
        v.hostile.resize_with(v.limit() - v.pressure(), || Shot {
            p: Vec2::ZERO,
            velocity: Vec2::ZERO,
        });
        v.attack();
        assert_eq!(v.guardian.as_ref().unwrap().volley, 0);
        assert_eq!(v.pressure(), v.limit());
        v.hostile.clear();
        for _ in 0..30 {
            v.attack();
        }
        assert_eq!(v.hostile.len(), 6);
    }

    #[test]
    fn each_hull_has_its_own_volley() {
        for (hull, shots) in [
            (Hull::Dart, 0),
            (Hull::Wasp, 1),
            (Hull::Squid, 2),
            (Hull::Tank, 3),
            (Hull::Cruiser, 4),
        ] {
            let mut v = Flight::new(2);
            v.spawn();
            v.drones.truncate(1);
            let d = &mut v.drones[0];
            d.hull = hull;
            d.cooldown = 0.;
            d.p.x = 800.;
            v.attack();
            assert_eq!(v.hostile.len(), shots);
        }
    }

    #[test]
    fn pickups_stack_refresh_expire_and_reset_on_respawn() {
        let mut v = Flight::new(1);
        let mut e = Events::default();
        v.grace = 0.;
        for power in [Power::Spread, Power::Rapid] {
            v.pickups.push(Pickup {
                p: v.jet,
                power,
                age: 0.,
            });
        }
        let both = Input {
            fire: true,
            reverse: true,
            ..Default::default()
        };
        assert!(matches!(v.step(&both, &mut e), Outcome::Play));
        assert!(v.pickups.is_empty() && v.reload < 0.11);
        assert_eq!(v.shots.len(), 8);
        assert!((v.jet_scale() - 1.4).abs() < 0.001);
        v.spread = 0.1;
        v.pickups.push(Pickup {
            p: v.jet,
            power: Power::Spread,
            age: 0.,
        });
        v.collect(&mut e);
        assert_eq!(v.spread, GUN_TIME);

        v.respawn();
        assert_eq!((v.rapid, v.spread), (0., 0.));
        assert_eq!(v.jet_scale(), 1.);
        v.rapid = STEP;
        v.spread = STEP;
        v.reload = 0.;
        v.step(&both, &mut e);
        assert_eq!(v.shots.len(), 2);
        assert!(v.reload > 0.11);
    }

    #[test]
    fn clear_preserves_remaining_gun_time_but_restart_resets_it() {
        let mut c = Cabinet::new(Kind::Volt, 2);
        c.start();
        for _ in 0..COUNTDOWN {
            c.step();
        }
        let World::Volt(v) = &mut c.world else {
            unreachable!()
        };
        v.jet = vec2(331., 551.);
        v.facing = -1.;
        v.spread = 2.5;
        v.rapid = 6.;
        v.charge = FULL;
        c.clear = STEP;
        c.step();
        let World::Volt(v) = &c.world else {
            unreachable!()
        };
        assert_eq!((v.jet, v.facing), (vec2(331., 551.), -1.));
        assert!(!c.paused());
        assert_eq!(c.countdown, COUNTDOWN);
        assert_eq!((v.level, v.spread, v.rapid, v.charge), (3, 2.5, 6., 0));
        for _ in 0..COUNTDOWN {
            c.step();
        }
        c.step();
        let World::Volt(v) = &c.world else {
            unreachable!()
        };
        assert_eq!((v.spread, v.rapid), (2.5 - STEP, 6. - STEP));
        c.restart();
        let World::Volt(v) = &c.world else {
            unreachable!()
        };
        assert_eq!((v.spread, v.rapid), (0., 0.));
    }

    #[test]
    fn drops_cycle_and_guardian_bonus_only_triggers_once() {
        let mut v = Flight::new(1);
        let mut e = Events::default();
        for wave in 0..9 {
            v.time = wave as f32 * 2.5;
            v.spawn();
            for d in &mut v.drones {
                d.p.x = 600.;
                d.hp = 0;
            }
            v.step(&Input::default(), &mut e);
            assert_eq!(v.pickups.len(), (wave + 1) / DROP_INTERVAL);
        }
        assert_eq!(
            v.pickups.iter().map(|p| p.power).collect::<Vec<_>>(),
            [Power::Spread]
        );
        v.pickups.clear();
        v.time = ARRIVAL;
        v.spawn();
        let g = v.guardian.as_mut().unwrap();
        g.hp = g.max / 2 + 1;
        let pulse = Input {
            pulse: true,
            ..Default::default()
        };
        v.charge = FULL;
        v.step(&pulse, &mut e);
        assert_eq!(v.pickups.len(), 1);
        assert_eq!(v.pickups[0].power, Power::Rapid);
        v.step(&pulse, &mut e);
        assert_eq!(v.pickups.len(), 1);
    }

    #[test]
    fn an_early_guardian_bonus_cannot_bypass_the_eighth_kill() {
        let mut v = Flight::new(1);
        v.kills = 7;
        v.time = ARRIVAL;
        v.spawn();
        let g = v.guardian.as_mut().unwrap();
        g.hp = g.max / 2 + 1;
        v.charge = FULL;
        v.step(
            &Input {
                pulse: true,
                ..Default::default()
            },
            &mut Events::default(),
        );
        assert!(v.pickups.is_empty());
        let mut next = v.next_stage(2);
        next.spawn();
        next.drones[0].p.x = 600.;
        next.drones[0].hp = 0;
        next.step(&Input::default(), &mut Events::default());
        assert_eq!(next.pickups.len(), 1);
    }

    #[test]
    fn repeated_pickups_progress_from_single_to_twin_to_narrow_fan() {
        let mut v = Flight::new(1);
        let mut e = Events::default();
        for expected in [1, 2, 4] {
            if expected > 1 {
                v.pickups.push(Pickup {
                    p: v.jet,
                    power: Power::Spread,
                    age: 0.,
                });
            }
            v.shots.clear();
            v.reload = 0.;
            v.step(
                &Input {
                    fire: true,
                    ..Default::default()
                },
                &mut e,
            );
            assert_eq!(v.shots.len(), expected);
            assert!(v.shots.iter().all(|b| b.velocity.y.abs() <= 116.));
        }
    }

    #[test]
    fn dual_fire_and_pulse_have_separate_costs() {
        let mut v = Flight::new(1);
        let mut e = Events::default();
        v.step(
            &Input {
                fire: true,
                reverse: true,
                ..Default::default()
            },
            &mut e,
        );
        assert_eq!(v.shots.iter().filter(|b| b.velocity.x < 0.).count(), 1);
        assert_eq!(v.shots.iter().filter(|b| b.velocity.x > 0.).count(), 1);
        let pulse = Input {
            pulse: true,
            ..Default::default()
        };
        v.charge = FULL - 1;
        v.step(&pulse, &mut e);
        assert_eq!(v.drones.len(), 1);
        v.charge = FULL;
        v.hostile.push(Shot {
            p: v.jet,
            velocity: Vec2::ZERO,
        });
        v.grace = 0.;
        assert!(matches!(v.step(&pulse, &mut e), Outcome::Play));
        assert!(v.hostile.is_empty() && v.drones.is_empty());
        assert_eq!((v.charge, e.bursts.len(), e.points), (0, 1, 150));
    }

    #[test]
    fn bombs_strip_one_or_both_upgrades_before_costing_a_life() {
        for (spread, rapid) in [(GUN_TIME, 0.), (0., GUN_TIME), (GUN_TIME, GUN_TIME)] {
            let mut c = Cabinet::new(Kind::Volt, 1);
            c.start();
            for _ in 0..COUNTDOWN {
                c.step();
            }
            let World::Volt(v) = &mut c.world else {
                unreachable!()
            };
            v.grace = 0.;
            v.spread = spread;
            v.rapid = rapid;
            for x in [0., 1., 120.] {
                v.hostile.push(Shot {
                    p: v.jet + vec2(x, 17.),
                    velocity: Vec2::ZERO,
                });
            }
            c.step();
            assert_eq!(c.lives, 3);
            let World::Volt(v) = &mut c.world else {
                unreachable!()
            };
            assert_eq!(v.jet_scale(), 1.);
            assert_eq!(v.hostile.len(), 1);
            let effect = v.gun_break.as_ref().unwrap();
            assert_eq!((effect.spread, effect.rapid), (spread > 0., rapid > 0.));
            v.hostile.push(Shot {
                p: v.jet,
                velocity: Vec2::ZERO,
            });
            c.input.fire = true;
            c.step();
            assert_eq!(c.lives, 3);
            let World::Volt(v) = &mut c.world else {
                unreachable!()
            };
            assert_eq!(v.shots.len(), 1);
            c.tick(BREAK_TIME + 0.05, None);
            let World::Volt(v) = &mut c.world else {
                unreachable!()
            };
            v.hostile.push(Shot {
                p: v.jet,
                velocity: Vec2::ZERO,
            });
            c.step();
            assert_eq!(c.lives, 2);
        }
    }

    #[test]
    fn losing_a_life_counts_down_before_flight_resumes() {
        let mut c = Cabinet::new(Kind::Volt, 1);
        c.start();
        for _ in 0..COUNTDOWN {
            c.step();
        }
        let World::Volt(v) = &mut c.world else {
            unreachable!()
        };
        v.grace = 0.;
        v.hostile.push(Shot {
            p: v.jet,
            velocity: Vec2::ZERO,
        });
        c.step();
        assert_eq!(c.lives, 2);
        assert!(c.hit.is_some());
        assert_eq!(c.countdown, 0);
        let played = c.played_ticks;
        for _ in 0..super::super::TICKS_PER_SECOND {
            c.step();
            if c.hit.is_none() {
                break;
            }
        }
        assert_eq!(c.countdown, COUNTDOWN);
        for _ in 0..COUNTDOWN {
            c.step();
        }
        assert_eq!(c.played_ticks, played);
        let World::Volt(v) = &c.world else {
            unreachable!()
        };
        assert_eq!(v.grace, 2.5);
        c.step();
        assert_eq!(c.played_ticks, played + 1);
    }

    #[test]
    fn gun_upgrades_never_absorb_alien_contact() {
        for simultaneous in [false, true] {
            let mut v = Flight::new(1);
            v.grace = 0.;
            v.spread = GUN_TIME;
            v.rapid = GUN_TIME;
            v.spawn();
            v.drones[0].p = v.jet;
            if simultaneous {
                v.hostile.push(Shot {
                    p: v.jet,
                    velocity: Vec2::ZERO,
                });
            }
            assert!(matches!(
                v.step(&Input::default(), &mut Events::default()),
                Outcome::Crash(_)
            ));
            assert!(v.gun_break.is_none());
        }
    }

    #[test]
    fn expired_guns_cannot_absorb_a_bomb() {
        let mut v = Flight::new(1);
        v.grace = 0.;
        v.spread = STEP;
        v.rapid = STEP;
        v.hostile.push(Shot {
            p: v.jet,
            velocity: Vec2::ZERO,
        });
        assert!(matches!(
            v.step(&Input::default(), &mut Events::default()),
            Outcome::Crash(_)
        ));
        assert_eq!(v.jet_scale(), 1.);
    }

    #[test]
    fn pause_freezes_reinforcement_timer() {
        let mut c = Cabinet::new(Kind::Volt, 10);
        c.start();
        for _ in 0..COUNTDOWN {
            c.step();
        }
        let World::Volt(v) = &mut c.world else {
            unreachable!()
        };
        v.time = ARRIVAL;
        v.spawn();
        v.drones.clear();
        v.time = ARRIVAL + FIRST_REINFORCEMENT - STEP * 0.5;
        c.pause();
        c.tick(2., None);
        let World::Volt(v) = &c.world else {
            unreachable!()
        };
        assert!(v.drones.is_empty());
        c.start();
        c.step();
        let World::Volt(v) = &c.world else {
            unreachable!()
        };
        assert_eq!(v.drones.len(), 1);
    }

    #[test]
    fn long_fights_refill_one_empty_orbit_at_a_time() {
        for stage in 1..=12 {
            let mut v = Flight::new(stage);
            v.time = ARRIVAL;
            v.spawn();
            let count = v.drones.len();
            v.drones.clear();
            v.time += FIRST_REINFORCEMENT - STEP;
            v.spawn();
            assert!(v.drones.is_empty());
            v.time = ARRIVAL + FIRST_REINFORCEMENT;
            if stage < 7 {
                v.spawn();
                assert!(v.drones.is_empty());
                continue;
            }
            for expected in 1..=count + 1 {
                v.spawn();
                v.spawn();
                assert_eq!(v.drones.len(), expected.min(count));
                v.attack();
                if expected <= count {
                    let new = v.drones.last().unwrap();
                    assert_eq!(new.hp, Hull::Escort.hp());
                    assert!(new.p.distance(v.guardian.as_ref().unwrap().p) < 3.);
                }
                v.time += REINFORCEMENT_INTERVAL;
            }
            if count > 1 {
                v.drones.remove(0);
                v.drones[0].hp = 1;
                v.spawn();
                assert_eq!(v.drones.len(), count);
                assert_eq!(v.drones[0].hp, 1);
                assert!(matches!(
                    v.drones.last().unwrap().path,
                    Path::Orbit { slot: 0 }
                ));
            }
        }
    }

    #[test]
    fn fragments_only_fire_after_their_introductory_level() {
        for stage in [6, 7] {
            let mut v = Flight::new(stage);
            v.split_core(vec2(900., 417.));
            for d in &mut v.drones {
                d.cooldown = 0.;
            }
            v.attack();
            assert_eq!(v.hostile.len(), if stage == 6 { 0 } else { 2 });
        }
    }

    #[test]
    fn guardians_mix_fans_into_rings_from_level_six() {
        for stage in 6..=9 {
            let mut v = Flight::new(stage);
            v.time = ARRIVAL + 1.;
            v.spawn();
            let ring = if stage < 8 { 6 } else { 8 };
            for expected in [ring, ring, 3, ring] {
                v.guardian.as_mut().unwrap().cooldown = 0.;
                v.hostile.clear();
                v.attack();
                assert_eq!(v.hostile.len(), expected);
            }
        }
    }

    #[test]
    fn escorts_orbit_and_shards_survive_respawn_until_destroyed() {
        for level in 4..=10 {
            let mut v = Flight::new(level);
            let mut e = Events::default();
            v.time = ARRIVAL + 1.;
            v.spawn();
            v.attack();
            let offset = v.drones[0].p - v.guardian.as_ref().unwrap().p;
            v.time += 1.;
            v.attack();
            let delta = v.drones[0].p - v.guardian.as_ref().unwrap().p;
            assert!(delta.distance(offset) > 130.);
            assert!((129. ..181.).contains(&delta.length()));
            v.guardian.as_mut().unwrap().hp = 1;
            v.shots.push(Shot {
                p: v.guardian.as_ref().unwrap().p,
                velocity: Vec2::ZERO,
            });
            let result = v.step(&Input::default(), &mut e);
            if level < 6 {
                assert!(matches!(result, Outcome::Clear));
                continue;
            }
            assert!(matches!(result, Outcome::Play));
            let count = v.drones.len();
            assert!(count >= 2);
            v.respawn();
            v.charge = FULL;
            v.step(
                &Input {
                    pulse: true,
                    ..Default::default()
                },
                &mut e,
            );
            for _ in 0..120 * 15 {
                if let Outcome::Crash(_) = v.step(&Input::default(), &mut e) {
                    v.respawn();
                }
                assert!(v.guardian.is_none());
                assert_eq!(v.drones.len(), count);
                for d in &v.drones {
                    assert!((26. ..=1174.).contains(&d.p.x));
                    assert!((136. ..=713.).contains(&d.p.y));
                    assert_eq!(d.hp, 3);
                }
            }
            for left in (0..count).rev() {
                let p = v.drones[0].p;
                for _ in 0..3 {
                    v.shots.push(Shot {
                        p,
                        velocity: Vec2::ZERO,
                    });
                }
                let result = v.step(&Input::default(), &mut e);
                assert_eq!(matches!(result, Outcome::Clear), left == 0);
                assert_eq!(v.drones.len(), left);
            }
        }
    }

    #[test]
    fn guardian_parts_break_once_even_when_a_pulse_crosses_two_thresholds() {
        let mut v = Flight::new(1);
        v.time = ARRIVAL + 1.;
        v.spawn();
        v.guardian.as_mut().unwrap().hp = 54;
        let mut e = Events::default();
        let pulse = Input {
            pulse: true,
            ..Default::default()
        };
        v.charge = FULL;
        v.step(&pulse, &mut e);
        assert_eq!(v.detached.map(|p| p.is_some()), [true, true, false, false]);
        let first = v.detached[0].unwrap();
        assert_eq!(first.origin, v.guardian.as_ref().unwrap().p);
        v.charge = FULL;
        v.step(&pulse, &mut e);
        assert_eq!(v.detached[0].unwrap().time, first.time);
        assert!(v.detached[2].unwrap().time > first.time);
        assert!(v.detached[3].is_none());
    }

    #[test]
    fn guardian_volley_and_clear_for_each_district() {
        for (stage, count) in [
            (1, 1),
            (2, 2),
            (3, 6),
            (4, 6),
            (5, 3),
            (6, 6),
            (7, 6),
            (8, 8),
            (9, 8),
        ] {
            let mut c = Cabinet::new(Kind::Volt, stage);
            c.start();
            for _ in 0..COUNTDOWN {
                c.step();
            }
            c.lives = 2;
            let World::Volt(v) = &mut c.world else {
                unreachable!()
            };
            v.time = ARRIVAL + 1.;
            v.spawn();
            let expected_hp = [66, 88, 110, 132, 138, 144, 150, 156, 162][stage as usize - 1];
            assert_eq!(v.guardian.as_ref().unwrap().hp, expected_hp);
            let escorts = v.drones.len();
            assert_eq!(escorts, [0, 0, 0, 1, 1, 1, 1, 2, 2][stage as usize - 1]);
            v.guardian.as_mut().unwrap().cooldown = 0.;
            v.attack();
            assert_eq!(v.hostile.len(), count);
            v.hostile.clear();
            let delay = v.guardian.as_ref().unwrap().cooldown;
            v.guardian.as_mut().unwrap().hp = 18;
            v.guardian.as_mut().unwrap().cooldown = 0.;
            v.attack();
            assert_eq!(v.guardian.as_ref().unwrap().cooldown, delay);
            v.charge = FULL;
            v.pickups.push(Pickup {
                p: vec2(600., 400.),
                power: Power::Spread,
                age: 2.,
            });
            c.input.pulse = true;
            c.step();
            let mut expected_points = 4000 + escorts as u32 * 350;
            assert_eq!(c.events.bursts.len(), 12 + escorts);
            if stage >= 6 {
                assert_eq!(c.clear, 0.);
                let World::Volt(v) = &mut c.world else {
                    unreachable!()
                };
                assert!(v.guardian.is_none());
                assert_eq!(v.drones.len(), if stage < 8 { 2 } else { 3 });
                for d in &v.drones {
                    assert_eq!(d.hull, Hull::Shard);
                    for _ in 0..d.hp {
                        v.shots.push(Shot {
                            p: d.p,
                            velocity: Vec2::ZERO,
                        });
                    }
                    expected_points += 350;
                }
                c.step();
            }
            assert!(c.clear > 0.);
            let World::Volt(v) = &c.world else {
                unreachable!()
            };
            let drop = (v.pickups[0].p, v.pickups[0].age);
            // Even overlapping fireballs must fit the shared GPU buffer and
            // the last delayed blast must finish before the new level starts.
            let mut scene = crate::render::Scene::arcade(1200, 800, true);
            for &(p, age) in &c.events.bursts {
                assert!(c.kind.burst_duration() - age <= c.clear);
                explosion(&mut scene, p, 0.4);
            }
            v.draw_finale(&mut scene, CLEAR_TIME - 0.45);
            v.draw(&mut scene, c.time, false);
            assert!(scene.fits_vertex_buffer());
            assert_eq!(c.events.points, expected_points);
            assert!(v.finale.is_some());
            c.tick(BLAST_TIME + 0.05, None);
            assert_eq!(c.stage, stage);
            assert!(c.events.bursts.is_empty());
            c.tick(0.25, None);
            assert!(!c.paused() && c.countdown > 0);
            assert_eq!((c.stage, c.lives), (stage + 1, 3));
            let World::Volt(v) = &c.world else {
                unreachable!()
            };
            assert_eq!((v.pickups[0].p, v.pickups[0].age), drop);
            assert_eq!(v.pickups[0].power, Power::Spread);
            assert!(v.detached.iter().all(Option::is_none));
            assert_eq!(v.district, stage as usize % 3);
            assert!(v.guardian.is_none());
        }
    }

    #[test]
    fn demo_flies_into_the_next_district_without_a_resume_key() {
        let mut c = Cabinet::new(Kind::Volt, 1);
        c.start();
        for _ in 0..60 * super::super::TICKS_PER_SECOND {
            let World::Volt(v) = &c.world else {
                unreachable!()
            };
            if c.stage == 2 && v.time > 0. {
                assert_eq!(c.countdown, 0);
                assert!(v.finale.is_none());
                return;
            }
            c.input = v.demo();
            c.step();
        }
        panic!("did not resume flight");
    }

    #[test]
    fn all_waves_and_guardians_are_reachable_and_vulnerable_to_gunfire() {
        for stage in 1..=12 {
            let mut v = Flight::new(stage);
            let mut e = Events::default();
            let mut cleared = false;
            for _ in 0..120 * 180 {
                let input = v.demo();
                let outcome = v.step(&input, &mut e);
                assert!(v.pressure() <= v.limit());
                match outcome {
                    Outcome::Clear => {
                        cleared = true;
                        break;
                    }
                    Outcome::Crash(_) => v.respawn(),
                    Outcome::Play => {}
                }
            }
            assert!(cleared && v.wave == 9 && v.time > ARRIVAL, "stage {stage}");
            assert!(e.points > 3000);
        }
    }
}
