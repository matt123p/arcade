//! A bidirectional jet shooter. Each district ends at a moving reactor.
mod art;
use super::{Events, Input, Outcome, STEP};
pub use art::{attract, explosion, lineup, marquee};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

const ARRIVAL: f32 = 24.;
const FULL: usize = 6;

const GUN_TIME: f32 = 9.;
const SHIELD_TIME: f32 = 4.;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Power {
    Spread,
    Rapid,
    Shield,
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
}

impl Hull {
    fn radius(self) -> f32 {
        match self {
            Self::Dart => 18.,
            Self::Wasp => 22.,
            Self::Squid => 24.,
            Self::Tank => 32.,
        }
    }
}

// Only clearing a guardian changes the roster. Waves vary the flight lanes.
fn formation(level: u32) -> &'static [Hull] {
    use Hull::*;
    match level {
        1 => &[Dart],
        2 => &[Dart, Wasp],
        3 => &[Wasp, Squid],
        4 => &[Dart, Wasp, Squid],
        5 => &[Wasp, Squid, Tank],
        6 => &[Dart, Wasp, Squid, Tank],
        _ => &[Wasp, Tank, Squid, Wasp],
    }
}

struct Drone {
    p: Vec2,
    speed: f32,
    lane: f32,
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
}

pub(super) struct Flight {
    district: usize,
    level: u32,
    time: f32,
    wave: usize,
    jet: Vec2,
    facing: f32,
    shield: f32,
    spread: f32,
    rapid: f32,
    kills: usize,
    pickups: Vec<Pickup>,
    reload: f32,
    charge: usize,
    pulse: f32,
    drones: Vec<Drone>,
    guardian: Option<Guardian>,
    shots: Vec<Shot>,
    hostile: Vec<Shot>,
}

impl Flight {
    pub fn new(stage: u32) -> Self {
        Self {
            district: (stage as usize - 1) % 3,
            level: stage.min(9),
            time: 0.,
            wave: 0,
            jet: vec2(204., 417.),
            facing: 1.,
            shield: 1.6,
            spread: 0.,
            rapid: 0.,
            kills: 0,
            pickups: vec![],
            reload: 0.,
            charge: 0,
            pulse: 0.,
            drones: vec![],
            guardian: None,
            shots: vec![],
            hostile: vec![],
        }
    }

    pub fn respawn(&mut self) {
        self.jet = vec2(204., 417.);
        self.shield = 2.5;
        self.spread = 0.;
        self.rapid = 0.;
        self.hostile.clear();
        self.shots.clear();
    }

    pub fn meter(&self) -> (&'static str, usize) {
        (
            if self.charge == FULL {
                "C READY"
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
            let pitch = match item.power {
                Power::Spread => {
                    self.spread = GUN_TIME;
                    1120.
                }
                Power::Rapid => {
                    self.rapid = GUN_TIME;
                    1480.
                }
                Power::Shield => {
                    self.shield = SHIELD_TIME;
                    920.
                }
            };
            e.tones.push((460., pitch, 0.28));
            false
        });
    }

    fn spawn(&mut self) {
        if self.time >= ARRIVAL {
            if self.guardian.is_none() {
                self.hostile.clear();
                self.drones.clear();
                let max = 66 + 14 * (self.level - 1);
                self.guardian = Some(Guardian {
                    p: vec2(1330., 417.),
                    hp: max,
                    max,
                    cooldown: 1.1,
                    volley: 0,
                    flash: 0.,
                });
            }
            return;
        }
        if self.wave >= 9 || self.time < self.wave as f32 * 2.5 {
            return;
        }
        let group = formation(self.level);
        let rear = self.level >= 4 && (self.wave + self.district) % 3 == 2;
        let dir = if rear { 1. } else { -1. };
        let center = [417., 315., 510., 360., 460.][(self.wave + self.district) % 5];
        for (j, &hull) in group.iter().enumerate() {
            let lane = center + (j as f32 - (group.len() - 1) as f32 * 0.5) * 102.;
            let (speed, hp, delay) = match hull {
                Hull::Dart => (174., 1, f32::INFINITY),
                Hull::Wasp => (212., 2, 1.65),
                Hull::Squid => (154., 3, 2.25),
                Hull::Tank => (135., 5, 2.6),
            };
            self.drones.push(Drone {
                p: vec2(
                    600. - dir * (if rear { 810. } else { 630. } + j as f32 * 83.),
                    lane,
                ),
                lane,
                speed: dir * (speed * (0.85 + 0.07 * (self.level - 1) as f32)),
                age: 0.,
                cooldown: delay + j as f32 * 0.35,
                hull,
                hp,
            });
        }
        self.wave += 1;
    }

    fn attack(&mut self) {
        let tier = (self.level - 1) as f32;
        let speed = 130. + 18. * tier;
        for d in &mut self.drones {
            d.age += STEP;
            d.p.x += d.speed * STEP;
            d.p.y = d.lane
                + match d.hull {
                    Hull::Dart => 0.,
                    Hull::Wasp => 64. * (d.age * 3.1 + d.lane).sin(),
                    Hull::Squid => 82. * (d.age * 1.75).sin(),
                    Hull::Tank => 19. * (d.age * 1.4).sin(),
                };
            d.cooldown -= STEP;
            if d.cooldown <= 0. && (10. ..1190.).contains(&d.p.x) && d.p.distance(self.jet) > 170. {
                let (angles, reload): (&[f32], f32) = match d.hull {
                    Hull::Dart => continue,
                    Hull::Wasp => (&[0.], 3.6),
                    Hull::Squid => (&[-0.19, 0.19], 3.2),
                    Hull::Tank => (&[-0.32, 0., 0.32], 2.65),
                };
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
        self.drones
            .retain(|d| (d.p.x - 600.) * d.speed.signum() < 640.);
        let Some(g) = &mut self.guardian else { return };
        let t = self.time - ARRIVAL;
        g.p = vec2(
            920. + 410. * (1. - t).max(0.).powi(2) + 68. * (t * 1.4).sin(),
            417. + (110. + 12. * tier.min(5.)) * (t * (0.58 + 0.06 * tier)).sin(),
        );
        g.flash -= STEP;
        g.cooldown -= STEP;
        if g.cooldown > 0. {
            return;
        }
        let aim = (self.jet - g.p).to_angle();
        let (n, start, interval, delay) = match self.district {
            0 if self.level == 1 => (1, aim, 0., 1.8),
            1 if self.level == 2 => (6, t * 0.55, TAU / 6., 1.6),
            2 if self.level == 3 => (3, aim - 0.32, 0.32, 1.35),
            0 => (5, aim - 0.48, 0.24, 1.15),
            1 => (14, t * 0.7, TAU / 14., 1.),
            _ if g.volley % 4 == 3 => (18, t, TAU / 18., 1.1),
            _ => (3, aim - 0.16, 0.16, 0.55),
        };
        for i in 0..n {
            self.hostile.push(Shot {
                p: g.p,
                velocity: Vec2::from_angle(start + i as f32 * interval) * speed,
            });
        }
        g.cooldown = delay;
        g.volley += 1;
    }

    pub fn step(&mut self, input: &Input, e: &mut Events) -> Outcome {
        self.time += STEP;
        self.shield -= STEP;
        self.reload -= STEP;
        self.pulse -= STEP;
        let motion = vec2(
            input.right as i8 as f32 - input.left as i8 as f32,
            input.down as i8 as f32 - input.up as i8 as f32,
        );
        self.jet = (self.jet + motion.normalize_or_zero() * 355. * STEP)
            .clamp(vec2(32., 118.), vec2(1168., 714.));
        self.collect(e);
        if self.time >= ARRIVAL && self.guardian.is_none() {
            e.tones.push((90., 460., 0.76));
        }
        self.spawn();
        self.attack();
        if (input.fire || input.reverse) && self.reload <= 0. {
            self.facing = if input.reverse { -1. } else { 1. };
            for dir in [-1., 1.] {
                if (dir < 0. && input.reverse) || (dir > 0. && input.fire) {
                    let angles: &[f32] = if self.spread > 0. {
                        &[-194., -19., 19., 194.]
                    } else {
                        &[-19., 19.]
                    };
                    for &vy in angles {
                        self.shots.push(Shot {
                            p: self.jet + vec2(dir * 22., vy.signum() * 6.),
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
            self.shield = self.shield.max(1.);
            self.hostile.clear();
            e.tones.push((1250., 32., 0.64));
            for d in &mut self.drones {
                d.hp = 0;
            }
        }
        let mut damage = if pulse { 18 } else { 0 };
        self.shots.retain_mut(|b| {
            b.p += b.velocity * STEP;
            if let Some(d) = self
                .drones
                .iter_mut()
                .find(|d| d.hp > 0 && d.p.distance(b.p) < d.hull.radius())
            {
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
        self.drones.retain(|d| {
            if d.hp > 0 {
                return true;
            }
            if (0. ..=1200.).contains(&d.p.x) {
                if self.kills.is_multiple_of(3) {
                    self.pickups.push(Pickup {
                        p: d.p,
                        power: [Power::Spread, Power::Rapid, Power::Shield][self.kills / 3 % 3],
                        age: 0.,
                    });
                }
                self.kills += 1;
            }
            e.points += if d.hull == Hull::Tank { 350 } else { 150 };
            e.bursts.push((d.p, 0.));
            e.tones.push((230., 27., 0.24));
            if !pulse {
                self.charge = (self.charge + 1).min(FULL);
            }
            false
        });
        if let Some(g) = &mut self.guardian
            && damage > 0
        {
            let previous = g.hp;
            g.hp = g.hp.saturating_sub(damage);
            if previous > g.max / 2 && g.hp <= g.max / 2 && g.hp > 0 {
                self.pickups.push(Pickup {
                    p: g.p,
                    power: [Power::Rapid, Power::Shield, Power::Spread][self.district],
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
                self.pickups.clear();
                self.guardian = None;
                return Outcome::Clear;
            }
        }
        self.hostile.retain_mut(|b| {
            b.p += b.velocity * STEP;
            (0. ..=1200.).contains(&b.p.x) && (84. ..=750.).contains(&b.p.y)
        });
        if self.shield <= 0.
            && (self.hostile.iter().any(|b| b.p.distance(self.jet) < 15.)
                || self
                    .drones
                    .iter()
                    .any(|d| d.p.distance(self.jet) < d.hull.radius() + 4.)
                || self
                    .guardian
                    .as_ref()
                    .is_some_and(|g| g.p.distance(self.jet) < 82.))
        {
            return Outcome::Crash(self.jet);
        }
        Outcome::Play
    }

    #[cfg(not(target_arch = "wasm32"))]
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
    fn each_level_keeps_the_same_roster_and_speeds_until_the_guardian() {
        for level in 1..=9 {
            let mut v = Flight::new(level);
            let mut speeds = Vec::new();
            for wave in 0..9 {
                v.time = wave as f32 * 2.5;
                v.drones.clear();
                v.spawn();
                let hulls: Vec<_> = v.drones.iter().map(|d| d.hull).collect();
                assert_eq!(hulls, formation(level));
                let current: Vec<_> = v.drones.iter().map(|d| d.speed.abs()).collect();
                if wave == 0 {
                    speeds = current;
                } else {
                    assert_eq!(current, speeds);
                }
                if level < 4 {
                    assert!(v.drones.iter().all(|d| d.speed < 0.));
                }
            }
        }
    }

    #[test]
    fn first_level_is_unarmed_and_has_time_to_collect_spread() {
        let mut v = Flight::new(1);
        let mut e = Events::default();
        let input = Input {
            fire: true,
            ..Default::default()
        };
        for _ in 0..120 * 23 {
            v.step(&input, &mut e);
            assert!(v.hostile.is_empty());
            if (7. ..8.).contains(&v.time) {
                assert!(v.spread > 0.);
            }
            assert!(v.drones.iter().all(|d| d.hull == Hull::Dart));
        }
        assert!(v.kills > 0);
    }

    #[test]
    fn each_hull_has_its_own_volley() {
        for (hull, shots) in [
            (Hull::Dart, 0),
            (Hull::Wasp, 1),
            (Hull::Squid, 2),
            (Hull::Tank, 3),
        ] {
            let mut v = Flight::new(1);
            v.spawn();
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
        v.shield = 0.;
        for power in [Power::Spread, Power::Rapid, Power::Shield] {
            v.pickups.push(Pickup {
                p: v.jet,
                power,
                age: 0.,
            });
        }
        v.hostile.push(Shot {
            p: v.jet,
            velocity: Vec2::ZERO,
        });
        let both = Input {
            fire: true,
            reverse: true,
            ..Default::default()
        };
        assert!(matches!(v.step(&both, &mut e), Outcome::Play));
        assert!(v.pickups.is_empty() && v.reload < 0.11);
        assert_eq!(v.shots.len(), 8);
        assert_eq!(v.shield, SHIELD_TIME);
        v.spread = 0.1;
        v.pickups.push(Pickup {
            p: v.jet,
            power: Power::Spread,
            age: 0.,
        });
        v.collect(&mut e);
        assert_eq!(v.spread, GUN_TIME);
        v.shield = STEP;
        assert!(matches!(v.step(&both, &mut e), Outcome::Crash(_)));
        v.respawn();
        assert_eq!((v.rapid, v.spread), (0., 0.));
        v.rapid = STEP;
        v.spread = STEP;
        v.reload = 0.;
        v.step(&both, &mut e);
        assert_eq!(v.shots.len(), 4);
        assert!(v.reload > 0.11);
    }

    #[test]
    fn drops_cycle_and_guardian_bonus_only_triggers_once() {
        let mut v = Flight::new(1);
        let mut e = Events::default();
        for wave in 0..7 {
            v.time = wave as f32 * 2.5;
            v.spawn();
            for d in &mut v.drones {
                d.p.x = 600.;
                d.hp = 0;
            }
            v.step(&Input::default(), &mut e);
        }
        assert_eq!(
            v.pickups.iter().map(|p| p.power).collect::<Vec<_>>(),
            [Power::Spread, Power::Rapid, Power::Shield]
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
        assert_eq!(v.shots.iter().filter(|b| b.velocity.x < 0.).count(), 2);
        assert_eq!(v.shots.iter().filter(|b| b.velocity.x > 0.).count(), 2);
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
        v.shield = 0.;
        assert!(matches!(v.step(&pulse, &mut e), Outcome::Play));
        assert!(v.hostile.is_empty() && v.drones.is_empty());
        assert_eq!((v.charge, e.bursts.len(), e.points), (0, 1, 150));
    }

    #[test]
    fn guardian_volley_and_clear_for_each_district() {
        for (stage, count) in [(1, 1), (2, 6), (3, 3), (4, 5), (5, 14)] {
            let mut c = Cabinet::new(Kind::Volt, stage);
            c.start();
            c.lives = 2;
            let World::Volt(v) = &mut c.world else {
                unreachable!()
            };
            v.time = ARRIVAL;
            v.spawn();
            v.guardian.as_mut().unwrap().cooldown = 0.;
            v.attack();
            assert_eq!(v.hostile.len(), count);
            let delay = v.guardian.as_ref().unwrap().cooldown;
            v.guardian.as_mut().unwrap().hp = 18;
            v.guardian.as_mut().unwrap().cooldown = 0.;
            v.attack();
            assert_eq!(v.guardian.as_ref().unwrap().cooldown, delay);
            v.charge = FULL;
            c.input.pulse = true;
            c.step();
            assert!(c.clear > 0.);
            assert_eq!(c.events.bursts.len(), 12);
            // Even overlapping fireballs must fit the shared GPU buffer and
            // the last delayed blast must finish before the new level starts.
            let mut scene = crate::render::Scene::arcade(1200, 800, true);
            for &(p, age) in &c.events.bursts {
                assert!(c.kind.burst_duration() - age <= c.clear);
                explosion(&mut scene, p, 0.4);
            }
            assert!(scene.fits_vertex_buffer());
            assert_eq!(c.events.points, 4000);
            c.tick(1.2, None);
            assert_eq!((c.stage, c.lives), (stage + 1, 3));
            let World::Volt(v) = &c.world else {
                unreachable!()
            };
            assert_eq!(v.district, stage as usize % 3);
            assert!(v.guardian.is_none());
        }
    }

    #[test]
    fn all_waves_and_guardians_are_reachable_and_vulnerable_to_gunfire() {
        for stage in 1..=3 {
            let mut v = Flight::new(stage);
            let mut e = Events::default();
            let mut cleared = false;
            for _ in 0..120 * 60 {
                let input = v.demo();
                match v.step(&input, &mut e) {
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
