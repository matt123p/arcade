//! Meshes for the pinball targets and the little wind-up animals.
use super::{CHROME, CREAM, Mat3, Model, RUBBER, Scene, TAU, Vec2, Vec3, tint, vec2, vec3};
use crate::racing::pinball::{Animal, CROSS_TIME, Crossing, Kind, Target};
use crate::racing::race::Driver;

fn disc(scene: &mut Scene, center: Vec3, radius: f32, rgb: u32, opacity: f32) {
    let mut color = tint(rgb, opacity, 0.);
    color[3] = opacity;
    let at = |i| center + (Vec2::from_angle(i as f32 * TAU / 20.) * radius).extend(0.);
    for i in 0..20 {
        scene.triangle([center, at(i), at(i + 1)], color);
    }
}

pub(super) fn target(scene: &mut Scene, t: &Target) {
    let origin = t.pos.extend((t.pos.y - 400.) * 0.43);
    let pulse = t.flash * (0.7 + 0.3 * (t.flash * TAU * 2.).cos());
    let color = if t.flash > 0. { t.color } else { 0xffbc25 };
    let r = if t.kind == Kind::Lamp { 9. } else { 19. };
    if t.flash > 0. {
        for i in 0..5 {
            disc(
                scene,
                origin - Vec3::Z * (11. - i as f32),
                r + 27. - i as f32 * 5.,
                color,
                pulse * 0.21,
            );
        }
        for j in 0..8 {
            let v = Vec2::from_angle(TAU * j as f32 / 8.);
            let base = t.pos + v * (r + 5. + 12. * (1. - t.flash));
            scene.triangle(
                [
                    base + v.perp() * 1.8,
                    base - v.perp() * 1.8,
                    base + v * 12. * t.flash,
                ]
                .map(|p| p.extend(origin.z + 2.)),
                tint(CREAM, 1., 0.),
            );
        }
    }
    if t.kind == Kind::Lamp {
        for (z, r, c) in [
            (0., 10., RUBBER),
            (0.5, 8., color),
            (1., 5., if pulse > 0.22 { 0xffffff } else { 0xfff3a8 }),
        ] {
            disc(scene, origin + Vec3::Z * z, r, c, 1.);
        }
        return;
    }
    // The red cap compresses, then pops back up on its chrome base.
    disc(scene, origin + vec3(2., 4., -1.), 21., 0x080e17, 0.6);
    let mut m = Model {
        scene,
        origin,
        matrix: Mat3::from_rotation_x(0.46),
    };
    m.drum([0., 0., 1.], 20., 3., Vec3::Z, RUBBER);
    m.drum([0., 0., 4.], 17.5, 5., Vec3::Z, CHROME);
    let z = 10. - 4. * t.flash.powi(4) + 2. * pulse;
    m.drum([0., 0., z], 18., 6., Vec3::Z, 0xe53261);
    m.drum([0., 0., z + 3.], 14., 1., Vec3::Z, CREAM);
    m.drum(
        [0., 0., z + 4.],
        11.,
        1.5,
        Vec3::Z,
        if t.flash > 0. { color } else { 0xff3657 },
    );
    for i in 0..10 {
        let point = |i: usize| {
            let a = i as f32 * TAU / 10.;
            let r = if i.is_multiple_of(2) { 8. } else { 4. };
            vec3(a.sin() * r, -a.cos() * r, z + 5.)
        };
        let tr = |pt| m.origin + m.matrix * pt;
        m.scene.triangle(
            [vec3(0., 0., z + 5.), point(i), point(i + 1)].map(tr),
            tint(CREAM, 1., 0.),
        );
    }
}

impl Model<'_> {
    fn ball(&mut self, pos: [f32; 3], size: [f32; 3], color: u32) {
        let center = self.origin + self.matrix * Vec3::from_array(pos);
        let mat = self.matrix * Mat3::from_diagonal(Vec3::from_array(size));
        let ring = |row: usize| {
            let (z, r) = (row as f32 * TAU / 16.).sin_cos();
            std::array::from_fn::<_, 16, _>(|i| {
                let (y, x) = (i as f32 * TAU / 16.).sin_cos();
                center + mat * vec3(x * r, y * r, z)
            })
        };
        let mut prev = ring(0);
        for row in 1..=4 {
            let next = ring(row);
            for i in 0..16 {
                let j = (i + 1) % 16;
                self.face(&[prev[i], prev[j], next[j], next[i]], color);
            }
            prev = next;
        }
    }
}

pub(super) fn animal(scene: &mut Scene, c: &Crossing) {
    use Animal::*;
    let p = c.pos();
    let t = c.age;
    let scale = (t.min(CROSS_TIME - t) * 6.).min(1.);
    if scale <= 0.01 {
        return;
    }
    let step = (t * TAU * 2.2).sin();
    let jump = step.abs() * 4. + (c.hop * std::f32::consts::PI / 0.48).sin() * 23.;
    let floor = p.extend((p.y - 400.) * 0.43);
    disc(scene, floor, scale * (17. - jump * 0.17), RUBBER, 0.48);
    let origin = floor + vec3(0., -jump, 32. + jump);
    let matrix = Mat3::from_rotation_z(step * 0.12 - c.dir.x * 0.18) * scale;
    let mut m = Model {
        scene,
        origin,
        matrix,
    };
    let (fur, feet) = match c.animal {
        Rabbit => (0xfff6ed, 0xffb9be),
        Duck => (0xffdd34, 0xff8b23),
        Frog => (0x7be35d, 0x47bc65),
    };
    for side in [-1., 1.] {
        m.ball([side * 7., 12. + side * step * 3., 0.], [5., 5., 3.], feet);
        m.ball([side * 13., 6. + step * side, 1.], [4.5, 6., 3.], fur);
        match c.animal {
            Rabbit => {
                m.ball([side * 7., -15., 0.], [4.8, 11., 3.], fur);
                m.ball([side * 7., -16., 3.], [2.5, 7., 1.], feet);
            }
            Frog => m.ball([side * 8., -10., 3.], [7., 7., 5.], fur),
            Duck => m.ball([side * 2., -13., 2.], [3., 5., 3.], fur),
        }
    }
    m.ball([0., 6., 2.], [12., 8., 4.], fur);
    m.ball([0., 8., 6.], [8., 5., 2.], CREAM);
    m.ball([0., -3., 6.], [15., 12., 6.], fur);
    for side in [-1., 1.] {
        let y = if matches!(c.animal, Frog) { -9. } else { -5. };
        m.ball([side * 6.5, y, 12.], [2.5, 3.2, 1.5], 0x241e36);
        m.ball([side * 6.5 - 0.6, y - 0.9, 13.5], [0.95, 1., 0.4], 0xfffdf3);
        m.ball([side * 10., 0., 11.], [2.8, 1.7, 1.], 0xff8a95);
    }
    match c.animal {
        Duck => m.ball([0., 0., 12.], [6., 3., 2.2], feet),
        Rabbit => {
            for side in [-1., 1.] {
                m.ball([side * 2., 1., 12.], [3., 2., 1.], CREAM);
            }
            m.ball([0., -1., 13.], [2., 1.5, 1.], 0xcc5d76);
        }
        Frog => {
            m.ball([0., 0., 12.], [4., 2., 1.], 0x392947);
            m.ball([0., 1., 13.], [2.5, 1., 0.6], 0xff91a2);
        }
    }
}

// Small LED digits float above the scoring car without uploading a new
// full-screen text texture on every animation frame.
pub(super) fn points(scene: &mut Scene, d: &Driver, below: bool) {
    if d.bonus_time <= 0. {
        return;
    }
    let color = tint(0xffef86, 1., 0.);
    let y = d.pos.y
        + if below { 1. } else { -1. }
            * (46. + (crate::racing::pinball::BONUS_TIME - d.bonus_time) * 28.);
    let digits = d.bonus.to_string();
    let start = d.pos.x - digits.len() as f32 * 5.;
    let mut line = |a: Vec2, b: Vec2| {
        for (w, tint, z) in [(2.4, tint(RUBBER, 1., 0.), 259.), (1.1, color, 260.)] {
            let n = (b - a).normalize().perp() * w;
            let [a, b, c, d] = [a + n, a - n, b - n, b + n].map(|p| p.extend(z));
            scene.triangle([a, b, c], tint);
            scene.triangle([a, c, d], tint);
        }
    };
    line(vec2(start - 4., y), vec2(start + 4., y));
    line(vec2(start, y - 4.), vec2(start, y + 4.));
    for (i, ch) in digits.bytes().enumerate() {
        let mask = [0x3f, 6, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 7, 0x7f, 0x6f][(ch - b'0') as usize];
        let center = vec2(start + 10. + 10. * i as f32, y);
        let corners = [
            vec2(-3., -6.),
            vec2(3., -6.),
            vec2(3., 0.),
            vec2(3., 6.),
            vec2(-3., 6.),
            vec2(-3., 0.),
        ];
        for (j, (a, b)) in [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0), (5, 2)]
            .into_iter()
            .enumerate()
        {
            if mask & (1 << j) != 0 {
                line(center + corners[a], center + corners[b]);
            }
        }
    }
}
