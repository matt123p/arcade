use super::{
    game::*,
    levels::{Power, Prize, Trap, stage_index, stage_level},
};
use crate::{
    canvas::*,
    launcher::{GOLD, PAPER},
    model::{Model, color, streak},
    render::Scene,
};
use glam::{Mat3, Vec2, Vec3, vec2};
use tiny_skia::Pixmap;

const PINE: u32 = 0x123a40;
const EYE: u32 = 0x322139;
const FUR: u32 = 0xfff5d9;
const ROSE: u32 = 0xff85a1;
const LEAF: u32 = 0x9ddd5c;

fn cloud(c: &mut Canvas, x: f32, y: f32, k: f32) {
    for (dx, dy, r) in [
        (-38., 0., 18.),
        (-15., -10., 27.),
        (16., -4., 22.),
        (37., 3., 14.),
    ] {
        c.dot(x + dx * k, y + dy * k, r * k, 0xfff5d9, 255);
    }
}
fn bridge(c: &mut Canvas, x: f32, y: f32, w: f32) {
    c.fill(&rounded(x, y, w, 27., 7.), 0x60373a, 255);
    c.fill(&rounded(x, y + 4., w, 16., 4.), 0xba6442, 255);
    for i in 0..(w / 40.) as usize {
        let a = x + 9. + 40. * i as f32;
        c.line(&[(a, y + 4.), (a - 4., y + 20.)], 2., 0x773737, 170);
        c.dot(a + 12., y + 14., 2., 0x643337, 255);
        c.line(
            &[(a + 19., y + 12.), (a + 29., y + 12.)],
            1.5,
            0xef9963,
            200,
        );
    }
    c.fill(&rounded(x - 2., y - 3., w + 4., 12., 6.), 0x318051, 255);
    c.fill(&rounded(x - 2., y - 4., w + 4., 8., 4.), LEAF, 255);
    c.line(&[(x + 3., y - 3.), (x + w - 3., y - 3.)], 2., 0xf2ed88, 255);
}
fn ladder(c: &mut Canvas, x: f32, y: f32, end: f32) {
    for d in [-1., 1.] {
        let path = &[(x + d * 16., y + 2.), (x + d * 16., end)];
        c.line(path, 8., 0x633241, 255);
        c.line(path, 4., 0xe9a354, 255);
    }
    let n = ((end - y) / 17.).round() as usize;
    for i in 1..n {
        let v = y + (end - y) * i as f32 / n as f32;
        let path = &[(x - 19., v), (x + 19., v)];
        c.line(path, 8., 0x64403c, 255);
        c.line(path, 4.5, 0xffdf89, 255);
    }
}

pub(crate) const PALETTES: [(u32, u32, u32, u32); 8] = [
    (0x54bfc8, 0xfff1b3, 0x83bbac, 0x47968a),
    (0xc45082, 0xffca73, 0xc56a65, 0x9f5361),
    (0x268fc9, 0xadf8e5, 0x57adb7, 0x33758b),
    (0x191a54, 0x7270bf, 0x545793, 0x373665),
    (0xe57844, 0xffde85, 0xcb7259, 0x8c4c54),
    (0x4263a5, 0xcceffc, 0x82accc, 0x487498),
    (0x10234a, 0x228982, 0x216076, 0x194557),
    (0x793586, 0xff9490, 0x9f5b86, 0x654478),
];

pub fn landscape(stage: u32) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    let level = stage_level(stage);
    let index = stage_index(stage);
    let (sky, light, far, near) = PALETTES[index];
    let night = matches!(index, 3 | 6);
    let mut rng = fastrand::Rng::with_seed(3742 + index as u64);
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        76.,
        660.,
        &[(0., sky), (0.54, light), (1., near)],
    );
    let sun_x = [861., 332., 601., 394., 886., 720., 800., 520.][index];
    c.dot(sun_x, 188., 93., 0xffedae, 69);
    c.dot(
        sun_x,
        188.,
        72.,
        if night { 0xe4f9ff } else { 0xfff1ad },
        255,
    );
    if night {
        c.dot(sun_x + 26., 166., 60., sky, 255);
        for _ in 0..86 {
            c.star(
                rng.f32() * 1200.,
                90. + rng.f32() * 308.,
                rng.f32() * 3. + 1.,
                PAPER,
            );
        }
    }
    for (x, y, k) in [
        (84., 145., 1.4),
        (520., 187., 1.1),
        (966., 246., 1.65),
        (305., 272., 1.7),
        (1187., 119., 1.4),
    ] {
        if !night {
            cloud(&mut c, x, y, k);
        }
    }
    for (x, y, w) in [
        (118., 192., 280.),
        (422., 325., 294.),
        (739., 237., 385.),
        (1116., 200., 350.),
    ] {
        let y = y + rng.f32() * 100. - 40.;
        c.poly(
            &[
                (x - w, y + w),
                (x, y),
                (x + w, y + w),
                (x + w, 800.),
                (x - w, 800.),
            ],
            far,
        );
        c.poly(
            &[
                (x, y),
                (x + w, y + w),
                (x + 40., y + w),
                (x + 68., y + 143.),
            ],
            near,
        );
        c.poly(
            &[
                (x - 67., y + 67.),
                (x, y),
                (x + 67., y + 67.),
                (x + 32., y + 58.),
                (x + 11., y + 81.),
                (x - 16., y + 53.),
            ],
            0xe0ecce,
        );
    }
    if index == 2 {
        for x in [193., 712., 990.] {
            c.fill(&rounded(x, 352., 86., 400., 4.), 0x8ae8ff, 200);
            for i in 0..8 {
                c.line(
                    &[
                        (x + 5. + i as f32 * 10., 355.),
                        (x + 5. + i as f32 * 10., 750.),
                    ],
                    3.,
                    PAPER,
                    92,
                );
            }
        }
    }
    let (pine, shade) = match index {
        1 | 4 => (0x97493c, 0x602f3a),
        5 => (0x6296bd, 0x355682),
        3 | 6 => (0x202d58, 0x0e193b),
        _ => (0x27665e, 0x194950),
    };
    for (y, col) in [(588., near), (690., pine), (810., shade)] {
        for i in 0..27 {
            c.tree(i as f32 * 47., y, 120. + rng.f32() * 140., 116., col);
        }
    }
    for d in [-1., 1.] {
        let t = c.t;
        if d < 0. {
            c.t = t.pre_translate(1200., 0.).pre_scale(-1., 1.);
        }
        c.poly(&[(0., 30.), (32., 30.), (61., 795.), (0., 795.)], 0x553a3b);
        for i in 0..15 {
            let y = 115. + i as f32 * 48.;
            c.dot(5., y, 43. + rng.f32() * 30., shade, 255);
            c.dot(0., y - 15., 32. + rng.f32() * 27., pine, 255);
        }
        c.t = t;
    }
    for (deck, &row) in level.rows.iter().enumerate() {
        let split = row.gap.unwrap_or((row.right, row.right));
        for (a, b) in [(row.left, split.0), (split.1, row.right)] {
            if a >= b {
                continue;
            }
            let t = c.t;
            c.t = t
                .pre_translate(a, row.height(a))
                .pre_rotate(row.slope.atan().to_degrees());
            bridge(&mut c, 0., 0., b - a);
            if index == 5 {
                c.fill(&rounded(-2., -5., b - a + 4., 9., 4.), 0xe3faff, 255);
            }
            for i in 0..((b - a) / 80.) as usize {
                let x = 18. + rng.f32() * (b - a - 36.);
                c.line(
                    &[(x, -4.), (x - 4., -12.), (x + 2., -7.), (x + 5., -16.)],
                    2.5,
                    0x58913b,
                    255,
                );
                if i % 2 == 0 {
                    c.dot(
                        x + 5.,
                        -16.,
                        5.,
                        if i % 4 == 0 { 0xff8b71 } else { PAPER },
                        255,
                    );
                    c.dot(x + 5., -16., 2., GOLD, 255);
                }
            }
            c.t = t;
        }
        if let Some((a, b)) = row.gap {
            for x in [a - 12., b + 12.] {
                let y = row.height(x);
                c.line(&[(x - 6., y + 3.), (x + 6., y + 3.)], 6., GOLD, 255);
                c.line(&[(x - 6., y + 11.), (x + 6., y + 11.)], 5., 0xf68f53, 255);
            }
        }
        for &x in row.ladders {
            ladder(
                &mut c,
                x,
                level.rows[deck + 1].height(x) + 5.,
                row.height(x) - 4.,
            );
        }
    }
    let roof = level.rows[level.top()];
    let side = if level.goal < level.squirrel() {
        1.
    } else {
        -1.
    };
    let pole = level.goal - side * 43.;
    let y = roof.height(pole);
    c.line(&[(pole, y), (pole, y - 78.)], 5., PINE, 255);
    c.poly(
        &[
            (pole, y - 78.),
            (pole + side * 61., y - 63.),
            (pole, y - 48.),
        ],
        0xf34955,
    );
    c.star(pole + side * 17., y - 63., 9., PAPER);
    c.img
}

fn rabbit(s: &mut Scene, p: Vec2, k: f32, face: f32, step: f32, air: bool) {
    let mut m = Model {
        scene: s,
        origin: p.extend(177.),
        matrix: Mat3::from_rotation_y(face * 0.28) * Mat3::from_rotation_x(-0.11) * k,
    };
    m.body([-14. * face, -13., -4.], [13., 13., 12.], 6., FUR);
    m.body([0., -17., 0.], [27., 26., 19.], 10., FUR);
    m.body([0., -25., 0.], [33., 8., 23.], 3., 0x137bcf);
    m.body(
        [-18. * face, -20. + step * 3., -6.],
        [17., 9., 6.],
        3.,
        0x269fee,
    );
    m.body([0., -39., 0.], [36., 29., 26.], 12., FUR);
    for d in [-1., 1.] {
        let ear = if air { 5. * d } else { step * d * 2. };
        m.body([d * 9., -60. + ear, -2.], [11., 27., 10.], 5., FUR);
        m.body([d * 9., -60. + ear, 3.], [5., 19., 3.], 2., ROSE);
        m.body([d * 8., -40., 13.], [5., 7., 4.], 2., EYE);
        m.body([d * 8. - 0.6, -41., 15.], [2., 2., 1.], 0.7, PAPER);
        m.body([d * 12., -35., 12.], [6., 3., 2.], 1., ROSE);
        m.body([d * 14., -16. + d * step * 4., 6.], [8., 13., 11.], 4., FUR);
        m.body(
            [d * 8., -5. - (d * step * 6.).max(0.), 5.],
            [14., 10., 17.],
            5.,
            FUR,
        );
    }
    m.body([0., -36., 14.], [5., 4., 4.], 2., 0xfd7370);
}
fn squirrel(s: &mut Scene, p: Vec2, g: &Game, dir: f32) {
    let t = g.time;
    let ease = |v: f32| {
        let u = v.clamp(0., 1.);
        u * u * (3. - 2. * u)
    };
    let lift = ease((0.8 - g.next_nut) / 0.58);
    let swing = ease((0.22 - g.next_nut) / 0.22);
    let follow = 1. - ease(g.since_throw / 0.38);
    let lean = dir * (-0.10 * lift + 0.22 * swing + 0.12 * follow);

    let mut m = Model {
        scene: s,
        origin: p.extend(137.),
        matrix: Mat3::from_rotation_y(dir * 0.32),
    };
    let fur = 0xda6534;
    let tip = (t * 4.).sin() * 5.;
    m.body([-dir * 32., -35., -12.], [39., 65., 35.], 17., 0xb74536);
    m.body([-dir * (38. + tip), -57., -6.], [36., 34., 37.], 15., fur);
    m.matrix = Mat3::from_rotation_z(lean) * m.matrix;
    m.body([0., -24., 0.], [41., 48., 32.], 18., fur);
    m.body([0., -19., 15.], [25., 30., 9.], 11., 0xffcc88);
    m.body([0., -56., 0.], [58., 42., 38.], 17., fur);
    for d in [-1., 1.] {
        m.body([d * 20., -76., 0.], [14., 20., 14.], 6., 0xb74536);
        m.body([d * 14., -58., 19.], [7., 10., 5.], 3., EYE);
        m.body([d * 14., -60., 22.], [3., 3., 2.], 1., PAPER);
        m.body([d * 9., -47., 18.], [20., 16., 9.], 7., 0xffcf85);
        m.body([d * 15., -6., 5.], [23., 12., 26.], 5., 0xb74536);
        if d != dir {
            m.body([d * 22., -28. + tip, 11.], [15., 19., 17.], 7., fur);
        }
    }
    m.body([0., -50., 23.], [9., 6., 6.], 3., EYE);
    m.body([0., -40., 21.], [8., 9., 5.], 2., PAPER);

    // The paw carries the next actual acorn up and forward. End the
    // swing at the simulation's release point, then let the arm settle.
    let nut = Acorn::thrown(g.level, g.next_golden());
    let ready = p + vec2(dir * 34., -17.);
    let high = p + vec2(dir * 42., -62.);
    let held = ready.lerp(high, lift).lerp(nut.pos, swing);
    let cradle = vec2(-dir * 9., 10.);
    let rest = p + vec2(dir * 23., -25. + tip);
    let reach = ease((0.88 - g.next_nut) / 0.19);
    let paw = rest
        .lerp(held + cradle, reach)
        .lerp(nut.pos + cradle, follow);
    let shoulder = p + vec2(dir * 17., -27.);
    let arm = paw - shoulder;
    m.origin = ((paw + shoulder) * 0.5).extend(149.);
    m.matrix = Mat3::from_rotation_z(arm.to_angle());
    m.body([0.; 3], [arm.length() + 10., 13., 14.], 6., 0xba4928);
    m.origin = paw.extend(156.);
    m.body([0.; 3], [17., 17., 16.], 7., fur);
    if reach > 0. {
        draw_nut(s, held, reach, -dir * 0.78 * (lift - swing), nut.golden);
    }
}
fn chick(s: &mut Scene, p: Vec2, t: f32, joy: f32) {
    let mut m = Model {
        scene: s,
        origin: p.extend(if joy > 0. { 220. } else { 128. }),
        matrix: Mat3::from_rotation_y(0.18),
    };
    m.body([0., -19., 0.], [36., 34., 30.], 15., 0xffcc30);
    m.body([0., -37., 0.], [5., 10., 6.], 2., 0xff9929);
    for d in [-1., 1.] {
        m.body([d * 9., -22., 15.], [4., 6., 3.], 2., EYE);
        m.body(
            [
                d * (18. + 5. * joy),
                -15. - 12. * joy + 5. * (t * (8. + 20. * joy)).sin(),
                1.,
            ],
            [13., 14., 11.],
            5.,
            0xffad11,
        );
        m.body([d * 8., -3., 4.], [10., 6., 11.], 3., 0xfa8322);
    }
    m.body([0., -16., 16.], [10., 6., 5.], 2., 0xf7771e);
}
fn draw_nut(s: &mut Scene, p: Vec2, k: f32, a: f32, golden: bool) {
    let mut m = Model {
        scene: s,
        origin: p.extend(160.),
        matrix: Mat3::from_rotation_z(a) * Mat3::from_rotation_y(0.24) * k,
    };
    m.body(
        [0., 4., 0.],
        [30., 29., 28.],
        13.,
        if golden { 0xffbd23 } else { 0xb84d22 },
    );
    m.body([-6., 4., 14.], [5., 11., 3.], 2., 0xffb74e);
    m.body(
        [0., -8., 0.],
        [37., 14., 36.],
        6.,
        if golden { 0x8c3a12 } else { 0x582339 },
    );
    m.body([-2., -17., -1.], [6., 12., 6.], 2., 0x6c392b);
    for i in [-1., 0., 1.] {
        m.body([i * 8., -8., 18.], [4., 4., 2.], 1., 0xda8a39);
    }
}
fn prize(s: &mut Scene, p: Vec2, t: f32, kind: Prize, pop: f32) {
    let mut m = Model {
        scene: s,
        origin: p.extend(if pop > 0. { 238. } else { 113. }),
        matrix: Mat3::from_rotation_z(pop * std::f32::consts::TAU)
            * Mat3::from_rotation_y((t * 3.).sin() * 0.4)
            * (1. + pop * 2.)
            * (1. - pop * pop),
    };
    let base = m.matrix;
    match kind {
        Prize::Apple | Prize::Peach => {
            let col = if matches!(kind, Prize::Apple) {
                0xec2243
            } else {
                0xff8641
            };
            for d in [-1., 1.] {
                m.body([5. * d, 2., 0.], [19., 25., 20.], 8., col);
            }
            m.body([-7., -3., 10.], [4., 6., 2.], 2., FUR);
            m.body([0., -13., 0.], [4., 9., 4.], 1., 0x723818);
            m.matrix = base * Mat3::from_rotation_z(-0.5);
            m.body([12., -10., 1.], [14., 8., 6.], 4., LEAF);
        }
        Prize::Blueberry => {
            for (x, y, z) in [(-7., -5., 0.), (7., -5., 0.), (0., 7., 6.)] {
                m.drum([x, y, z], 9., 10., Vec3::Z, 0x5254e8);
                m.drum([x - 2., y - 3., z + 6.], 2.4, 2., Vec3::Z, 0xbdedff);
            }
            m.body([-5., -15., 0.], [17., 7., 5.], 3., LEAF);
        }
        Prize::Star => {
            for i in 0..5 {
                m.matrix = base * Mat3::from_rotation_z(i as f32 * std::f32::consts::TAU / 5.);
                m.body([0., -8., 0.], [10., 20., 8.], 4., GOLD);
            }
            m.drum([0., 0., 5.], 6., 2., Vec3::Z, FUR);
        }
        Prize::Flower | Prize::Snowflake => {
            for i in 0..6 {
                m.matrix = base * Mat3::from_rotation_z(i as f32 * std::f32::consts::TAU / 6.);
                if matches!(kind, Prize::Snowflake) {
                    m.body([0., -9., 0.], [4., 19., 5.], 2., 0x5deaff);
                    m.body([0., -12., 1.], [11., 4., 5.], 2., PAPER);
                } else {
                    m.body([0., -10., 0.], [11., 16., 7.], 5., ROSE);
                }
            }
            m.drum([0., 0., 5.], 6., 3., Vec3::Z, GOLD);
        }
        Prize::Gem => {
            m.matrix = base * Mat3::from_rotation_z(0.785);
            m.body([0.; 3], [24., 24., 15.], 3., 0xff7300);
            m.body([0., 0., 8.], [15., 15., 4.], 1., GOLD);
            m.body([-5., 0., 11.], [3., 10., 2.], 1., PAPER);
        }
        Prize::Carrot => {
            m.matrix = base * Mat3::from_rotation_z(0.54);
            for i in 0..4 {
                let w = 18. - 4. * i as f32;
                m.body([0., i as f32 * 6. - 8., 0.], [w, 8., w], 3., 0xff7717);
            }
            for d in [-1., 1.] {
                m.body([d * 4., -17., 0.], [6., 13., 6.], 3., 0x4aab2e);
            }
        }
    }
}
fn mushroom(s: &mut Scene, p: Vec2, t: f32) {
    let mut m = Model {
        scene: s,
        origin: p.extend(90.),
        matrix: Mat3::IDENTITY,
    };
    let y = -13. - (t * 5.).sin() * 2.;
    m.body([0., -7., 0.], [22., 16., 19.], 5., FUR);
    m.body([0., y, 0.], [58., 14., 26.], 6., 0x9f2243);
    m.body([0., y - 5., 0.], [50., 16., 28.], 6., 0xff3565);
    for dx in [-16., 0., 16.] {
        m.drum([dx, y - 5., 15.], 4.2, 2., Vec3::Z, FUR);
    }
    for d in [-1., 1.] {
        m.matrix = Mat3::from_rotation_z(d * 0.72);
        m.origin = (p + vec2(d * 6., y - 30.)).extend(94.);
        m.body([0.; 3], [20., 6., 4.], 2., 0xffda54);
    }
}
// A cartwheeling sparkle burst marks each of the last three seconds.
fn countdown(s: &mut Scene, g: &Game) -> f32 {
    if g.boost <= 0. || g.boost > 3. || g.clear > 0. {
        return 0.;
    }
    let digit = g.boost.ceil() as usize;
    let u = digit as f32 - g.boost;
    let bounce = (1. - (u * 2.5 - 1.).powi(2)).max(0.);
    let wobble = (u * std::f32::consts::TAU * 2.).sin() * (1. - u);
    let pos = g.hero + vec2(53. * g.facing, -60. - bounce * 10.);
    let mut m = Model {
        scene: s,
        origin: pos.extend(260.),
        matrix: Mat3::from_rotation_z(wobble * 0.24) * (1. + bounce * 0.16),
    };
    let base = m.matrix;
    let col = if digit == 1 { 0xff4065 } else { GOLD };
    for i in 0..5 {
        m.matrix = base * Mat3::from_rotation_z(i as f32 * std::f32::consts::TAU / 5.);
        m.body([0., -12., 0.], [17., 24., 6.], 6., EYE);
        m.body([0., -12., 3.], [13., 20., 5.], 5., col);
        if u < 0.6 {
            m.matrix *= Mat3::from_rotation_z(u * 1.5);
            let size = 5. * (1. - u / 0.6);
            m.body([0., -23. - u * 28., 1.], [size, size * 1.6, 3.], 1., col);
        }
    }
    m.matrix = base;
    m.drum([0., 0., 6.], 15., 3., Vec3::Z, col);
    m.drum([0., 0., 8.], 12., 2., Vec3::Z, EYE);
    // Rounded strokes keep the numerals legible against the scenery.
    if digit == 1 {
        m.body([0., 0., 11.], [4., 16., 3.], 1., PAPER);
        m.body([-2., -5., 11.], [6., 4., 3.], 1., PAPER);
    } else {
        for y in [-7., 0., 7.] {
            m.body([0., y, 11.], [11., 3., 3.], 1., PAPER);
        }
        m.body([4., -3.5, 11.], [3., 8., 3.], 1., PAPER);
        m.body(
            [if digit == 2 { -4. } else { 4. }, 3.5, 11.],
            [3., 8., 3.],
            1.,
            PAPER,
        );
    }
    wobble
}

fn extras(s: &mut Scene, g: &Game) {
    let t = g.time;
    if let Some(Trap::Pipe(i, x)) = g.level.trap {
        let mut m = Model {
            scene: s,
            origin: vec2(x, g.level.rows[i].height(x)).extend(145.),
            matrix: Mat3::IDENTITY,
        };
        m.body([0., 11., 0.], [44., 28., 16.], 4., 0x8e214f);
        m.body([0., 0., 6.], [56., 15., 14.], 4., 0xf32e57);
        m.body([0., -3., 14.], [44., 8., 4.], 3., EYE);
        for d in [-1., 1.] {
            m.origin.y = g.level.rows[i].height(x) + 16.;
            m.matrix = Mat3::from_rotation_z(-d * 0.65);
            m.body([d * 4., 0., 10.], [13., 4., 3.], 1., GOLD);
        }
    }
    if let Some((p, dir)) = g.beetle() {
        let mut m = Model {
            scene: s,
            origin: p.extend(142.),
            matrix: Mat3::IDENTITY,
        };
        for d in [-1., 1.] {
            m.body(
                [d * 10., 10. + d * (g.elapsed * 42.).sin() * 2., 1.],
                [11., 7., 8.],
                3.,
                EYE,
            );
            m.body([d * 9., -14., 0.], [5., 12., 5.], 2., FUR);
        }
        m.body([0.; 3], [39., 26., 20.], 11., 0xcd1645);
        m.body([dir * 8., 1., 10.], [25., 15., 6.], 6., EYE);
        for d in [-1., 1.] {
            m.matrix = Mat3::from_rotation_z(-d * 0.4);
            m.body(
                [dir * 7. + d * 5., d * dir * 3., 14.],
                [8., 5., 3.],
                2.,
                GOLD,
            );
        }
    }
    for &(p, v, golden) in &g.ricochets {
        draw_nut(s, p, 1. - v.y.max(0.) / 385., v.y * 0.02, golden);
    }
    let wobble = countdown(s, g);
    let active = g.boost > 0.;
    if !active && g.pickup.is_none() {
        return;
    }
    let center = g.hero - vec2(0., 37.);
    let p = g
        .pickup
        .map_or(center, |p| p + vec2(0., (t * 5.).sin() * 4.));
    let mut m = Model {
        scene: s,
        origin: p.extend(208.),
        matrix: Mat3::IDENTITY,
    };
    if active {
        let w = 42. * g.boost / BOOST_TIME;
        m.body([0., 45., 0.], [44., 6., 3.], 2., EYE);
        m.body(
            [(w - 42.) / 2., 45., 3.],
            [w, 4., 2.],
            1.,
            if g.boost <= 3. { ROSE } else { LEAF },
        );
    } else {
        m.drum([0., 0., -8.], 25., 3., Vec3::Z, GOLD);
        m.drum([0., 0., -5.], 22., 3., Vec3::Z, 0x173351);
    }
    let accent = [
        0x00d2bb, 0xffa232, 0xff3565, 0x976aff, 0xff8132, 0x39bfff, 0xff3075, 0x2fcb88,
    ][stage_index(g.stage)];
    match g.level.boost.0 {
        Power::Umbrella => {
            if active {
                m.matrix = Mat3::from_rotation_z(g.shield.x.atan2(-g.shield.y) + wobble * 0.24);
                m.origin = (center + g.shield * 35.).extend(152.);
            } else {
                m.matrix *= 0.56;
            }
            m.body([0., 7., 0.], [5., 47., 5.], 2., FUR);
            // Sew adjoining panels into a single domed canopy.
            let rim = |x: f32| -4. + x * x * 0.004;
            let top = |x: f32| -26. + x * x * 0.018;
            for i in -2..=2 {
                let x = i as f32 * 14.;
                let panel = if i % 2 == 0 { accent } else { FUR };
                let points = [
                    (x - 7., top(x - 7.)),
                    (x, top(x)),
                    (x + 7., top(x + 7.)),
                    (x + 7., rim(x + 7.)),
                    (x, rim(x) + 3.),
                    (x - 7., rim(x - 7.)),
                ];
                m.face(
                    &points.map(|(u, v)| m.origin + m.matrix * Vec3::new(u, v, 5.)),
                    panel,
                );
            }
            m.body([0., -27., 0.], [5., 6., 5.], 2., GOLD);
        }
        Power::Snack if active => {
            for i in 0..3 {
                let x = 24. + (t * 80. + i as f32 * 11.) % 33.;
                m.body(
                    [-g.facing * x, 8. + i as f32 * 8. + wobble * 7., 0.],
                    [16., 3., 3.],
                    1.,
                    GOLD,
                );
            }
        }
        Power::Snack => {
            m.drum([0.; 3], 16., 7., Vec3::Z, accent);
            for (x, y) in [(-7., -5.), (5., -9.), (1., 0.), (9., 5.), (-6., 8.)] {
                m.drum([x, y, 5.], 2.7, 2., Vec3::Z, 0x752f20);
            }
        }
        Power::Balloon => {
            if active {
                m.origin = (center + vec2(-g.facing * 23., -21.)).extend(155.);
                m.matrix = Mat3::from_rotation_z((t * 6.).sin() * 0.16 + wobble * 0.45);
                m.body([0., 11., 0.], [2., 49., 3.], 1., FUR);
            } else {
                m.matrix *= 0.72;
            }
            let y = if active { -27. } else { -4. };
            m.body([0., y, 0.], [35., 42., 28.], 16., accent);
            m.body([-7., y - 7., 14.], [6., 10., 4.], 3., FUR);
            m.body([0., y + 22., 0.], [9., 6., 6.], 2., ROSE);
        }
    }
}
pub fn field(s: &mut Scene, g: &Game) {
    let t = g.time;
    let level = g.level;
    let roof = level.rows[level.top()];
    let x = level.squirrel();
    squirrel(s, vec2(x, roof.height(x) - 3.), g, roof.direction());
    let joy = if g.clear > 0. { 1. } else { 0. };
    let u = ((1.65 - g.clear) / 0.55).fract();
    let lift = if g.clear > 0. {
        4. * u * (1. - u) * 44.
    } else {
        (t * 3.).sin().abs() * 5.
    };
    let chick_pos = vec2(level.goal, roof.height(level.goal) - 4. - lift);
    chick(s, chick_pos, t, joy);
    if g.clear > 0. {
        for d in [-1., 1.] {
            let mut m = Model {
                scene: s,
                origin: (chick_pos + vec2(d * (28. + 12. * u), -30. - u * 14.)).extend(240.),
                matrix: Mat3::IDENTITY * (1. - u),
            };
            for side in [-1., 1.] {
                m.matrix = Mat3::from_rotation_z(side * 0.7) * (1. - u);
                m.body([0., -4., 0.], [10., 17., 5.], 4., 0xff3377);
            }
        }
    }
    for row in level.rows {
        if let Some(x) = row.spring {
            mushroom(s, vec2(x, row.height(x)), t);
        }
    }
    let index = stage_index(g.stage);
    if !matches!(index, 3 | 5 | 6) {
        // A distant flock crosses the open sky between the trees.
        for (dx, dy, scale) in [(0., 0., 1.), (-25., -8., 0.8), (-41., 4., 0.65)] {
            let x = (t * 25. + 194.) % 1280. + dx;
            let y = 127. + dy + (x * 0.011).sin() * 10.;
            let fade = ((x - 70.).min(1130. - x) / 100.).clamp(0., 1.);
            for side in [-1., 1.] {
                let pt = vec2(x, y);
                let wing = vec2(side * 7., -2. + 3. * (t * 5. + dx).sin()) * scale;
                streak(
                    s,
                    pt,
                    pt + wing,
                    1.6 * scale,
                    -24.,
                    color(PINE, 0.46 * fade),
                );
            }
        }
    }
    if index == 2 {
        for x in [193., 712., 990.] {
            for i in 0..6 {
                let y = 378. + (i as f32 * 38. + t * 61.) % 96.;
                let p = vec2(x + 5. + 13. * i as f32, y);
                let fade = ((y - 378.) / 96. * std::f32::consts::PI).sin();
                streak(s, p, p + vec2(0., 16.), 2., 52., color(PAPER, 0.44 * fade));
            }
        }
    }
    if matches!(index, 3 | 5 | 6) {
        let snow = index == 5;
        for i in 0..if index == 3 { 20 } else { 68 } {
            let u = i as f32;
            let x = 74. + (u * 149.) % 1040. + (t + u).sin() * 20.;
            let y = 92.
                + if snow {
                    (u * 73. + t * 44.) % 648.
                } else {
                    (u * 83.) % 610. + (t * 2. + u).sin() * 14.
                };
            let mut m = Model {
                scene: s,
                origin: vec2(x, y).extend(52.),
                matrix: Mat3::IDENTITY,
            };
            m.drum(
                [0.; 3],
                1.8 + (t * 3. + u).sin(),
                1.,
                Vec3::Z,
                if snow { PAPER } else { 0xd8ff86 },
            );
        }
    }
    for p in &g.prizes {
        prize(
            s,
            *p + vec2(0., (t * 4. + p.x).sin() * 4.),
            t,
            level.prize,
            0.,
        );
    }
    for &(p, age) in &g.pops {
        let u = age / 0.55;
        let center = p - vec2(0., 85. * u);
        prize(s, center, t, level.prize, u);
        for i in 0..10 {
            let d = Vec2::from_angle(i as f32 * 0.628 + u);
            let mut m = Model {
                scene: s,
                origin: (center + d * (14. + u * 40.)).extend(250.),
                matrix: Mat3::from_rotation_z(u * 6.) * (1. - u),
            };
            m.body(
                [0.; 3],
                [7., 10., 5.],
                2.,
                if i % 2 == 0 { GOLD } else { PAPER },
            );
        }
    }
    extras(s, g);
    for a in &g.nuts {
        draw_nut(s, a.pos, 1., a.angle, a.golden);
    }
    if let Some(hit) = g.hit {
        let u = hit.progress;
        // Knock the rabbit clear of the actual acorn, then settle back
        // onto the same ladder or branch when play is going to resume.
        let away = (g.hero.x - hit.cause.x).signum();
        let arc = 4. * u * (1. - u);
        let dx = if hit.terminal {
            1. - (1. - u).powi(3)
        } else {
            arc
        };
        let p = g.hero + vec2(away * 48. * dx, -arc * 32.);
        let scale = if hit.terminal {
            (1. - u * u).max(0.01)
        } else {
            1.
        };
        rabbit(s, p, scale, -away, (u * 24.).sin(), true);
        crate::impact::highlight(s, hit.cause, 25., GOLD, u);
        for i in 0..3 {
            let a = u * 9. + i as f32 * std::f32::consts::TAU / 3.;
            let center = p + vec2(a.cos() * 26., -76. + a.sin() * 8.) * scale;
            for j in 0..4 {
                let d = Vec2::from_angle(a + j as f32 * std::f32::consts::FRAC_PI_2) * scale;
                let points = [
                    center - d.perp() * 4.,
                    center + d.perp() * 4.,
                    center + d * 9.,
                ];
                s.triangle(
                    points.map(|v| v.extend(246.)),
                    crate::model::color(GOLD, 1.),
                );
            }
        }
    } else if g.phase != Phase::Over && (g.immune == 0. || (t * 26.).sin() > -0.45) {
        rabbit(
            s,
            g.hero,
            if g.warp > 0. {
                (g.warp / 0.42).max(0.01)
            } else {
                1.
            },
            if g.climbing() { 0. } else { g.facing },
            g.stride.sin(),
            g.airborne(),
        );
    }
    if g.clear > 0. && g.phase == Phase::Playing {
        s.celebrate(1.65 - g.clear);
    }
}
pub fn marquee(c: &mut Canvas, x: f32) {
    cloud(c, x + 143., 193., 1.4);
    c.dot(x - 132., 212., 57., 0xffe290, 255);
    c.poly(
        &[
            (x - 242., 365.),
            (x - 125., 254.),
            (x + 75., 443.),
            (x + 152., 305.),
            (x + 242., 378.),
            (x + 242., 525.),
            (x - 242., 525.),
        ],
        0x509a83,
    );
    for i in 0..8 {
        c.tree(
            x - 206. + 60. * i as f32,
            526.,
            120. + (i * 51 % 104) as f32,
            67.,
            0x237068,
        );
    }
    bridge(c, x - 238., 452., 476.);
    ladder(c, x + 166., 452., 525.);
}
pub fn attract(s: &mut Scene, x: f32, t: f32) {
    rabbit(
        s,
        vec2(x - 22., 433. - 18. * (t * 3.).sin().max(0.)),
        1.55,
        1.,
        (t * 4.).sin(),
        true,
    );
    draw_nut(s, vec2(x + 47., 413.), 1.0, t * 2., false);
}
