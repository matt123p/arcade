use glam::Vec3;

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
    pub drifting: bool,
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
            drifting: false,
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
    fn player(&mut self) {
        let c = &mut self.cars[0];
        let control = &self.input;
        let steer = (control.right as i32 - control.left as i32) as f32;
        let turn = self.track.curvature(c.distance + 6.);
        self.impact = (self.impact - STEP).max(0.);
        let slide = control.drift && c.speed > 22. && steer != 0.;
        self.skid_cooldown -= STEP;
        if slide && !self.drifting && self.skid_cooldown <= 0. {
            self.skid_cooldown = 0.55;
            self.sounds.push(Sound::Slide);
        }
        self.drifting = slide;
        self.boost = (self.boost - STEP).max(0.);
        if control.boost && self.nitro >= 0.5 && self.boost <= 0. && c.speed > 10. {
            self.boost = 2.2;
            self.nitro -= 0.5;
            self.sounds.push(Sound::Boost);
        }
        let throttle = if self.boost > 0. {
            27.
        } else if control.gas {
            15. - c.speed * 0.137
        } else {
            -5.
        };
        let drag = if slide { 4. } else { 0. }
            + if c.speed > 68. && self.boost <= 0. {
                17.
            } else {
                0.
            };
        let force = if control.brake { -30. } else { throttle - drag };
        c.speed = (c.speed + force * STEP).clamp(
            0.,
            if self.boost > 0. || c.speed > 68. {
                86.
            } else {
                68.
            },
        );
        let pace = (c.speed / 38.).min(1.);
        // Lateral velocity is relative to the centreline. The outward
        // force grows with speed squared and changes sign in left bends.
        let push = (turn * c.speed * c.speed * 0.225).clamp(-14., 14.);
        let target =
            steer * pace * if slide { 13. } else { 10. } - push * if slide { 0.68 } else { 1. };
        c.lateral += (target - c.lateral) * STEP * if slide { 4.8 } else { 8. };
        c.x += c.lateral * STEP;
        c.yaw += (steer * pace * if slide { 0.49 } else { 0.12 } - c.yaw) * STEP * 7.;
        if c.x.abs() > WIDTH - 1. {
            c.x = c.x.clamp(-WIDTH + 1., WIDTH - 1.);
            c.lateral = -c.x.signum() * 2.;
            if self.impact <= 0. && c.speed > 9. {
                c.speed *= 0.71;
                self.impact = 0.55;
                self.boost = 0.;
                self.sounds.push(Sound::Impact);
            }
        } else if slide && steer * turn > 0.002 && self.impact <= 0. {
            self.nitro = (self.nitro + STEP * 0.39).min(1.);
            self.drift_fraction += STEP * c.speed * 4.;
            self.drift_points = (self.drift_points + self.drift_fraction as u32).min(5000);
            self.drift_fraction = self.drift_fraction.fract();
        }
        c.distance += STEP * c.speed / (1. - turn * c.x).clamp(0.88, 1.12);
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
            let mut goal = 50.5 + i as f32 * 2.12 + catchup - (turn.abs() * 640.).min(18.);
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
            car.speed += (goal - car.speed).clamp(-13., 10. + i as f32 * 0.34) * STEP;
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
        self.player();
        self.opponents();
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
    pub fn guide(&mut self) {
        let c = self.cars[0];
        let turn = self.track.curvature(c.distance + 8.);
        let correction = turn * c.speed * c.speed * 0.225 - c.x * 2.2 - c.lateral * 0.47;
        self.input.left = correction < -1.5;
        self.input.right = correction > 1.5;
        self.input.drift = turn.abs() > 0.009;
        self.input.boost = turn.abs() < 0.002 && self.nitro >= 0.5;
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
    fn run(id: usize, steer: bool) -> Race {
        let mut r = Race::new(id, 0);
        r.start();
        r.input.gas = true;
        for _ in 0..36000 {
            if steer {
                r.guide();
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
        for id in 0..NAMES.len() {
            let driven = run(id, true);
            let straight = run(id, false);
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
        for _ in 0..50 {
            r.player();
        }
        assert!(r.nitro >= 0.5 && r.drift_points > 0);
        r.input.boost = true;
        r.input.right = false;
        let speed = r.cars[0].speed;
        r.player();
        assert!(r.boost > 2. && r.nitro < 0.1 && r.cars[0].speed > speed);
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
