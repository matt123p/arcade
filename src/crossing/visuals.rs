use super::game::*;
use crate::{
    canvas::*,
    launcher::{GOLD, MINT, PAPER},
    model::{Model, color, ring, streak},
    render::Scene,
};
use glam::{Mat3, Vec2, Vec3, vec2};
use std::f32::consts::TAU;
use tiny_skia::Pixmap;

const INK: u32 = 0x102441;
const LIME: u32 = 0xadf75f;
const POND: u32 = 0x103f66;
const YELLOW: u32 = 0xffbe31;

fn pad(c: &mut Canvas, x: f32, y: f32, k: f32) {
    let t = c.t;
    c.t = t.pre_translate(x, y).pre_scale(k, k);
    for (dy, r, col) in [
        (5., 29., 0x043c4d),
        (1., 29., 0x247e61),
        (0., 26., 0x77cc58),
    ] {
        c.dot(0., dy, r, col, 255);
    }
    c.poly(&[(2., 2.), (25., -17.), (35., -4.)], POND);
    for i in 1..6 {
        let a = i as f32 * TAU / 6.;
        c.line(
            &[(0., 0.), (22. * a.cos(), 22. * a.sin())],
            1.4,
            0xc5ef66,
            157,
        );
    }
    c.t = t;
}
fn flower(c: &mut Canvas, x: f32, y: f32, k: f32) {
    for i in 0..6 {
        let a = i as f32 * TAU / 6.;
        c.dot(
            x + k * 7. * a.cos(),
            y + k * 7. * a.sin(),
            k * 5.3,
            if i % 2 == 0 { 0xff99bb } else { 0xffced5 },
            255,
        );
    }
    c.dot(x, y, 5. * k, YELLOW, 255);
}
pub fn landscape(stage: u32) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    let mut rng = fastrand::Rng::with_seed(246);
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        85.,
        337.,
        &[
            (0., POND),
            (
                0.55,
                if stage.is_multiple_of(2) {
                    0x245495
                } else {
                    0x117699
                },
            ),
            (1., 0x0c496b),
        ],
    );
    for _ in 0..210 {
        let x = rng.f32() * 1200.;
        let y = 93. + rng.f32() * 230.;
        c.line(
            &[(x, y), (x + 4. + rng.f32() * 22., y)],
            1.8,
            0x7ae7ee,
            rng.u8(26..89),
        );
    }
    for (x, col) in [
        (0., 0x14594f),
        (316., 0x167162),
        (716., 0x14594f),
        (1104., 0x167162),
    ] {
        let w = if x == 0. || x > 1100. { 96. } else { 169. };
        for i in 0..12 {
            c.dot(x + w * i as f32 / 11., 98., rng.f32() * 14. + 21., col, 255);
        }
        flower(&mut c, x + w * 0.5, 114., 0.75);
    }
    for x in PADS {
        c.line(&[(x - 75., 120.), (x + 75., 120.)], 6., 0x4bcdba, 75);
        for d in [-1., 1.] {
            c.line(
                &[
                    (x + d * 69., 110.),
                    (x + d * 77., 118.),
                    (x + d * 69., 126.),
                ],
                3.,
                MINT,
                230,
            );
        }
        pad(&mut c, x, y(10), 1.);
        flower(&mut c, x - 20., y(10) + 9., 0.85);
    }
    for row in [0, 4, 6] {
        let top = y(row) - 30.;
        c.gradient(
            &rounded(0., top, 1200., 60., 0.),
            top,
            top + 60.,
            &[
                (0., 0x4ca779),
                (0.17, 0x328369),
                (0.92, 0x206052),
                (1., 0x132f42),
            ],
        );
        for _ in 0..69 {
            let x = rng.f32() * 1200.;
            let v = top + 12. + rng.f32() * 41.;
            c.line(
                &[(x - 6., v - 6.), (x, v), (x + 5., v - 8.)],
                2.,
                0x86c98c,
                133,
            );
        }
        for x in [55., 242., 777., 1132.] {
            flower(&mut c, x + row as f32 * 7., top + 21., 0.54);
        }
    }
    // Sleepers and reflective rails with a striped crossing edge.
    c.fill(&rounded(0., 387., 1200., 60., 0.), 0x292843, 255);
    for i in 0..60 {
        let x = i as f32 * 20.;
        c.fill(&rounded(x, 391., 10., 52., 2.), 0x765465, 255);
        c.line(&[(x, 387.), (x + 6., 383.)], 4., YELLOW, 254);
        c.line(&[(x, 447.), (x + 6., 451.)], 4., YELLOW, 254);
    }
    for v in [401., 433.] {
        c.line(&[(0., v), (1200., v)], 7., 0x5e7186, 255);
        c.line(&[(0., v - 2.), (1200., v - 2.)], 2., 0xceebf3, 255);
    }
    c.fill(&rounded(0., 507., 1200., 180., 0.), 0x293552, 255);
    for _ in 0..230 {
        let x = rng.f32() * 1200.;
        let v = 507. + rng.f32() * 180.;
        c.line(
            &[(x, v), (x + rng.f32() * 43., v)],
            2.,
            0x9faedf,
            rng.u8(4..32),
        );
    }
    for v in [510., 684.] {
        c.line(&[(0., v), (1200., v)], 3., GOLD, 243);
    }
    for v in [567., 627.] {
        for i in 0..17 {
            let x = i as f32 * 72.;
            c.line(&[(x, v), (x + 31., v)], 2.5, 0xbad7e2, 158);
        }
    }
    for x in [560., 640.] {
        c.line(&[(x - 7., 720.), (x, 713.), (x + 7., 720.)], 3., PAPER, 215);
    }
    c.img
}

fn frog(s: &mut Scene, p: Vec2, k: f32, h: f32, angle: f32, t: f32) {
    let mut m = Model {
        scene: s,
        origin: p.extend(215.),
        matrix: Mat3::from_rotation_z(angle) * Mat3::from_rotation_x(-0.23) * k,
    };
    let blink = if (t + 0.9).rem_euclid(3.6) < 0.085 {
        1.5
    } else {
        10.
    };
    for d in [-1., 1.] {
        m.body([d * 15., 9. + h * 6., 0.], [13., 13., 10.], 5., 0x44ab43);
        m.body([d * 16., 14. + h * 9., 4.], [13., 7., 6.], 3., LIME);
        m.body([d * 18., -2. - h * 5., 4.], [10., 10., 8.], 4., LIME);
    }
    m.body([0., 6., 5.], [30., 23., 12.], 9., YELLOW);
    m.body([0., 10., 12.], [19., 8., 4.], 3., 0xffec92);
    m.body([0., -5., 10.], [37., 23., 13.], 8., 0x85de44);
    for d in [-1., 1.] {
        m.body([d * 10., -14., 11.], [16., 16., 11.], 7., 0x57b735);
        m.body([d * 10., -14., 17.], [12., blink + 2., 6.], 5., PAPER);
        m.body([d * 10., -14., 21.], [7., blink, 4.], 3., 0x132337);
        if blink > 2. {
            m.body([d * 10. - 1., -16., 23.], [2.7, 2.7, 1.], 1., PAPER);
        }
        m.body([d * 12., -4., 17.], [6., 3., 2.], 1., 0xff9579);
        m.body([d * 5., -3., 17.], [2., 3., 2.], 0.8, INK);
    }
    m.body([0., -1., 17.], [10., 2., 2.], 0.8, INK);
}
fn log(s: &mut Scene, p: Vec2, w: f32) {
    let mut m = Model {
        scene: s,
        origin: p.extend(92.),
        matrix: Mat3::from_rotation_x(0.2),
    };
    m.body([0., 3., -7.], [w + 2., 42., 6.], 7., 0x103b50);
    m.body([0., 0., 0.], [w, 42., 13.], 8., 0x964427);
    m.body([0., -3., 7.], [w - 2., 32., 5.], 5., 0xe88b49);
    for d in [-1., 1.] {
        m.body([d * (w * 0.5 - 18.), 0., 9.], [7., 43., 7.], 3., 0x663141);
        m.body([d * (w * 0.5 - 18.), -2., 14.], [3., 37., 3.], 1., 0xffc35b);
        m.body(
            [w * 0.16 * d, 7. * d, 11.],
            [w * 0.34, 3., 1.],
            1.,
            0xaf522e,
        );
        m.body(
            [w * 0.09 * d, -11. * d, 11.],
            [w * 0.18, 2., 1.],
            1.,
            0xfec373,
        );
    }
}
fn vehicle(s: &mut Scene, p: Vec2, w: f32, dir: f32, paint: u32, rail: bool) {
    let mut m = Model {
        scene: s,
        origin: p.extend(125.),
        matrix: Mat3::from_rotation_x(0.27)
            * Mat3::from_rotation_z(if dir < 0. { TAU / 2. } else { 0. }),
    };
    let half = w / 2.;
    let glass = 0x162d4f;
    m.body([0., 3., -9.], [w + 3., 44., 6.], 8., 0x111d38);
    m.body([0., 0., 0.], [w, 41., 16.], 8., paint);
    if rail {
        m.body([0., 0., 8.], [w - 6., 32., 7.], 6., 0xffe3ae);
        for i in 0..7 {
            m.body([i as f32 * 20. - 60., 0., 12.], [13., 29., 5.], 3., glass);
        }
        m.body([0., 0., 15.], [w - 16., 17., 6.], 3., paint);
    } else {
        let truck = w > 100.;
        let cab = if truck { half - 25. } else { -3. };
        if truck {
            m.body([-21., 0., 12.], [w - 48., 40., 15.], 4., 0xd1eaf2);
            for i in 0..5 {
                m.body(
                    [-50. + 14. * i as f32, 0., 20.],
                    [3., 33., 2.],
                    1.,
                    0x8fb5c7,
                );
            }
        }
        m.body(
            [cab, 0., 9.],
            [if truck { 34. } else { 56. }, 35., 9.],
            7.,
            glass,
        );
        m.body(
            [cab - 2., 0., 15.],
            [if truck { 17. } else { 31. }, 31., 7.],
            5.,
            paint,
        );
        for d in [-1., 1.] {
            for side in [-1., 1.] {
                m.body(
                    [d * half * 0.63, side * 19., -3.],
                    [16., 7., 7.],
                    2.,
                    0x11182e,
                );
            }
        }
    }
    for d in [-1., 1.] {
        m.body([half - 4., d * 12., 9.], [6., 9., 5.], 2., 0xffef9a);
        m.body([-half + 4., d * 12., 9.], [5., 8., 5.], 2., 0xff375a);
    }
    for d in [-1., 1.] {
        let a = p + vec2(dir * half, d * 12.);
        s.triangle(
            [
                a.extend(88.),
                (a + vec2(dir * 52., -10.)).extend(88.),
                (a + vec2(dir * 52., 10.)).extend(88.),
            ],
            color(0xffec90, 0.15),
        );
    }
}
fn signals(s: &mut Scene, g: &Game) {
    if g.warning() {
        let pulse = (g.clock * 10.).sin() * 0.22 + 0.76;
        for x in (0..1200).step_by(60) {
            for y in [384., 450.] {
                let a = vec2(x as f32 + 12., y);
                streak(s, a, a + vec2(36., 0.), 5., 94., color(0xff494a, pulse));
            }
        }
    }
    for x in [40., 1160.] {
        let mut m = Model {
            scene: s,
            origin: vec2(x, 469.).extend(96.),
            matrix: Mat3::IDENTITY,
        };
        m.body([0., 0., 0.], [54., 29., 7.], 8., INK);
        for i in 0..2 {
            let on = (g.clock * 7.) as usize % 2 == i;
            let col = if g.warning() {
                if on { 0xff3c51 } else { 0x7d2540 }
            } else {
                MINT
            };
            m.drum([i as f32 * 24. - 12., 0., 7.], 8.5, 4., Vec3::Z, col);
        }
    }
}
pub fn field(s: &mut Scene, g: &Game) {
    let t = g.weather;
    for i in 0..36 {
        let a = (t * 1.36 + i as f32 * 0.377).fract();
        let x = (i * 523 % 1180 + 10) as f32;
        let v = if i < 23 {
            142. + (i * 197 % 175) as f32
        } else {
            530. + (i * 197 % 149) as f32
        };
        ring(
            s,
            vec2(x, v),
            vec2(1., 0.48) * (3. + a * 14.),
            63.,
            color(0xb7eeff, 0.56 * (1. - a)),
        );
    }
    for lane in g.lanes {
        for x in lane.centres(g.clock) {
            let p = vec2(x, y(lane.row));
            if lane.row >= 7 {
                log(s, p, lane.length);
            } else {
                vehicle(
                    s,
                    p,
                    lane.length,
                    lane.speed.signum(),
                    [0xfa525a, 0xffa327, 0x39b3ed][lane.row - 1],
                    false,
                );
            }
        }
    }
    for i in 0..4 {
        let x = g.train_front() - 80. - 160. * i as f32;
        if (-90. ..1290.).contains(&x) {
            vehicle(
                s,
                vec2(x, y(5)),
                155.,
                1.,
                if i == 0 { 0xfd563b } else { 0xffa723 },
                true,
            );
        }
    }
    signals(s, g);
    for (i, &x) in PADS.iter().enumerate() {
        if g.homes[i] {
            frog(s, vec2(x, y(10)), 0.86, 0., 0., t + i as f32);
        }
    }
    if let Some(e) = g.effect {
        let a = 1. - g.delay / e.duration(g.lives);
        match e {
            Effect::Crash => {
                let arc = 4. * a * (1. - a);
                let dx = if g.pos.x > 600. { -1. } else { 1. };
                let p = g.pos + vec2(dx * 52. * a, -65. * arc);
                frog(s, p, 1. - a * a, arc, dx * TAU * a, t);
                crate::impact::highlight(s, g.pos, 33., GOLD, a);
            }
            Effect::Splash => {
                let scale = 1. - a * 1.8;
                if scale > 0. {
                    frog(s, g.pos + vec2(0., a * 24.), scale, 0., 0., t);
                }
                for offset in [0., 0.20, 0.40] {
                    if a >= offset {
                        let u = (a - offset) / (1. - offset);
                        ring(
                            s,
                            g.pos,
                            vec2(1., 0.5) * (12. + 59. * u),
                            246.,
                            color(MINT, 1. - u),
                        );
                    }
                }
                for i in 0..12 {
                    let d = Vec2::from_angle(i as f32 * TAU / 12.);
                    let arc = 4. * a * (1. - a);
                    let p = g.pos + d * vec2(1., 0.46) * (14. + 53. * a)
                        - vec2(0., arc * (32. + (i % 3) as f32 * 12.));
                    streak(
                        s,
                        p,
                        p + vec2(d.x * 4., 12. * (2. * a - 1.)),
                        5.,
                        248.,
                        color(PAPER, 1. - a * a),
                    );
                }
            }
            Effect::Home | Effect::Clear => {
                for i in 0..14 {
                    let dir = Vec2::from_angle(i as f32 * TAU / 14.);
                    let p = g.pos + dir * (16. + a * 49.);
                    streak(s, p, p + dir * 10., 4., 246., color(GOLD, 1. - a));
                }
                if e == Effect::Clear && g.phase == Phase::Playing {
                    s.celebrate(a * 1.55);
                }
            }
        }
    } else if g.phase != Phase::Over {
        let h = g.altitude();
        let angle = match g.facing {
            Direction::Up => 0.,
            Direction::Left => -0.55,
            Direction::Right => 0.55,
            Direction::Down => 0.,
        };
        let mut m = Model {
            scene: s,
            origin: (g.pos + vec2(0., 8.)).extend(164.),
            matrix: Mat3::from_diagonal(Vec3::new(1., 0.55, 1.)),
        };
        m.drum([0.; 3], 19. - h * 4., 1., Vec3::Z, 0x12283a);
        frog(s, g.pos - vec2(0., h * 15.), 1. + h * 0.18, h, angle, t);
    }
    for i in 0..222 {
        let a = i as f32;
        let p = vec2(
            (a * 157.3 - t * 125.).rem_euclid(1200.),
            85. + (a * 297.2 + t * (495. + (i % 4) as f32 * 63.)) % 663.,
        );
        streak(
            s,
            p,
            p + vec2(-2., 9. + a % 6.),
            1.2,
            277.,
            color(0xc4f4ff, 0.19 + a % 3. * 0.064),
        );
    }
}

pub fn marquee(c: &mut Canvas, x: f32) {
    for i in 0..64 {
        let dx = (i * 83 % 454) as f32 - 227.;
        let y = 103. + (i * 117 % 402) as f32;
        c.line(&[(x + dx, y), (x + dx - 7., y + 25.)], 2.3, 0xb9f5ff, 120);
    }
    for i in 0..9 {
        let y = 394. + 14. * i as f32;
        c.line(&[(x - 230., y), (x + 230., y)], 2., 0x89edfb, 83);
    }
    let t = c.t;
    c.t = t.pre_translate(x, 440.).pre_scale(1., 0.38);
    pad(c, 0., 0., 5.);
    c.t = t;
    flower(c, x - 119., 442., 2.7);
    flower(c, x + 150., 381., 1.9);
}
pub fn attract(s: &mut Scene, x: f32, t: f32) {
    frog(
        s,
        vec2(x, 390. - (t * 2.6).sin().max(0.) * 22.),
        2.59,
        0.,
        0.07 * t.sin(),
        t,
    );
}
