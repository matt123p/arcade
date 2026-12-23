//! Shared pinball targets. Each toy can light each target once per lap.
use super::{
    race::{Cue, Driver, RACERS, SCALE, STEP, Track},
    tracks::Location,
    trails::Trail,
};
use glam::Vec2;

pub const SPRING_POINTS: u32 = 250;
pub const LAMP_POINTS: u32 = 50;
pub const ANIMAL_POINTS: u32 = 500;
pub const HIT_POINTS: u32 = 75;
pub const SPIN_TIME: f32 = 0.51;
pub const BONUS_TIME: f32 = 0.58;
pub const PAD_POINTS: u32 = 100;
pub const CROSS_TIME: f32 = 2.4;
const FLASH: f32 = 0.62;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Lamp,
    Spring,
}

pub struct Target {
    pub kind: Kind,
    pub pos: Vec2,
    pub flash: f32,
    pub color: u32,
    inside: [bool; RACERS],
    scored: [usize; RACERS],
    inward: Vec2,
}

impl Target {
    fn new(track: &Track, s: f32, lane: f32, kind: Kind) -> Self {
        let (point, dir) = track.sample(s);
        Self {
            kind,
            pos: point + dir.perp() * lane,
            flash: 0.,
            color: 0xffef77,
            inside: [false; RACERS],
            scored: [0; RACERS],
            inward: -dir.perp() * lane.signum(),
        }
    }
}

// The scenic part is reversible. Only the span between kerbs is a target.
const WALK: f32 = 1.35;
const EMERGE: f32 = 0.24;
const DURATION: f32 = CROSS_TIME + WALK + EMERGE;

pub struct Crossing {
    pub location: Location,
    pub trail: Trail,
    pub age: f32,
    pub hop: f32,
    center: Vec2,
    kerb: Vec2,
    returning: bool,
    hit: [bool; RACERS],
}
impl Crossing {
    fn new(track: &Track, route: usize, returning: bool) -> Self {
        let location = track.location;
        let trail = location.trails()[route].scaled(SCALE);
        let (center, tangent) = track.sample(track.crossings[route]);
        Self {
            location,
            trail,
            age: 0.,
            hop: 0.,
            center,
            kerb: trail.kerb(center, tangent.perp()),
            returning,
            hit: [false; RACERS],
        }
    }

    // Time relative to the kerb nearest the prop, in the outbound direction.
    fn road_time(&self, age: f32) -> f32 {
        if self.returning {
            CROSS_TIME - age
        } else {
            age - WALK - EMERGE
        }
    }

    pub fn active(&self) -> bool {
        (0. ..=CROSS_TIME).contains(&self.road_time(self.age))
    }

    pub fn position_at(&self, age: f32) -> Vec2 {
        let t = self.road_time(age);
        if t < 0. {
            self.trail.point(self.kerb, (1. + t / WALK).max(0.))
        } else {
            self.kerb.lerp(self.center, 2. * t / CROSS_TIME)
        }
    }

    pub fn pos(&self) -> Vec2 {
        self.position_at(self.age)
    }

    pub fn emergence(&self) -> f32 {
        (self.landmark_time() / EMERGE).clamp(0., 1.)
    }

    pub fn landmark_time(&self) -> f32 {
        self.road_time(self.age) + WALK + EMERGE
    }

    pub fn scale(&self) -> f32 {
        self.emergence()
            .min(((CROSS_TIME - self.road_time(self.age)) / 0.17).clamp(0., 1.))
    }
}

pub struct Pinball {
    pub targets: Vec<Target>,
    pub crossing: Option<Crossing>,
    ready_at: f32,
    returning: [bool; 3],
}

impl Pinball {
    pub fn new(track: &Track) -> Self {
        let mut targets = Vec::new();
        // Reserve the gaps between power pads. Leave the starting grid clear.
        for i in 0..track.crossings.len() {
            let pad = track.pads[i];
            let gap = track.pads[i + 1].s - pad.s;
            targets.push(Target::new(
                track,
                pad.s + gap * 0.26,
                -pad.lane,
                Kind::Spring,
            ));
            for j in -1..=1 {
                targets.push(Target::new(
                    track,
                    pad.s + gap * 0.76 + j as f32 * 36.,
                    pad.lane * (0.36 + j as f32 * 0.22),
                    Kind::Lamp,
                ));
            }
        }
        let last = track.pads[3].s;
        for j in -1..=1 {
            targets.push(Target::new(
                track,
                (last + track.length - 115.) * 0.5 + j as f32 * 36.,
                0.,
                Kind::Lamp,
            ));
        }
        Self {
            targets,
            crossing: None,
            ready_at: 0.,
            returning: [false; 3],
        }
    }

    fn animals(&mut self, track: &Track, time: f32, drivers: &[Driver; RACERS]) {
        if let Some(c) = &mut self.crossing {
            c.age += STEP;
            c.hop = (c.hop - STEP).max(0.);
            if c.age >= DURATION {
                self.crossing = None;
            }
            return;
        }
        if time < self.ready_at {
            return;
        }
        for (route, s) in track.crossings.into_iter().enumerate() {
            // Allow for the walk from the scenery before crossing the road.
            let returning = self.returning[route];
            let approach = if returning {
                0.
            } else {
                (WALK + EMERGE) * 175.
            };
            if !drivers.iter().any(|d| {
                d.finish.is_none()
                    && d.velocity.length_squared() > 40. * 40.
                    && (190.0..255.0 + approach)
                        .contains(&(s - d.progress).rem_euclid(track.length))
            }) {
                continue;
            }
            self.crossing = Some(Crossing::new(track, route, returning));
            self.returning[route] = !returning;
            self.ready_at = time + 4.5;
            break;
        }
    }

    pub fn step(
        &mut self,
        track: &Track,
        time: f32,
        drivers: &mut [Driver; RACERS],
        players: usize,
        cues: &mut Vec<Cue>,
    ) {
        self.animals(track, time, drivers);
        for target in &mut self.targets {
            target.flash = (target.flash - STEP / FLASH).max(0.);
        }
        for (i, d) in drivers.iter_mut().enumerate() {
            if d.finish.is_some() || d.height > 0. || d.crash.is_some() || d.outside > 0. {
                continue;
            }
            let lap = d.lap(track);
            for t in &mut self.targets {
                let delta = d.pos - t.pos;
                let radius = if t.kind == Kind::Lamp { 19. } else { 32. };
                if delta.length_squared() > radius * radius {
                    if delta.length_squared() > (radius + 6.).powi(2) {
                        t.inside[i] = false;
                    }
                    continue;
                }
                if t.inside[i] {
                    continue;
                }
                t.inside[i] = true;
                t.flash = 1.;
                t.color = super::race::PAINT[i];
                let (points, cue) = match t.kind {
                    Kind::Lamp => (LAMP_POINTS, Cue::Bell),
                    Kind::Spring => {
                        // Combine contact normal and spring kick. The moving tilt
                        // changes the exit angle even on two identical approaches.
                        let normal = delta.try_normalize().unwrap_or(t.inward);
                        let phase = time * 5.3 + i as f32 * 1.7;
                        let axis =
                            (normal * 0.68 + t.inward + t.inward.perp() * phase.sin() * 0.78)
                                .normalize();
                        d.launch(axis, 310., 0.27);
                        (SPRING_POINTS, Cue::Spring)
                    }
                };
                if t.scored[i] < lap {
                    t.scored[i] = lap;
                    d.award(points);
                }
                if i < players {
                    cues.push(cue);
                }
            }
            if let Some(c) = &mut self.crossing
                && c.active()
                && !c.hit[i]
                && d.pos.distance_squared(c.pos()) < 30. * 30.
            {
                c.hit[i] = true;
                c.hop = 0.48;
                let (center, tangent) = track.sample(d.progress);
                let inward = if (d.pos - center).dot(tangent.perp()) > 0. {
                    -tangent.perp()
                } else {
                    tangent.perp()
                };
                let axis = (inward + tangent * (time * 7.7 + i as f32).sin() * 1.32).normalize();
                d.launch(axis, 395., 0.42);
                d.spin = SPIN_TIME;
                d.award(ANIMAL_POINTS);
                if i < players {
                    cues.push(Cue::Boing);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::racing::race::{Input, Race};
    use crate::racing::tracks::TRACKS;

    fn targets(r: &mut Race) {
        r.time += STEP;
        r.pinball
            .step(&r.track, r.time, &mut r.drivers, r.players, &mut r.cues);
    }

    #[test]
    fn lamps_flash_and_pay_each_driver_once_per_lap() {
        let mut r = Race::new(0, 4, [0; RACERS], true, 0);
        let pos = r.pinball.targets[1].pos;
        r.drivers[0].pos = pos;
        r.drivers[1].pos = pos;
        targets(&mut r);
        assert_eq!(r.pinball.targets[1].flash, 1.);
        for _ in 0..100 {
            targets(&mut r);
        }
        assert_eq!(r.pinball.targets[1].flash, 0.);
        assert_eq!(
            r.drivers.map(|d| d.score),
            [LAMP_POINTS, LAMP_POINTS, 0, 0, 0, 0]
        );
        for lap in 0..=1 {
            r.drivers[0].pos = Vec2::ZERO;
            targets(&mut r);
            r.drivers[0].pos = pos;
            r.drivers[0].progress = lap as f32 * r.track.length;
            targets(&mut r);
            assert_eq!(r.drivers[0].score, (lap + 1) * LAMP_POINTS);
        }
    }

    #[test]
    fn springs_deflect_at_different_angles_and_do_not_continuously_fire() {
        let hit = |t| {
            let mut r = Race::new(0, 1, [0; RACERS], false, 0);
            let bumper = &r.pinball.targets[0];
            let inward = bumper.inward;
            r.drivers[0].pos = bumper.pos + inward * 24.;
            r.drivers[0].velocity = -inward * 170.;
            r.time = t;
            targets(&mut r);
            let exit = r.drivers[0].velocity;
            assert!(exit.dot(inward) > 160.);
            targets(&mut r);
            assert_eq!(r.drivers[0].velocity, exit);
            assert_eq!(r.drivers[0].score, SPRING_POINTS);
            exit
        };
        assert!(hit(0.3).angle_to(hit(0.9)).abs() > 0.5);
    }

    #[test]
    fn animal_hops_and_keeps_crossing_after_a_hit() {
        let mut r = Race::new(0, 1, [0; RACERS], true, 0);
        r.time = 1.;
        r.drivers[0].progress = r.track.crossings[0] - 225.;
        r.drivers[0].velocity = Vec2::X * 170.;
        targets(&mut r);
        let c = r.pinball.crossing.as_mut().unwrap();
        let start = c.pos();
        c.age = WALK + EMERGE + CROSS_TIME / 2.;
        r.drivers[0].pos = c.pos();
        r.drivers[0].progress = r.track.crossings[0];
        targets(&mut r);
        assert!(r.drivers[0].velocity.length() > 300.);
        assert_eq!(r.drivers[0].spin, SPIN_TIME);
        assert!(r.pinball.crossing.as_ref().unwrap().hop > 0.);
        for _ in 0..90 {
            targets(&mut r);
        }
        assert!(r.pinball.crossing.as_ref().unwrap().pos().distance(start) > 120.);
        assert_eq!(r.drivers[0].score, ANIMAL_POINTS);
        for _ in 0..90 {
            targets(&mut r);
        }
        assert!(r.pinball.crossing.is_none());
    }

    #[test]
    fn trails_return_to_their_props_and_stay_off_the_road_until_the_kerb() {
        for course in 0..TRACKS.len() {
            let r = Race::new(course, 0, [0, 1, 2, 3, 1, 0], true, 0);
            for route in 0..r.track.crossings.len() {
                let out = Crossing::new(&r.track, route, false);
                let back = Crossing::new(&r.track, route, true);
                assert_eq!(out.pos(), out.trail.anchor);
                assert_eq!(back.position_at(DURATION), out.trail.anchor);
                for frame in 0..=120 {
                    let age = DURATION * frame as f32 / 120.;
                    let p = out.position_at(age);
                    assert!(p.distance(back.position_at(DURATION - age)) < 0.001);
                    if age < WALK + EMERGE {
                        assert!(
                            r.track
                                .path
                                .iter()
                                .all(|q| q.distance(p) > crate::racing::race::WIDTH),
                            "course {course}, route {route} cuts across the road at {p}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn animals_at_props_and_airborne_drivers_cannot_trigger_hits() {
        let mut r = Race::new(0, 1, [0; RACERS], true, 0);
        let mut c = Crossing::new(&r.track, 0, false);
        c.age = EMERGE;
        r.drivers[0].pos = c.pos();
        r.pinball.crossing = Some(c);
        targets(&mut r);
        assert_eq!(r.drivers[0].score, 0);
        let c = r.pinball.crossing.as_mut().unwrap();
        c.age = EMERGE + WALK + CROSS_TIME / 2.;
        r.drivers[0].pos = c.pos();
        r.drivers[0].height = 12.;
        targets(&mut r);
        assert_eq!(r.drivers[0].score, 0);
        assert_eq!(r.drivers[0].spin, 0.);
    }

    #[test]
    fn all_tracks_have_reachable_targets_and_crossings() {
        for course in 0..TRACKS.len() {
            let mut r = Race::new(course, 0, [0, 1, 2, 3, 1, 0], true, 0);
            for target in &r.pinball.targets {
                assert!(r.track.path.iter().any(|p| p.distance(target.pos) < 50.));
                assert!(
                    r.track
                        .pads
                        .iter()
                        .all(|pad| pad.center.distance(target.pos) > 40.)
                );
            }
            let mut seen = Vec::new();
            for _ in 0..120 * 240 {
                r.step(&[Input::default(); 4]);
                if let Some(c) = &r.pinball.crossing
                    && c.active()
                    && !seen.contains(&c.trail.animal)
                {
                    seen.push(c.trail.animal);
                }
                if r.drivers.iter().all(|d| d.finish.is_some()) {
                    break;
                }
            }
            assert_eq!(seen.len(), 3, "course {course}");
            assert!(r.drivers.iter().all(|d| d.score > 0));
        }
    }
}
