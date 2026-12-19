//! Moulded toy parts, modelled in local coordinates with the nose along +X.
mod pinball;
use super::race::{Driver, PAINT};
use crate::render::Scene;
use glam::{Mat3, Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

const RUBBER: u32 = 0x202635;
const DARK: u32 = 0x343f56;
const CHROME: u32 = 0xd2e0e9;
const GLASS: u32 = 0x255373;
const CREAM: u32 = 0xfff9d9;

struct Model<'a> {
    scene: &'a mut Scene,
    origin: Vec3,
    matrix: Mat3,
}
fn tint(c: u32, light: f32, shine: f32) -> [f32; 4] {
    let channel = |shift: u32| (((c >> shift) & 255) as f32 / 255. * light + shine).min(1.);
    [channel(16), channel(8), channel(0), 1.]
}
impl Model<'_> {
    fn face(&mut self, points: &[Vec3], color: u32) {
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize_or_zero();
        if normal.z <= 0. {
            return;
        }
        let sun = vec3(-0.42, -0.56, 0.71);
        let light = 0.61 + 0.52 * normal.dot(sun).max(0.) + 0.06 * normal.z;
        let shine = 0.34 * normal.dot((sun + Vec3::Z).normalize()).max(0.).powi(22);
        let rgba = tint(color, light, shine);
        for i in 2..points.len() {
            self.scene
                .triangle([points[0], points[i - 1], points[i]], rgba);
        }
    }
    fn body(&mut self, center: [f32; 3], size: [f32; 3], bevel: f32, color: u32) {
        let [x, y, z] = center;
        let [a, b, h] = size.map(|v| v * 0.5);
        let r = bevel.min(a * 0.85).min(b * 0.85);
        let ring = |inset: f32, height: f32| {
            let (a, b, r) = (a - inset, b - inset, (r - inset * 0.5).max(0.));
            [
                (a, -b + r),
                (a, b - r),
                (a - r, b),
                (-a + r, b),
                (-a, b - r),
                (-a, -b + r),
                (-a + r, -b),
                (a - r, -b),
            ]
            .map(|(u, v)| self.origin + self.matrix * vec3(x + u, y + v, z + height))
        };
        let k = (r * 0.55).min(h * 0.72);
        let bottom = ring(0., -h);
        let shoulder = ring(0., h - k);
        let top = ring(k, h);
        if r == 0. {
            self.face(&[top[0], top[2], top[4], top[6]], color);
        } else {
            self.face(&top, color);
        }
        for i in 0..8 {
            let j = (i + 1) % 8;
            self.face(&[bottom[i], bottom[j], shoulder[j], shoulder[i]], color);
            if k > 0. {
                self.face(&[shoulder[i], shoulder[j], top[j], top[i]], color);
            }
        }
    }

    fn drum(&mut self, center: [f32; 3], radius: f32, thick: f32, axis: Vec3, color: u32) {
        let u = if axis.x.abs() > 0.5 { Vec3::Y } else { Vec3::X };
        let v = axis.cross(u);
        let center = self.origin + self.matrix * Vec3::from_array(center);
        let h = self.matrix * axis * (thick * 0.5);
        let mut last = self.matrix * u * radius;
        for i in 1..=16 {
            let (s, c) = (i as f32 * TAU / 16.).sin_cos();
            let pt = self.matrix * (u * c + v * s) * radius;
            self.face(&[center + h, center + last + h, center + pt + h], color);
            self.face(&[center - h, center + pt - h, center + last - h], color);
            self.face(
                &[
                    center + last - h,
                    center + pt - h,
                    center + pt + h,
                    center + last + h,
                ],
                color,
            );
            last = pt;
        }
    }
    fn wheels(&mut self, large: bool, spin: f32) {
        let (r, y) = if large { (8., 14.) } else { (6.2, 12.4) };
        for x in [-14., 14.] {
            for side in [-1., 1.] {
                let axis = Vec3::Y * side;
                self.drum([x, y * side, r], r, 7., axis, RUBBER);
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
                            DARK,
                        );
                    }
                }
            }
        }
    }

    fn toy(&mut self, kind: usize, c: u32, spin: f32) {
        self.body([0., 0., 5.], [43., 23., 5.], 2., RUBBER);
        if kind == 1 {
            for side in [-1., 1.] {
                self.body([0., 13. * side, 6.], [46., 8., 12.], 3.8, RUBBER);
                for j in -5..=5 {
                    self.body(
                        [j as f32 * 3.8, 13. * side, 12.],
                        [2.6, 8.2, 1.2],
                        0.4,
                        DARK,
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
        self.wheels(tall, spin);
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

pub fn vehicle(
    scene: &mut Scene,
    kind: usize,
    player: usize,
    pos: Vec2,
    yaw: f32,
    scale: f32,
    spin: f32,
) {
    let showcase = scale > 1.;
    let tilt = if showcase { 0.97 } else { 0.46 };
    let origin = pos.extend(if showcase { 0. } else { (pos.y - 400.) * 0.43 });
    let matrix = Mat3::from_rotation_x(tilt) * Mat3::from_rotation_z(yaw) * scale;
    let mut m = Model {
        scene,
        origin,
        matrix,
    };
    for (layer, (size, alpha)) in [(1.18, 0.12), (1.05, 0.21), (0.92, 0.35)]
        .into_iter()
        .enumerate()
    {
        let center = origin + matrix * vec3(2., 3., 0.01 * layer as f32);
        let point = |i: usize| {
            let (s, c) = (i as f32 * TAU / 32.).sin_cos();
            center + matrix * vec3(26. * size * c, 17. * size * s, 0.)
        };
        for i in 0..32 {
            m.scene.triangle(
                [center, point(i), point(i + 1)],
                [0.02 * alpha, 0.04 * alpha, 0.1 * alpha, alpha],
            );
        }
    }
    m.toy(kind, PAINT[player], spin);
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
    for (time, points) in &race.marks {
        let alpha = 0.49 * (1. - (race.time - time) / 2.);
        let color = [0.035 * alpha, 0.055 * alpha, 0.1 * alpha, alpha];
        let [a, b, c, d] = points.map(|p| p.extend((p.y - 400.) * 0.43 - 12.));
        scene.triangle([a, b, c], color);
        scene.triangle([a, c, d], color);
    }
    for t in &race.pinball.targets {
        pinball::target(scene, t);
    }
    if let Some(crossing) = &race.pinball.crossing {
        pinball::animal(scene, crossing);
    }
    // Plastic cones next to the braking zones.
    for pad in &race.track.pads {
        let s = pad.s;
        let mut previous = None;
        for i in 0..3 {
            let (p, dir) = race.track.sample(s + 84. + i as f32 * 27.);
            let side = dir.perp_dot(race.track.sample(s + 140.).1).signum();
            let p = p + dir.perp() * side * 84.;
            if !(98. ..734.).contains(&p.y)
                || previous.is_some_and(|last| p.distance(last) < 23.)
                || race
                    .track
                    .path
                    .iter()
                    .any(|pt| pt.distance_squared(p) < 81. * 81.)
            {
                continue;
            }
            previous = Some(p);
            let mut m = Model {
                scene,
                origin: p.extend((p.y - 400.) * 0.43),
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
    let center = d.pos.extend((d.pos.y - 400.) * 0.43 - 6.);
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
