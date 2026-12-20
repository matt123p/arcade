use super::game::*;
use crate::{
    canvas::{Canvas, rounded},
    model::{Model, color, streak, tint},
    render::Scene,
};
use glam::{Mat3, Vec2, Vec3, vec2, vec3};
use tiny_skia::Pixmap;

pub const COLORS: [u32; 7] = [
    0xff537d, 0xff9451, 0xffdc58, 0x4be6a4, 0x39d8f4, 0x738aff, 0xc570ff,
];
pub const ICE: u32 = 0x62f4ff;
pub const PINK: u32 = 0xff69ac;
pub const INK: u32 = 0x0d1128;
pub const WHITE: u32 = 0xf1f8ff;
pub const DIM: u32 = 0xa3afd9;

pub fn power_color(p: Power) -> u32 {
    match p {
        Power::Split => PINK,
        Power::Wide => ICE,
        Power::Shield => 0xffdb68,
    }
}

pub fn backdrop(court: usize) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    c.fill(&rounded(0., 0., 1200., 800., 0.), INK, 255);
    let field = rounded(LEFT, TOP, RIGHT - LEFT, FLOOR - TOP, 0.);
    let (sky, sun, grid) = [
        (0x67357b, 0xff627f, 0xc26aff),
        (0x124e72, 0x3cd6d9, 0x58f7ed),
        (0x77315b, 0xff9c5a, 0xff687d),
        (0x343d85, 0xab86ff, 0x62afff),
    ][court % 4];
    c.gradient(
        &field,
        TOP,
        FLOOR,
        &[
            (0., 0x121633),
            (0.4, 0x201b4b),
            (0.68, sky),
            (0.69, 0x271b47),
            (1., 0x0b1028),
        ],
    );
    let mut rng = fastrand::Rng::with_seed(83 + court as u64);
    for _ in 0..240 {
        let x = rng.f32() * (RIGHT - LEFT - 16.) + LEFT + 8.;
        let y = TOP + 8. + rng.f32() * 427.;
        c.dot(x, y, 0.45 + rng.f32() * 0.95, WHITE, rng.u8(45..178));
    }
    for (x, y) in [
        (98., 358.),
        (710., 378.),
        (851., 108.),
        (224., 414.),
        (604., 328.),
        (365., 369.),
    ] {
        c.star(x, y, 4., 0xb89cd9);
    }
    let sx = MID + [0., -96., 76., 0.][court % 4];
    for r in (95..231).step_by(9) {
        c.dot(sx, 470., r as f32, sun, 4);
    }
    // The sunset is cut into increasingly narrow horizontal bands.
    for y in -91..66 {
        if y > -25 && (y + 25) % 13 < (y + 45) / 15 {
            continue;
        }
        let dx = (92_f32.powi(2) - (y * y) as f32).sqrt();
        let v = 466. + y as f32;
        c.line(&[(sx - dx, v), (sx + dx, v)], 1.3, sun, 184);
        if y < 0 {
            c.line(&[(sx - dx, v), (sx + dx, v)], 1.3, 0xffdb85, (-y * 2) as u8);
        }
    }
    for layer in 0..2 {
        let color = [0x342454, 0x171833][layer];
        let mut last = (LEFT, 411. + layer as f32 * 45.);
        for i in 1..=24 {
            let x = LEFT + i as f32 * 36.;
            let slope = ((x - sx) / 480.).abs().min(1.);
            let y = 526. - (rng.f32() * 80. + 80. - layer as f32 * 56.) * slope;
            let next = (x, y);
            c.poly(&[last, next, (x, 532.), (last.0, 532.)], color);
            c.line(&[last, next], 1.35, grid, 144);
            c.line(&[last, (x, 530.)], 0.9, grid, 62);
            last = next;
        }
    }
    c.line(&[(LEFT, 532.), (RIGHT, 532.)], 2., grid, 200);
    for i in -18..=18 {
        let dx = i as f32 * 24.;
        let k = (432. / dx.abs()).min(5.);
        c.line(
            &[(MID + dx, 532.), (MID + dx * k, 532. + (k - 1.) * 55.)],
            1.4,
            grid,
            74,
        );
    }
    for dy in [5., 12., 22., 36., 56., 83., 120., 168., 220.] {
        c.line(&[(LEFT, 532. + dy), (RIGHT, 532. + dy)], 1.4, grid, 74);
    }
    let rim = rounded(
        LEFT - 6.,
        TOP - 6.,
        RIGHT - LEFT + 12.,
        FLOOR - TOP + 12.,
        9.,
    );
    c.stroke(&rim, 12., 0x293662, 255);
    c.stroke(&rim, 2., 0x8093d0, 220);
    for (x, color) in [(LEFT - 6., ICE), (RIGHT + 6., PINK)] {
        for y in [70., 286., 502.] {
            c.line(&[(x, y), (x, y + 167.)], 6., color, 94);
            c.line(&[(x, y), (x, y + 167.)], 2., color, 255);
        }
    }
    c.fill(&rounded(936., 32., 238., 734., 21.), 0x151d3a, 255);
    c.stroke(&rounded(936., 32., 238., 734., 21.), 1.5, 0x334878, 255);
    c.img
}

fn model(s: &mut Scene, p: Vec2, z: f32) -> Model<'_> {
    Model {
        scene: s,
        origin: p.extend(z),
        matrix: Mat3::IDENTITY,
    }
}

fn brick(s: &mut Scene, b: &Brick, scale: f32) {
    let color = COLORS[b.color];
    let mut m = model(s, b.pos, 0.);
    m.matrix = Mat3::from_diagonal(Vec3::splat(scale)) * Mat3::from_rotation_x(-0.22);
    m.body([0., 2., -5.], [66., 26., 9.], 4., 0x171633);
    m.body([0., -1., 0.], [66., 26., 10.], 5., color);
    m.body([0., -10., 5.], [49., 1.3, 1.], 0., WHITE);
    // Slanted glints on the facets.
    for (x, w) in [(-20., 5.), (-13., 2.)] {
        let quad = [(x, -9.), (x + w, -9.), (x + w - 7., 6.), (x - 7., 6.)]
            .map(|(u, v)| m.origin + m.matrix * vec3(u, v, 5.1));
        for i in 2..4 {
            m.scene
                .triangle([quad[0], quad[i - 1], quad[i]], tint(color, 0.88, 0.22));
        }
    }
    if b.armored {
        for x in [-22., 22.] {
            m.body([x, -1., 6.], [10., 25., 3.], 2., 0x68789a);
            m.body([x, -1., 8.], [5., 20., 2.], 1., 0xe9f0ff);
        }
    }
    if let Some(power) = b.power {
        m.matrix *= Mat3::from_rotation_z(std::f32::consts::FRAC_PI_4);
        for (z, len, col) in [
            (7., 15., INK),
            (9., 10., power_color(power)),
            (11., 4., WHITE),
        ] {
            m.body([-2., -2., z], [len, len, 2.], 0., col);
        }
    }
}
fn paddle(s: &mut Scene, x: f32, y: f32, width: f32) {
    let mut m = model(s, vec2(x, y + 11.), 35.);
    m.matrix = Mat3::from_rotation_x(-0.25);
    m.body([0., 0., 0.], [width, 23., 11.], 7., 0x5373ba);
    m.body([0., -3., 6.], [width - 14., 15., 5.], 5., WHITE);
    m.body([0., 0., 9.], [width - 45., 8., 3.], 3., 0x162451);
    m.body([0., 0., 11.], [width - 54., 3., 2.], 1., ICE);
    for sign in [-1., 1.] {
        let x = sign * (width * 0.5 - 11.);
        m.body([x, 0., 7.], [20., 24., 10.], 5., PINK);
        m.body([x, 0., 13.], [8., 11., 2.], 2., 0xffc1e3);
    }
}
fn orb(s: &mut Scene, p: Vec2) {
    let mut m = model(s, p, 67.);
    m.drum([0.; 3], R + 1., 1., Vec3::Z, INK);
    // Build the visible hemisphere from the rim toward the camera.
    let mut ring = [Vec3::ZERO; 20];
    for j in 0..=5 {
        let (z, r) = (j as f32 * std::f32::consts::FRAC_PI_2 / 5.).sin_cos();
        let next = std::array::from_fn(|i| {
            let v = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 20.);
            m.origin + (v * r).extend(z) * R + Vec3::Z
        });
        if j > 0 {
            for i in 0..20 {
                let k = (i + 1) % 20;
                m.face(&[ring[i], ring[k], next[k], next[i]], 0xc1faff);
            }
        }
        ring = next;
    }
    m.drum([-3., -4., 11.], 2.4, 1., Vec3::Z, 0xffffff);
}
fn capsule(s: &mut Scene, p: Vec2, k: Power) {
    let mut m = model(s, p, 38.);
    m.body([0., 0., 0.], [42., 24., 4.], 9., INK);
    m.body([0., 0., 3.], [38., 20., 4.], 8., power_color(k));
    match k {
        Power::Split => {
            for (x, y) in [(0., -4.), (-6., 3.), (6., 3.)] {
                m.drum([x, y, 6.], 3., 1., Vec3::Z, INK);
            }
        }
        Power::Wide => {
            m.body([0., 0., 6.], [20., 3., 1.], 0., INK);
            for x in [-10., 10.] {
                m.body([x, 0., 6.], [3., 10., 1.], 0., INK);
            }
        }
        Power::Shield => {
            for y in [-3., 3.] {
                m.body([0., y, 6.], [19., 3., 1.], 0., INK);
            }
        }
    }
}
pub fn field(s: &mut Scene, g: &Game) {
    for b in &g.bricks {
        brick(s, b, 1.);
    }
    for b in &g.bursts {
        let t = b.age / 0.36;
        for i in 0..10 {
            let v = Vec2::from_angle(i as f32 * 2.4);
            let p = b.pos + v * (10. + t * (50. + (i % 3) as f32 * 18.)) + vec2(0., t * t * 44.);
            let mut m = model(s, p, 17.);
            m.matrix = Mat3::from_rotation_z(i as f32 + 7. * t);
            m.body(
                [0.; 3],
                [9. * (1. - t), 5. * (1. - t), 3.],
                0.,
                COLORS[b.color],
            );
        }
    }
    for &(p, k) in &g.drops {
        capsule(s, p, k);
    }
    if g.shield {
        model(s, vec2(MID, FLOOR - 2.), 10.).body(
            [0.; 3],
            [RIGHT - LEFT, 5., 2.],
            1.,
            power_color(Power::Shield),
        );
    }
    paddle(s, g.x, BAT, g.width());
    if g.phase == Phase::Ready {
        let origin = g.origin();
        for i in 1..=6 {
            let p = origin + g.aim() * (i as f32 * 16.);
            model(s, p, 34.).drum([0.; 3], 3.5 - i as f32 * 0.35, 1., Vec3::Z, ICE);
        }
        orb(s, origin);
    }
    if let Some(miss) = g.miss {
        let ball = miss.cause;
        let t = miss.progress;
        // Follow the original trajectory in slow motion through the bottom
        // gutter, leaving the paddle and the last stretch of trail in place.
        let p = ball.pos + ball.dir * (50. * t) + vec2(0., 45. * t * t);
        let mut prev = ball.pos;
        for (i, &q) in ball.trail.iter().enumerate() {
            let f = 1. - i as f32 / ball.trail.len() as f32;
            streak(s, prev, q, 4. + 8. * f, 55., color(PINK, 0.32 + f * 0.64));
            prev = q;
        }
        streak(s, ball.pos, p, 10., 56., color(ICE, 1. - t));
        orb(s, p);
        crate::impact::highlight(s, ball.pos, 19., PINK, t);
    }
    for ball in &g.balls {
        for (i, p) in ball.trail.iter().enumerate().rev() {
            let r = 1. - i as f32 / 12.;
            model(s, *p, 50. + r * 8.).drum(
                [0.; 3],
                8.5 * r,
                1.,
                Vec3::Z,
                if i < 5 { ICE } else { 0x648cff },
            );
        }
        orb(s, ball.pos);
    }
}

pub fn attract(s: &mut Scene, x: f32, t: f32) {
    for row in 0..3 {
        for col in 0..4 {
            if row == 2 && col == 2 {
                continue;
            }
            let pos = vec2(x + (col as f32 - 1.5) * 34., 323. + row as f32 * 17.);
            brick(
                s,
                &Brick {
                    pos,
                    color: row * 2,
                    armored: false,
                    power: None,
                },
                0.48,
            );
        }
    }
    let phase = t * 2.4;
    paddle(s, x + 21. * phase.cos(), 427., 88.);
    orb(
        s,
        vec2(x + 27. * phase.cos(), 414. - phase.sin().abs() * 47.),
    );
}
