use glam::Vec3;
use std::collections::VecDeque;

pub const NAMES: [&str; 3] = ["Coral Causeway", "Alpine Pass", "Midnight Quay"];
pub const STEP: f32 = 1. / 120.;
pub const LAPS: usize = 2;
pub const WIDTH: f32 = 8.;
pub const PAINT: [u32; 7] = [
    0xff3c38, 0x19cec2, 0xffb321, 0x8372fc, 0x39a4fc, 0xff638f, 0xeff4fe,
];

#[derive(Clone, Copy)]
pub struct Frame {
    pub p: Vec3,
    pub right: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
}
impl Frame {
    pub fn at(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.p + self.right * x + self.up * y + self.forward * z
    }
    pub fn yaw(mut self, angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        let (x, z) = (self.right, self.forward);
        self.right = x * c - z * s;
        self.forward = z * c + x * s;
        self
    }
}

pub struct Track {
    pub id: usize,
    pub length: f32,
    pub points: Vec<Vec3>,
    pub spacing: f32,
}
impl Track {
    pub fn new(id: usize) -> Self {
        // Survey points (east, altitude, north) in metres.
        let knots: &[[f32; 3]] = match id {
            0 => &[
                [0., 3., 0.],
                [0., 4., 190.],
                [85., 7., 310.],
                [260., 10., 340.],
                [392., 18., 421.],
                [513., 14., 362.],
                [546., 6., 192.],
                [440., 4., 60.],
                [489., 5., -118.],
                [367., 13., -234.],
                [223., 19., -171.],
                [65., 8., -146.],
            ],
            1 => &[
                [0., 20., 0.],
                [28., 30., 152.],
                [-53., 45., 281.],
                [28., 49., 385.],
                [174., 40., 319.],
                [303., 30., 415.],
                [415., 41., 339.],
                [366., 54., 195.],
                [207., 51., 165.],
                [162., 37., 63.],
                [345., 29., -22.],
                [404., 15., -162.],
                [249., 10., -291.],
                [79., 18., -221.],
            ],
            _ => &[
                [0., 8., 0.],
                [0., 9., 201.],
                [117., 12., 314.],
                [283., 7., 299.],
                [448., 5., 365.],
                [547., 7., 286.],
                [501., 13., 115.],
                [625., 16., -32.],
                [551., 6., -156.],
                [370., 4., -119.],
                [310., 9., 42.],
                [179., 14., 16.],
                [154., 8., -168.],
                [53., 4., -206.],
            ],
        };
        // Resample a closed Catmull-Rom spline by arc length so speed, lap
        // timing and traffic all use the same linear distance coordinate.
        let n = knots.len();
        let mut path = vec![(0., Vec3::from_array(knots[0]))];
        let mut length = 0.;
        for i in 0..n {
            let [a, b, c, d] = [i + n - 1, i, i + 1, i + 2].map(|j| Vec3::from_array(knots[j % n]));
            for j in 1..=100 {
                let t = j as f32 / 100.;
                let p = b + 0.5
                    * t
                    * ((c - a) + t * (2. * a - 5. * b + 4. * c - d + t * (3. * (b - c) + d - a)));
                length += p.distance(path.last().unwrap().1);
                path.push((length, p));
            }
        }
        let count = (length / 2.).round() as usize;
        let spacing = length / count as f32;
        let points = (0..count)
            .map(|i| {
                let s = i as f32 * spacing;
                let j = path.partition_point(|&(at, _)| at <= s);
                let (at, p) = path[j - 1];
                p.lerp(path[j].1, (s - at) / (path[j].0 - at))
            })
            .collect();
        Self {
            id,
            length,
            points,
            spacing,
        }
    }
    pub fn pos(&self, s: f32) -> Vec3 {
        let u = s.rem_euclid(self.length) / self.spacing;
        let i = u as usize;
        let n = self.points.len();
        self.points[i % n].lerp(self.points[(i + 1) % n], u.fract())
    }
    pub fn frame(&self, s: f32) -> Frame {
        let forward = (self.pos(s + 3.) - self.pos(s - 3.)).normalize();
        let right = Vec3::Y.cross(forward).normalize();
        let up = forward.cross(right);
        Frame {
            p: self.pos(s),
            right,
            forward,
            up,
        }
    }
    pub fn curvature(&self, s: f32) -> f32 {
        let a = self.pos(s - 12.);
        let b = self.pos(s);
        let c = self.pos(s + 12.);
        (b - a).cross(c - b).y / 1728.
    }
    // Sample bends ahead and work backwards from the apex speed using
    // v² = u² + 2ad. The second value is the target at the tightest constraint.
    fn approach(&self, s: f32, grip: f32, decel: f32) -> (f32, f32) {
        let mut limit = 86_f32.powi(2);
        let mut apex = limit;
        for i in 0..=24 {
            let d = i as f32 * 8.;
            let turn = self.curvature(s + d).abs().max(0.0001);
            let speed_sq = grip / turn;
            let allowed = speed_sq + 2. * decel * d;
            if allowed < limit {
                limit = allowed;
                apex = speed_sq;
            }
        }
        (limit.sqrt(), apex.sqrt())
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Menu,
    Grid,
    Race,
    Paused,
    Result,
}

#[derive(Default)]
pub struct Input {
    pub gas: bool,
    pub brake: bool,
    pub left: bool,
    pub right: bool,
    pub drift: bool,
    pub boost: bool,
}
#[derive(Clone, Copy)]
pub struct Car {
    pub distance: f32,
    pub x: f32,
    pub speed: f32,
    pub yaw: f32,
    pub lateral: f32,
    pub paint: usize,
    pub braking: bool,
}
impl Car {
    pub fn frame(self, track: &Track) -> Frame {
        let mut f = track.frame(self.distance);
        f.p += f.right * self.x;
        f.yaw(self.yaw)
    }
}
pub enum Sound {
    Beep,
    Go,
    Boost,
    Impact,
    Lap,
    Finish,
    Slide,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Advice {
    Brake(u16),
    Understeer,
    Oversteer,
    Drift,
}
pub const FRONT_AXLE: f32 = 1.44;
pub const REAR_AXLE: f32 = -1.43;

pub struct Skid {
    pub time: f32,
    pub from: Frame,
    pub to: Frame,
    pub axle: f32,
    pub intensity: f32,
}

pub struct Race {
    pub track: Track,
    pub phase: Phase,
    pub input: Input,
    pub cars: [Car; 7],
    pub time: f32,
    pub grid: f32,
    pub lap_one: f32,
    pub nitro: f32,
    pub boost: f32,
    pub skids: VecDeque<Skid>,
    pub drifting: bool,
    understeer: bool,
    pub advice: Option<Advice>,
    advice_time: f32,
    recovery: f32,
    wheel: f32,
    yaw_rate: f32,
    slip: f32,
    pub impact: f32,
    pub drift_points: u32,
    pub sounds: Vec<Sound>,
    drift_fraction: f32,
    skid_cooldown: f32,
}
impl Race {
    pub fn new(id: usize, paint: usize) -> Self {
        let cars = std::array::from_fn(|i| Car {
            distance: if i == 0 {
                0.
            } else {
                (i.div_ceil(2) * 11) as f32 + if i % 2 == 0 { 2. } else { 0. }
            },
            x: if i == 0 {
                0.
            } else if i % 2 == 0 {
                2.35
            } else {
                -2.35
            },
            speed: 0.,
            yaw: 0.,
            lateral: 0.,
            paint: (i + paint) % 7,
            braking: false,
        });
        Self {
            track: Track::new(id),
            phase: Phase::Menu,
            input: Input::default(),
            cars,
            time: 0.,
            grid: 3.,
            lap_one: 0.,
            nitro: 0.35,
            boost: 0.,
            skids: VecDeque::new(),
            drifting: false,
            understeer: false,
            advice: None,
            advice_time: 0.,
            recovery: 0.,
            wheel: 0.,
            yaw_rate: 0.,
            slip: 0.,
            impact: 0.,
            drift_points: 0,
            sounds: vec![],
            drift_fraction: 0.,
            skid_cooldown: 0.,
        }
    }
    pub fn start(&mut self) {
        *self = Self::new(self.track.id, self.cars[0].paint);
        self.phase = Phase::Grid;
        self.sounds.push(Sound::Beep);
    }
    pub fn pause(&mut self) {
        if matches!(self.phase, Phase::Grid | Phase::Race) {
            self.phase = Phase::Paused;
        }
        self.input = Input::default();
    }
    pub fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = if self.grid > 0. {
                Phase::Grid
            } else {
                Phase::Race
            };
        }
    }
    pub fn place(&self) -> usize {
        1 + self.cars[1..]
            .iter()
            .filter(|c| {
                c.distance >= self.track.length * LAPS as f32 || c.distance > self.cars[0].distance
            })
            .count()
    }
    pub fn lap(&self) -> usize {
        if self.lap_one > 0. { 2 } else { 1 }
    }
    pub fn points(&self) -> u32 {
        let par = self.track.length * LAPS as f32 / 46.;
        (8 - self.place() as u32) * 2000
            + self.drift_points
            + ((par + 20. - self.time).max(0.) * 100.) as u32
    }
    fn advise(&mut self) {
        // Keep each instruction readable even with rapidly changing wheel inputs.
        self.advice_time -= STEP;
        let c = self.cars[0];
        let slowed =
            matches!(self.advice, Some(Advice::Brake(target)) if c.speed*3.6<=target as f32);
        if self.advice_time > 0. && !slowed {
            return;
        }
        let (limit, apex) = self.track.approach(c.distance, 19., 22.);
        self.advice = if self.impact > 0. {
            None
        } else if self.understeer {
            Some(Advice::Understeer)
        } else if self.drifting && self.slip.abs() >= 0.35 {
            Some(Advice::Oversteer)
        } else if c.speed + 6. > limit && c.speed > apex + 2. {
            // Allow reaction time before the braking point. Round the
            // suggested corner speed to the nearest 5 km/h.
            Some(Advice::Brake((apex * 3.6 / 5.).round() as u16 * 5))
        } else if self.drifting {
            Some(Advice::Drift)
        } else {
            None
        };
        self.advice_time = if self.advice.is_some() { 0.30 } else { 0.05 };
    }
    fn player(&mut self) {
        let c = &mut self.cars[0];
        let control = &self.input;
        c.braking = control.brake;
        let steer = (control.right as i32 - control.left as i32) as f32;
        self.impact = (self.impact - STEP).max(0.);
        self.recovery = (self.recovery - STEP).max(0.);
        self.skid_cooldown -= STEP;
        self.boost = (self.boost - STEP).max(0.);
        if control.brake {
            self.boost = 0.;
        } else if control.boost
            && self.recovery <= 0.
            && self.nitro >= 0.5
            && self.boost <= 0.
            && c.speed > 10.
        {
            self.boost = 2.2;
            self.nitro -= 0.5;
            self.sounds.push(Sound::Boost);
        }
        let handbrake = control.drift && c.speed > 22. && (steer != 0. || self.drifting);
        let drive = if control.brake {
            -27.
        } else if self.recovery > 0. && control.gas {
            1.
        } else if self.boost > 0. {
            27.
        } else if control.gas {
            15. - c.speed * 0.137
        } else {
            -5.
        };
        let drag = if c.speed > 68. && self.boost <= 0. {
            17.
        } else {
            0.
        };
        let scrub = self.slip.abs() * 15. + if handbrake { 4. } else { 0. };
        c.speed = (c.speed + (drive - drag - scrub) * STEP).clamp(
            0.,
            if self.boost > 0. || c.speed > 68. {
                86.
            } else {
                68.
            },
        );

        // Single-track model. Yaw is relative to the road, yaw_rate is in
        // world space and slip is the angle between body and velocity.
        let v = c.speed.max(10.);
        let roll = (c.speed / 10.).min(1.);
        let heading = c.yaw - self.slip;
        let curve = self.track.curvature(c.distance);
        let advance = c.speed * heading.cos() / (1. - curve * c.x).clamp(0.75, 1.25);
        let road_rate = curve * advance;
        // Ease digital inputs and self-centre toward the road heading. This
        // changes steering angle only. The tyre limits still apply.
        self.wheel += (steer - self.wheel) * STEP * 10.;
        let lock = 0.11 + 2.5 / v;
        let steering =
            (self.wheel * lock - heading * 0.95 - self.slip * 0.65 - self.yaw_rate * 0.055)
                .clamp(-0.46, 0.46);
        let axle = 1.32 * self.yaw_rate / v;
        let front_request = (steering + self.slip - axle) * 155.;
        let rear_request = (self.slip + axle) * 165.;
        // Available lateral acceleration per axle (m/s²). On the brakes
        // the rear unloads more, while nitro uses up rear grip on exit.
        let front_grip = if control.brake {
            10.4
        } else if drive > 0. {
            10.9
        } else {
            11.8
        };
        let rear_grip = if handbrake {
            6.5
        } else if control.brake {
            7.9
        } else if self.boost > 0. {
            8.8
        } else {
            12.3
        };
        let front = front_request.clamp(-front_grip, front_grip);
        let rear = rear_request.clamp(-rear_grip, rear_grip);
        let turn_rate = (front + rear) / v;
        // The rear can step out. Stability assistance progressively damps
        // the rotation at large angles so countersteer can still catch it.
        self.yaw_rate += ((front - rear) * 0.72
            - self.yaw_rate * (0.48 + 3.5 * self.slip.abs())
            - self.slip * self.slip.abs() * 20.)
            * STEP;
        self.slip += (self.yaw_rate - turn_rate) * STEP;
        c.yaw += (self.yaw_rate - road_rate) * STEP;
        if roll < 1. {
            let damping = 1. - (1. - roll) * STEP * 18.;
            self.slip *= damping;
            self.yaw_rate *= damping;
            c.yaw *= damping;
        }
        c.lateral = c.speed * (c.yaw - self.slip).sin();
        c.x += c.lateral * STEP;
        c.distance += advance * STEP;

        // Running wide on saturated front tyres takes precedence over small
        // slip at the rear. A ploughing car should never earn drift points.
        self.understeer = front_request * curve.signum() > front_grip + 1.
            && curve.abs() * c.speed * c.speed > front_grip + rear_grip
            && c.lateral * curve.signum() < -0.8
            && self.slip.abs() < 0.16;
        let slide = self.slip.abs() > 0.105 && c.speed > 18. && !self.understeer;
        if (slide || self.understeer) && self.skid_cooldown <= 0. {
            self.skid_cooldown = 0.75;
            self.sounds.push(Sound::Slide);
        }
        self.drifting = slide;
        if c.x.abs() > WIDTH - 1. {
            c.x = c.x.clamp(-WIDTH + 1., WIDTH - 1.);
            if self.impact <= 0. && c.speed > 9. {
                let severity = (c.lateral.abs() / 14.).min(1.);
                self.recovery = 0.25 + 0.72 * severity;
                c.speed *= 0.72 - 0.45 * severity;
                self.impact = 0.55;
                self.sounds.push(Sound::Impact);
            }
            self.boost = 0.;
            self.understeer = false;
            self.drifting = false;
            self.slip = 0.;
            self.yaw_rate = 0.;
            c.yaw = -c.x.signum() * 0.065;
            c.lateral = c.speed * c.yaw.sin();
        } else if slide
            && self.boost <= 0.
            && self.slip.abs() < 0.45
            && self.slip.signum() * curve > 0.002
            && self.impact <= 0.
        {
            self.nitro = (self.nitro + STEP * 0.55).min(1.);
            self.drift_fraction += STEP * c.speed * 4.;
            self.drift_points = (self.drift_points + self.drift_fraction as u32).min(5000);
            self.drift_fraction = self.drift_fraction.fract();
        }
    }
    fn tyre_tracks(&mut self, before: Car) {
        while self
            .skids
            .front()
            .is_some_and(|s| self.time - s.time > 0.55)
        {
            self.skids.pop_front();
        }
        // Use the actual contact path, independent of the HUD's message timer.
        // Do not join different axles or draw across collision corrections.
        let (axle, intensity) = if self.understeer {
            (
                FRONT_AXLE,
                (0.55 + self.cars[0].lateral.abs() / 24.).min(1.),
            )
        } else if self.drifting {
            (REAR_AXLE, (0.20 + 2. * self.slip.abs()).min(1.))
        } else {
            return;
        };
        self.skids.push_back(Skid {
            time: self.time,
            from: before.frame(&self.track),
            to: self.cars[0].frame(&self.track),
            axle,
            intensity,
        });
    }
    fn opponents(&mut self) {
        let previous = self.cars;
        let finish = self.track.length * LAPS as f32;
        for i in 1..self.cars.len() {
            let car = &mut self.cars[i];
            if car.distance >= finish {
                continue;
            }
            let turn = self.track.curvature(car.distance + 34.);
            let mut line = if i % 2 == 0 { 2.4 } else { -2.4 };
            line += (turn * 175.).clamp(-2., 2.) + (car.distance * 0.017 + i as f32).sin();
            let catchup = ((previous[0].distance - car.distance) * 0.025).clamp(-3., 5.);
            let skill = i as f32;
            let limit = self
                .track
                .approach(car.distance + 5., 9.5 + skill * 0.85, 14. + skill * 0.8)
                .0;
            let mut goal = (49. + skill * 2.1 + catchup).min(limit);
            for other in previous {
                let gap = other.distance - car.distance;
                if other.distance < finish
                    && gap > 0.
                    && gap < 18.
                    && (other.x - car.x).abs() < 2.45
                {
                    line = if other.x > 0. {
                        other.x - 3.6
                    } else {
                        other.x + 3.6
                    };
                    if gap < 6. {
                        goal = goal.min(other.speed);
                    }
                }
            }
            let dx = (line.clamp(-6., 6.) - car.x).clamp(-2., 2.);
            car.lateral = dx * 1.6;
            car.x += car.lateral * STEP;
            car.yaw = dx * 0.048;
            car.braking = goal < car.speed - 0.5;
            car.speed += (goal - car.speed).clamp(-22., 8. + i as f32 * 0.32) * STEP;
            car.distance = (car.distance + STEP * car.speed).min(finish);
        }
        for i in 0..self.cars.len() {
            let (front, others) = self.cars.split_at_mut(i + 1);
            let a = &mut front[i];
            for b in others {
                if a.distance >= finish || b.distance >= finish {
                    continue;
                }
                let ds = (a.distance - b.distance + self.track.length * 0.5)
                    .rem_euclid(self.track.length)
                    - self.track.length * 0.5;
                let dx = a.x - b.x;
                if ds.abs() >= 4.35 || dx.abs() >= 2.12 {
                    continue;
                }
                let side = if dx >= 0. { 1. } else { -1. };
                let kick = side * (2.15 - dx.abs()) * 0.55;
                a.x = (a.x + kick).clamp(-7., 7.);
                b.x = (b.x - kick).clamp(-7., 7.);
                if i == 0 && self.impact <= 0. {
                    a.lateral = side * 4.5;
                    a.yaw = self.slip + (a.lateral / a.speed.max(16.)).asin();
                    a.speed *= 0.87;
                    self.impact = 0.42;
                    self.sounds.push(Sound::Impact);
                }
            }
        }
    }
    pub fn step(&mut self) {
        if self.phase == Phase::Grid {
            let old = self.grid.ceil();
            self.grid = (self.grid - STEP).max(0.);
            if self.grid == 0. {
                self.phase = Phase::Race;
                self.sounds.push(Sound::Go);
            } else if old != self.grid.ceil() {
                self.sounds.push(Sound::Beep);
            }
            return;
        }
        if self.phase != Phase::Race {
            return;
        }
        self.time += STEP;
        let before = self.cars[0];
        self.player();
        self.tyre_tracks(before);
        self.opponents();
        self.advise();
        if self.lap_one == 0. && self.cars[0].distance >= self.track.length {
            self.lap_one = self.time;
            self.sounds.push(Sound::Lap);
        }
        if self.cars[0].distance >= self.track.length * LAPS as f32 {
            self.cars[0].distance = self.track.length * LAPS as f32;
            self.phase = Phase::Result;
            self.input = Input::default();
            self.sounds.push(Sound::Finish);
        }
    }
}

// A simple centreline driver for deterministic motion previews and race tests.
impl Race {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn guide(&mut self) {
        let c = self.cars[0];
        let turn = self.track.curvature(c.distance + c.speed * 0.18);
        let correction =
            turn * c.speed * c.speed - c.x * 4.0 - c.lateral * 3.6 - self.yaw_rate * 2.;
        self.input.left = correction < -1.2;
        self.input.right = correction > 1.2;
        let (limit, _) = self.track.approach(c.distance + 3., 21., 23.);
        self.input.brake = c.speed > limit;
        self.input.gas = c.speed < limit - 0.4;
        self.input.drift = turn.abs() > 0.007 && c.speed > 26. && self.slip.abs() < 0.16;
        self.input.boost = limit > 73. && self.nitro >= 0.5;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_tracks_join_smoothly_and_are_drivable() {
        for id in 0..NAMES.len() {
            let track = Track::new(id);
            assert!(track.length > 1800.);
            let a = track.frame(-0.02);
            let b = track.frame(track.length + 0.02);
            assert!(a.p.distance(b.p) < 0.05);
            assert!(a.forward.dot(b.forward) > 0.999);
            for i in 0..track.points.len() {
                let s = i as f32 * track.spacing;
                let f = track.frame(s);
                assert!(f.forward.is_normalized() && f.up.is_normalized());
                assert!(track.curvature(s).abs() * WIDTH < 0.6);
            }
        }
    }
    fn run(id: usize, steer: bool, brake: bool) -> Race {
        let mut r = Race::new(id, 0);
        r.start();
        r.input.gas = true;
        for _ in 0..36000 {
            if steer {
                r.guide();
                if !brake {
                    r.input.gas = true;
                    r.input.brake = false;
                }
            }
            r.step();
            if r.phase == Phase::Result {
                break;
            }
        }

        r
    }
    #[test]
    fn skilled_driver_can_win_but_throttle_alone_cannot() {
        for (id, name) in NAMES.iter().enumerate() {
            let driven = run(id, true, true);
            let flat_out = run(id, true, false);
            let straight = run(id, false, false);
            println!(
                "{} braking {:.1}s, full throttle {:.1}s (place {})",
                name,
                driven.time,
                flat_out.time,
                flat_out.place()
            );
            assert_eq!(flat_out.phase, Phase::Result);
            assert!(flat_out.time > driven.time + 2.);
            assert!(flat_out.place() > 1);
            assert_eq!(driven.phase, Phase::Result);
            assert_eq!(driven.place(), 1);
            assert!(driven.lap_one > 0. && driven.lap_one < driven.time);
            assert!(straight.place() > 1);
            assert!(driven.drift_points > 0);
        }
    }
    #[test]
    fn steering_into_a_bend_charges_and_spends_nitro() {
        let mut r = Race::new(0, 0);
        r.phase = Phase::Race;
        let d = (0..r.track.length as usize)
            .find(|i| (0..30).all(|k| r.track.curvature((i + k) as f32) > 0.004))
            .unwrap();
        r.cars[0].distance = d as f32;
        r.cars[0].speed = 45.;
        r.input.right = true;
        r.input.drift = true;
        r.input.gas = true;
        for _ in 0..70 {
            r.player();
        }
        assert!(r.drifting && r.slip > 0.1);
        assert!(r.nitro >= 0.5 && r.drift_points > 0);
        r.input.boost = true;
        r.input.right = false;
        let speed = r.cars[0].speed;
        r.player();
        assert!(r.boost > 2. && r.nitro < 0.1 && r.cars[0].speed > speed);
    }
    #[test]
    fn braking_advice_anticipates_the_corner_and_stops_at_safe_speed() {
        let mut r = Race::new(1, 0);
        r.cars[0].speed = 68.;
        for i in 0..r.track.length as usize {
            r.cars[0].distance = i as f32;
            r.advice_time = 0.;
            r.advise();
            if let Some(Advice::Brake(target)) = r.advice
                && r.track.curvature(i as f32).abs() * 68. * 68. < 15.
                && target < 165
            {
                r.cars[0].speed = target as f32 / 3.6;
                r.advise();
                assert_eq!(r.advice, None);
                return;
            }
        }
        panic!("no advance warning on the approach to a tight bend");
    }

    #[test]
    fn front_grip_runs_out_at_speed_and_the_handbrake_breaks_rear_grip() {
        let track = Track::new(0);
        let d = (0..track.length as usize)
            .find(|&i| (0..35).all(|n| track.curvature((i + n) as f32) > 0.007))
            .unwrap() as f32;
        let corner = |speed, drift| {
            let mut race = Race::new(0, 0);
            race.cars[0].distance = d;
            race.cars[0].speed = speed;
            race.input.gas = true;
            race.input.right = true;
            race.input.drift = drift;
            for _ in 0..58 {
                race.player();
            }
            race
        };
        let fast = corner(68., false);
        let safe = corner(36., false);
        let slide = corner(36., true);
        assert!(fast.understeer && !safe.understeer);
        assert!(fast.cars[0].lateral < safe.cars[0].lateral - 5.);
        assert!(slide.slip > safe.slip + 0.08 && slide.drifting);
        assert_eq!(fast.drift_points, 0);
        let mut caught = slide;
        let mut released = corner(36., true);
        for race in [&mut caught, &mut released] {
            race.input.drift = false;
            race.input.right = false;
        }
        caught.input.left = true;
        for _ in 0..42 {
            caught.player();
            released.player();
        }
        assert!(
            caught.slip.abs() < 0.105 && caught.slip.abs() < released.slip.abs(),
            "countersteering {} vs releasing {}",
            caught.slip,
            released.slip
        );
    }
    #[test]
    fn skid_marks_follow_the_slipping_axle_and_freeze_on_pause() {
        let mut race = Race::new(0, 0);
        race.phase = Phase::Race;
        let mut car = race.cars[0];
        race.tyre_tracks(car);
        assert!(race.skids.is_empty());
        race.understeer = true;
        race.cars[0].distance += 0.4;
        race.tyre_tracks(car);
        assert_eq!(race.skids[0].axle, FRONT_AXLE);
        car = race.cars[0];
        race.understeer = false;
        race.drifting = true;
        race.slip = 0.42;
        race.cars[0].distance += 0.3;
        race.tyre_tracks(car);
        assert_eq!(race.skids[1].axle, REAR_AXLE);
        assert_eq!(race.skids[0].to.p, race.skids[1].from.p);
        race.pause();
        for _ in 0..120 {
            race.step();
        }
        assert_eq!(race.skids.len(), 2);
        race.time += 1.;
        race.drifting = false;
        race.tyre_tracks(car);
        assert!(race.skids.is_empty());
    }
    #[test]
    fn contact_costs_speed_and_separates_cars() {
        let mut r = Race::new(0, 0);
        r.cars[0].speed = 52.;
        r.cars[1].distance = 2.;
        r.cars[1].x = 0.55;
        r.opponents();
        assert!(r.cars[0].speed < 52. && r.impact > 0.);
        assert!(r.cars[1].x - r.cars[0].x > 2.1);
        r.cars[0].x = 7.1;
        r.boost = 1.;
        r.impact = 0.;
        r.player();
        assert_eq!(r.boost, 0.);
        assert!(r.cars[0].x <= 7.);
    }
}
