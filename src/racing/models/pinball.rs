//! Pinball targets and LED scores.
use super::{CHROME, CREAM, Mat3, Model, RUBBER, Scene, TAU, Vec2, Vec3, tint, vec2, vec3};
use crate::racing::pinball::{Kind, Target};
use crate::racing::race::Driver;

pub(in crate::racing) fn disc(
    scene: &mut Scene,
    center: Vec3,
    radius: f32,
    rgb: u32,
    opacity: f32,
) {
    let mut color = tint(rgb, opacity, 0.);
    color[3] = opacity;
    let at = |i| center + (Vec2::from_angle(i as f32 * TAU / 20.) * radius).extend(0.);
    for i in 0..20 {
        scene.triangle([center, at(i), at(i + 1)], color);
    }
}

pub(super) fn target(scene: &mut Scene, t: &Target) {
    let origin = t.pos.extend((t.pos.y - 1600.) * 0.045);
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
