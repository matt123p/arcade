//! Moulded toy parts, modelled in local coordinates with the nose along +X.
mod animals;
pub(super) mod pinball;
use super::race::{Coat, Driver, PAINT, TOY_SCALE, TOY_TILT, WIDTH, wheel_gauge};
use crate::render::Scene;
use glam::{Mat3, Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

const RUBBER: u32 = 0x202635;
const DARK: u32 = 0x343f56;
const CHROME: u32 = 0xd2e0e9;
const GLASS: u32 = 0x255373;
const CREAM: u32 = 0xfff9d9;

use crate::model::{Model, tint};
impl Model<'_> {
    fn wheels(&mut self, kind: usize, spin: f32, paint: [Coat; 4]) {
        let large = kind >= 2;
        let r = if large { 8. } else { 6.2 };
        let y = wheel_gauge(kind);
        for (axle, x) in [-14., 14.].into_iter().enumerate() {
            for (i, side) in [-1., 1.].into_iter().enumerate() {
                let paint = paint[axle * 2 + i];
                let axis = Vec3::Y * side;
                self.drum([x, y * side, r], r, 7., axis, paint.over(RUBBER));
                self.drum([x, (y + 3.6) * side, r], r * 0.65, 0.6, axis, CHROME);
                self.drum([x, (y + 4.) * side, r], r * 0.43, 0.5, axis, DARK);
                self.drum([x, (y + 4.4) * side, r], r * 0.23, 0.55, axis, CREAM);
                if large {
                    for j in 0..8 {
                        let a = spin + j as f32 * TAU / 8.;
                        self.body(
                            [x + 7.6 * a.cos(), y * side, r + 7.6 * a.sin()],
                            [2., 7.4, 2.],
                            0.42,
                            paint.over(DARK),
                        );
                    }
                }
            }
        }
    }

    fn toy(&mut self, kind: usize, c: u32, spin: f32, paint: [Coat; 4]) {
        self.body([0., 0., 5.], [43., 23., 5.], 2., RUBBER);
        if kind == 1 {
            for (i, side) in [-1., 1.].into_iter().enumerate() {
                self.body([0., 13. * side, 6.], [46., 8., 12.], 3.8, RUBBER);
                for j in -5..=5 {
                    self.body(
                        [j as f32 * 3.8, 13. * side, 12.],
                        [2.6, 8.2, 1.2],
                        0.4,
                        paint[i + if j > 0 { 2 } else { 0 }].over(DARK),
                    );
                }
                for j in -2..=2 {
                    self.drum([j as f32 * 8., 17. * side, 6.], 3.65, 1., Vec3::Y, c);
                }
            }
            self.body([0., 0., 11.], [42., 21., 11.], 3., c);
            self.body([-9., 0., 17.], [13., 16., 1.], 0.5, DARK);
            for x in -3..=0 {
                self.body([x as f32 * 3. - 5., 0., 18.], [1., 13., 1.], 0., CHROME);
            }
            self.drum([2., 0., 17.], 10., 2., Vec3::Z, DARK);
            self.body([2., 0., 21.], [20., 18., 8.], 3.8, c);
            self.drum([19., 0., 21.], 2.2, 21., Vec3::X, CHROME);
            self.drum([28., 0., 21.], 3.05, 6., Vec3::X, DARK);
            self.drum([0., 0., 25.], 5., 1.7, Vec3::Z, CREAM);
            self.body([0., 0., 26.], [6., 2., 1.], 0., c);
            self.body([0., 0., 26.], [2., 6., 1.], 0., c);
            return;
        }
        let tall = kind >= 2;
        let z = if tall { 12. } else { 9. };
        self.wheels(kind, spin, paint);
        self.body([0., 0., z], [46., if tall { 23. } else { 26. }, 9.], 3., c);
        self.body([23., 0., z - 2.], [2., 21., 3.], 0.8, CHROME);
        self.body([23., 0., z + 0.5], [1., 10., 2.], 0., RUBBER);
        for s in [-1., 1.] {
            self.body([22., s * 8., z + 2.], [3., 5., 3.5], 0.9, 0xffec94);
            self.body([-22., s * 8., z + 1.], [2., 5., 3.], 0.5, 0xf43628);
            self.body([3., s * 13., z + 5.], [4., 3., 2.], 0.7, c);
        }
        match kind {
            0 => {
                self.body([-2., 0., 15.], [24., 21., 7.], 3.7, GLASS);
                self.body([-3., 0., 18.5], [13., 20., 2.7], 1.4, c);
                for s in [-1., 1.] {
                    for (x, z, w) in [(15., 13.7, 11.), (-3., 20., 12.), (-17., 13.7, 6.)] {
                        self.body([x, 2.65 * s, z], [w, 3.45, 0.5], 0., CREAM);
                    }
                    self.body([-19., s * 7., 15.], [2., 2., 5.], 0.3, RUBBER);
                }
                self.body([-19., 0., 18.], [4., 29., 2.], 0.85, DARK);
            }
            2 => {
                self.body([-2., 0., 18.], [19., 18., 7.], 3., RUBBER);
                self.body([6., 0., 20.], [3., 18., 6.], 1., GLASS);
                self.body([-4., 0., 20.], [6., 12., 4.], 1.5, c);
                for s in [-1., 1.] {
                    self.body([-7., s * 9., 20.], [4., 2., 9.], 0.6, CREAM);
                    self.body([-18., s * 6., 18.], [8., 3., 3.], 0.8, CHROME);
                }
                self.body([-7., 0., 24.], [4., 20., 2.], 0.75, CREAM);
                self.body([-19., 0., 21.], [5., 31., 2.], 0.9, c);
                self.body([14., 0., 16.5], [11., 6., 0.8], 0., DARK);
            }
            _ => {
                self.body([4., 0., 20.], [17., 21., 10.], 2., GLASS);
                self.body([3., 0., 25.], [14., 22., 2.5], 1.1, CREAM);
                self.body([-13., 0., 16.5], [16., 18., 1.], 0.3, DARK);
                for j in -2..=2 {
                    self.body([-13., j as f32 * 3., 17.], [14., 1., 1.], 0., RUBBER);
                }
                for s in [-1., 1.] {
                    self.body([-13., 10. * s, 18.], [18., 3., 4.], 0.9, c);
                }
                self.body([-21., 0., 18.], [3., 22., 4.], 0.75, c);
            }
        }
    }
}

pub fn racing_toy(scene: &mut Scene, d: &Driver, player: usize, scale: f32) {
    let yaw = d.yaw();
    let matrix = Mat3::from_rotation_x(TOY_TILT) * Mat3::from_rotation_z(yaw) * (TOY_SCALE * scale);
    let origin = d.pos.extend((d.pos.y - 1600.) * 0.045);
    shadow(scene, origin, matrix, d.height);
    let mut m = Model {
        scene,
        origin: origin + vec3(0., -d.height * 0.64, d.height),
        matrix: matrix
            * Mat3::from_rotation_y(-d.vertical_speed * 0.0012)
            * (1. + d.height * 0.012),
    };
    m.toy(d.model, PAINT[player], d.progress / 7., d.paint);
}

pub fn vehicle(
    scene: &mut Scene,
    kind: usize,
    player: usize,
    pos: Vec2,
    yaw: f32,
    scale: f32,
    spin: f32,
) {
    display_toy(scene, kind, player, pos.extend(0.), yaw, scale, spin);
}

pub(super) fn display_toy(
    scene: &mut Scene,
    kind: usize,
    player: usize,
    origin: Vec3,
    yaw: f32,
    scale: f32,
    spin: f32,
) {
    let matrix = Mat3::from_rotation_x(0.97) * Mat3::from_rotation_z(yaw) * scale;
    shadow(scene, origin, matrix, 0.);
    Model {
        scene,
        origin,
        matrix,
    }
    .toy(kind, PAINT[player], spin, [Coat::default(); 4]);
}

fn shadow(scene: &mut Scene, origin: Vec3, matrix: Mat3, height: f32) {
    for (layer, (size, alpha)) in [(1.18, 0.12), (1.05, 0.21), (0.92, 0.35)]
        .into_iter()
        .enumerate()
    {
        let alpha = alpha / (1. + height * 0.035);
        let center = origin + matrix * vec3(2., 3., 0.01 * layer as f32);
        let point = |i: usize| {
            let (s, c) = (i as f32 * TAU / 32.).sin_cos();
            center + matrix * vec3(26. * size * c, 17. * size * s, 0.)
        };
        for i in 0..32 {
            scene.triangle(
                [center, point(i), point(i + 1)],
                [0.02 * alpha, 0.04 * alpha, 0.1 * alpha, alpha],
            );
        }
    }
}

pub fn pointer(s: &mut Scene, pos: Vec2, id: usize, below: bool) {
    let side = if below { -1. } else { 1. };
    for (size, col) in [(12., 0xffffff), (9., PAINT[id])] {
        let center = pos - vec2(0., side * 36.);
        s.triangle(
            [vec2(-1., -0.6), vec2(1., -0.6), vec2(0., 0.85)]
                .map(|d| (center + d * size * side).extend(250.)),
            tint(col, 1., 0.),
        );
    }
}

// The flat road is behind the meshes. Keep tyre marks just below the contact shadows.
pub fn trackside(scene: &mut Scene, race: &super::race::Race) {
    for (time, points, paint) in &race.marks {
        let alpha = 0.49 * (1. - (race.time - time) / 2.);
        let color = match paint {
            Some(coat) => crate::model::color(coat.color, coat.amount * (alpha * 4.).min(1.)),
            None => [0.035 * alpha, 0.055 * alpha, 0.1 * alpha, alpha],
        };
        let [a, b, c, d] = points.map(|p| p.extend((p.y - 1600.) * 0.045 - 12.));
        scene.triangle([a, b, c], color);
        scene.triangle([a, c, d], color);
    }
    for t in &race.pinball.targets {
        pinball::target(scene, t);
    }
    if let Some(crossing) = &race.pinball.crossing {
        animals::draw(scene, crossing);
    }
    // Plastic cones next to the braking zones.
    for pad in race.track.pads.iter().take(4) {
        let s = pad.s;
        let mut previous = None;
        for i in 0..3 {
            let (p, dir) = race.track.sample(s + 84. + i as f32 * 27.);
            let side = dir.perp_dot(race.track.sample(s + 140.).1).signum();
            let p = p + dir.perp() * side * (WIDTH + 18.);
            if previous.is_some_and(|last| p.distance(last) < 23.)
                || race.track.hazards.iter().any(|h| {
                    matches!(h.kind, super::hazards::Kind::Area(_))
                        && (h.pos + h.dir * 65.).distance_squared(p) < 55. * 55.
                })
                || race
                    .track
                    .path
                    .iter()
                    .any(|pt| pt.distance_squared(p) < (WIDTH + 14.).powi(2))
            {
                continue;
            }
            previous = Some(p);
            let mut m = Model {
                scene,
                origin: p.extend((p.y - 1600.) * 0.045),
                matrix: Mat3::from_rotation_x(0.46) * Mat3::from_rotation_z(dir.to_angle()),
            };
            m.body([2., 3., 0.], [19., 19., 2.], 3., 0x563539);
            m.body([0., 0., 2.], [18., 18., 4.], 2., 0xff5d2b);
            for (z, r, col) in [(5., 7., 0xff5d2b), (9., 5.5, CREAM), (13., 4., 0xff5d2b)] {
                m.drum([0., 0., z], r, 4., Vec3::Z, col);
            }
        }
    }
}

// A coloured arc under the toy drains as the pickup expires.
pub fn effect(scene: &mut Scene, d: &Driver) {
    let center = d.pos.extend((d.pos.y - 1600.) * 0.045 - 6.);
    if let Some(power) = d.power() {
        let fraction = d.remaining / power.duration();
        let point = |step: f32, r: f32| {
            let a = TAU * (step - 0.25);
            center + vec3(a.cos() * r, a.sin() * r * 0.91, 0.)
        };
        let color = tint(power.color(), 1., 0.);
        for i in 0..40 {
            let a = i as f32 / 40.;
            if a >= fraction {
                break;
            }
            let b = (a + 0.025).min(fraction);
            let [p, q, r, s] = [point(a, 25.), point(a, 28.), point(b, 28.), point(b, 25.)];
            scene.triangle([p, q, r], color);
            scene.triangle([p, r, s], color);
        }
    }
    if d.wet > 0. && d.height == 0. {
        let forward = Vec2::from_angle(d.angle);
        let intensity = (d.wet * 4.).min(1.) * (d.velocity.length() / 120.).min(1.);
        for side in [-1., 1.] {
            for j in 0..7 {
                let age = (d.progress / 46. + j as f32 / 7.).rem_euclid(1.);
                let pos = d.pos - forward * (14. + age * 39.)
                    + forward.perp() * side * (9. + age * (10. + (j % 3) as f32 * 5.));
                pinball::disc(
                    scene,
                    pos.extend(center.z + 4.),
                    3. - age * 1.7,
                    d.spray,
                    intensity * (1. - age),
                );
            }
        }
    }
    if d.slide > 0. {
        let alpha = (d.slide * 5.).min(1.);
        for i in 0..7 {
            let dir = Vec2::from_angle(TAU * i as f32 / 7. + 0.2);
            let base = d.pos + dir * (34. - d.slide * 35.);
            scene.triangle(
                [
                    base + dir.perp() * 1.6,
                    base - dir.perp() * 1.6,
                    base + dir * 8.,
                ]
                .map(|p| p.extend(212.)),
                [alpha, 0.8 * alpha, 0.3 * alpha, alpha],
            );
        }
    }
}

pub fn bonus(scene: &mut Scene, d: &Driver, below: bool) {
    pinball::points(scene, d, below);
}

pub fn wreck(s: &mut Scene, d: &Driver, i: usize, crash: super::race::Crash) {
    let t = 1. - d.crash_time / 0.7;
    if crash == super::race::Crash::Fall {
        let mut car = *d;
        car.angle += t * TAU;
        racing_toy(s, &car, i, (1. - t * 1.6).max(0.));
        return;
    }
    for j in 0..24 {
        let dir = Vec2::from_angle(j as f32 * 2.4);
        let p = d.pos + dir * t * (45. + (j % 5) as f32 * 17.);
        let shade = [0xff5a19, 0xffda65, 0xfff5ce, PAINT[i]][j % 4];
        pinball::disc(s, p.extend(120.), (1. - t) * 17., shade, 1. - t);
    }
}
