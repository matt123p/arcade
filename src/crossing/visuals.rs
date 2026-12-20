use super::{frog::Frog, game::*, objects, weather::Weather};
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
    use Weather::*;
    let weather = Weather::at(stage);
    let mut rng = fastrand::Rng::with_seed(246 + weather as u64);
    let (water, deep, bank, grass, road) = match weather {
        Rain => (0x117699, 0x0c496b, 0x328369, 0x206052, 0x293552),
        Sun => (0x21cacc, 0x1284b2, 0x98c949, 0x4c9c4f, 0x525161),
        Wind => (0x42868b, 0x255366, 0xd08234, 0x994739, 0x493641),
        Cold => (0x538ebc, 0x37508a, 0x7ba4af, 0x466977, 0x394867),
        Snow => (0x4677aa, 0x2a4977, 0xebf8ff, 0xabcae3, 0x606f92),
        Ice => (0x3c9cb4, 0x295b8c, 0x99f3ff, 0x699cdf, 0x5276af),
        Storm => (0x564489, 0x1d244a, 0x435187, 0x283351, 0x211f3d),
    };
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        85.,
        337.,
        &[(0., deep), (0.55, water), (1., deep)],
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
    let [a, b, d] = weather.pads();
    for (x, end, col) in [
        (0., a - 110., grass),
        (a + 110., b - 110., bank),
        (b + 110., d - 110., grass),
        (d + 110., 1200., bank),
    ] {
        let w = end - x;
        for i in 0..12 {
            c.dot(x + w * i as f32 / 11., 98., rng.f32() * 14. + 21., col, 255);
        }
        if matches!(weather, Snow | Ice | Cold) {
            for j in 0..6 {
                c.dot(x + w * j as f32 / 5., 95., 18., PAPER, 211);
            }
        } else {
            flower(&mut c, x + w * 0.5, 114., 0.75);
        }
    }
    for x in weather.pads() {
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
            &[(0., bank), (0.17, bank), (0.92, grass), (1., 0x132f42)],
        );
        for _ in 0..69 {
            let x = rng.f32() * 1200.;
            let v = top + 12. + rng.f32() * 41.;
            match weather {
                Snow => {
                    c.dot(x, v, 1. + rng.f32() * 4., PAPER, 180);
                    c.dot(x + 6., v + 1., 2., 0x86add2, 135);
                }
                Ice => c.line(
                    &[(x - 22., v + 6.), (x, v - 8.), (x + 11., v - 6.)],
                    2.5,
                    PAPER,
                    127,
                ),
                Wind => {
                    let hue = if rng.bool() { 0xffba37 } else { 0xb53326 };
                    c.poly(
                        &[(x - 9., v), (x, v - 6.), (x + 9., v - 3.), (x, v + 4.)],
                        hue,
                    );
                }
                _ => c.line(
                    &[(x - 6., v - 6.), (x, v), (x + 5., v - 8.)],
                    2.,
                    if weather == Cold { PAPER } else { 0xa7e182 },
                    122,
                ),
            }
        }
        for x in [55., 242., 777., 1132.] {
            let x = x + row as f32 * 7.;
            match weather {
                Rain | Storm => flower(&mut c, x, top + 21., 0.54),
                Sun => {
                    for j in 0..10 {
                        let (dy, dx) = (j as f32 * TAU / 10.).sin_cos();
                        c.dot(x + dx * 9., top + 28. + dy * 9., 5., 0xffdd4b, 255);
                    }
                    c.dot(x, top + 28., 7., 0x8f4828, 255);
                }
                Wind => {
                    c.dot(x, top + 26., 10., 0xff8921, 255);
                    c.dot(x + 8., top + 26., 10., 0xffab34, 255);
                    c.line(
                        &[(x + 4., top + 17.), (x + 7., top + 11.)],
                        4.,
                        0x434824,
                        255,
                    );
                }
                Snow => {
                    c.dot(x, top + 35., 12., PAPER, 255);
                    c.dot(x, top + 19., 9., PAPER, 255);
                    c.line(
                        &[(x - 9., top + 26.), (x + 8., top + 26.)],
                        4.,
                        0xdd4059,
                        255,
                    );
                    for d in [-1., 1.] {
                        c.dot(x + d * 4., top + 17., 1.5, INK, 255);
                    }
                    c.dot(x, top + 20., 2., 0xff7339, 255);
                }
                Ice | Cold => {
                    for j in [0., 1., 2.] {
                        let (dy, dx) = (j * TAU / 6.).sin_cos();
                        c.line(
                            &[
                                (x - dx * 12., top + 29. - dy * 12.),
                                (x + dx * 12., top + 29. + dy * 12.),
                            ],
                            2.4,
                            PAPER,
                            200,
                        );
                    }
                }
            }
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
    c.fill(&rounded(0., 507., 1200., 180., 0.), road, 255);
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
    if weather == Ice {
        for _ in 0..26 {
            let x = rng.f32() * 1280.;
            let v = 553. + rng.f32() * 127.;
            c.line(
                &[(x, v), (x + 69., v - 43.)],
                rng.f32() * 19. + 2.,
                PAPER,
                31,
            );
        }
    } else if weather == Snow {
        for v in [510., 567., 627., 684.] {
            for i in 0..117 {
                c.dot(i as f32 * 10., v, rng.f32() * 6. + 6., 0xeefaff, 209);
            }
        }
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
    let t = g.time;
    if matches!(g.weather(), Weather::Rain | Weather::Storm) {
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
    }
    objects::draw(s, g);
    if let Some((x, live)) = g.lightning() {
        lightning(s, x, live, g.clock);
    }
    signals(s, g);
    for (i, &x) in g.weather().pads().iter().enumerate() {
        if g.homes[i] {
            Frog::resting(g.weather(), t + i as f32).draw(s, vec2(x, y(10)), 0.8, 0., 0.);
        }
    }
    if let Some(e) = g.effect {
        let a = 1. - g.delay / e.duration(g.lives);
        match e {
            Effect::Crash => {
                let arc = 4. * a * (1. - a);
                let dx = if g.pos.x > 600. { -1. } else { 1. };
                let p = g.pos + vec2(dx * 52. * a, -65. * arc);
                Frog::resting(g.weather(), t).draw(s, p, 1. - a * a, arc, dx * TAU * a);
                crate::impact::highlight(s, g.pos, 33., GOLD, a);
            }
            Effect::Splash => {
                let scale = 1. - a * 1.8;
                if scale > 0. {
                    Frog::resting(g.weather(), t).draw(s, g.pos + vec2(0., a * 24.), scale, 0., 0.);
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
        if g.slide != 0. {
            for dy in [6., 14.] {
                let foot = g.pos + vec2(0., dy);
                streak(
                    s,
                    foot,
                    foot - Vec2::X * g.slide,
                    2.,
                    166.,
                    color(PAPER, 0.8),
                );
            }
        }
        if let Some((from, u)) = g.snow_burst() {
            for j in -3..=3 {
                let p = from + vec2(j as f32 * (4. + u * 12.), -26. + u * (u * 67. - 31.));
                streak(s, p, p + Vec2::Y * 5., 4., 168., color(PAPER, 1. - u));
            }
        }
        Frog::player(g).draw(s, g.pos - vec2(0., h * 15.), 1. + h * 0.18, h, angle);
    }
    atmosphere(s, g);
}

fn lightning(s: &mut Scene, x: f32, live: bool, t: f32) {
    let hue = if live { 0x99ebff } else { 0xffcf44 };
    let intensity = if live {
        0.44
    } else {
        0.18 + 0.065 * (t * 7.).sin()
    };
    for j in 0..8 {
        let y = 153. + 23. * j as f32;
        streak(
            s,
            vec2(x - 61., y + 12.),
            vec2(x + 61., y - 2.),
            11.,
            149.,
            color(hue, intensity),
        );
    }
    for d in [-1., 1.] {
        let edge = x + d * 64.;
        streak(
            s,
            vec2(edge, 147.),
            vec2(edge, 327.),
            3.,
            150.,
            color(hue, 0.94),
        );
    }
    if live {
        let mut from = vec2(x, 89.);
        for i in 1..=11 {
            let to = vec2(
                x + 28. * (i as f32 * 2.8 + (t * 9.).floor()).sin(),
                89. + i as f32 * 21.4,
            );
            streak(s, from, to, 12., 151., color(0x72cdff, 0.73));
            streak(s, from, to, 4., 152., color(PAPER, 1.));
            from = to;
        }
    } else {
        let p = vec2(x, 232.);
        streak(
            s,
            p - Vec2::Y * 16.,
            p + Vec2::Y * 6.,
            8.,
            152.,
            color(GOLD, 1.),
        );
        streak(
            s,
            p + Vec2::Y * 12.,
            p + Vec2::Y * 19.,
            8.,
            152.,
            color(GOLD, 1.),
        );
    }
}

fn atmosphere(s: &mut Scene, g: &Game) {
    use Weather::*;
    let t = g.time;
    match g.weather() {
        Rain | Storm => {
            let storm = g.weather() == Storm;
            for i in 0..if storm { 320 } else { 222 } {
                let a = i as f32;
                let p = vec2(
                    (a * 157.3 - t * if storm { 380. } else { 125. }).rem_euclid(1200.),
                    85. + (a * 297.2 + t * (495. + (i % 4) as f32 * 63.)) % 663.,
                );
                let drop = if storm {
                    vec2(-10., 18.)
                } else {
                    vec2(-2., 9. + a % 6.)
                };
                streak(
                    s,
                    p,
                    p + drop,
                    1.2,
                    277.,
                    color(0xc4f4ff, 0.19 + a % 3. * 0.064),
                );
            }
        }
        Snow => {
            for i in 0..218 {
                let u = i as f32;
                let x = (u * 157.3 + 13. * (t + u).sin() - t * 18.).rem_euclid(1200.);
                let y = 85. + (u * 293.2 + t * (52. + (i % 5) as f32 * 11.)) % 663.;
                let r = 0.9 + u % 4. * 0.51;
                let p = vec2(x, y);
                for d in [-1., 1.] {
                    s.triangle(
                        [p - Vec2::X * r, p + Vec2::X * r, p + Vec2::Y * r * d * 1.4]
                            .map(|q| q.extend(270.)),
                        color(PAPER, 0.86),
                    );
                }
            }
        }
        Wind => {
            for i in 0..56 {
                let u = i as f32;
                let p = vec2(
                    (u * 317. - 235. * (g.clock * 1.2).cos()).rem_euclid(1200.),
                    100. + (u * 177. + t * 36.) % 627. + (t * 2.4 + u).sin() * 11.,
                );
                let d = Vec2::from_angle((u + t * 3.).sin());
                let hue = if i % 2 == 0 { 0xffbf31 } else { 0xff783e };
                for side in [-1., 1.] {
                    s.triangle(
                        [p - d * 9., p + d * 9., p + d.perp() * 4. * side].map(|q| q.extend(158.)),
                        color(hue, 0.91),
                    );
                }
                streak(
                    s,
                    p,
                    p - Vec2::X * g.gust() * 36.,
                    1.6,
                    155.,
                    color(PAPER, 0.26),
                );
            }
        }
        Cold => {
            for i in 0..14 {
                let u = i as f32;
                let p = vec2(
                    (u * 367. + t * 36.) % 1610. - 205.,
                    226. + (u * 113.) % 430.,
                );
                s.light(p, 186., -94. + u, 0xe0efff, 0.27);
            }
        }
        Sun | Ice => {
            let sun = g.weather() == Sun;
            for i in 0..55 {
                let u = i as f32;
                let a = (0.5 + 0.5 * (u + t * 2.4).cos()).powi(3);
                let p = vec2(
                    (u * 329.4 + 31.) % 1200.,
                    if sun {
                        138. + (u * 47.) % 187.
                    } else {
                        94. + (u * 183.) % 644.
                    },
                );
                let hue = if sun { 0xfffabb } else { 0xc6f6ff };
                for d in [Vec2::X * 6., Vec2::Y * 4.] {
                    streak(s, p - d * a, p + d * a, 2., 76., color(hue, a * 0.9));
                }
            }
        }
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
    Frog::resting(Weather::Rain, t).draw(
        s,
        vec2(x, 390. - (t * 2.6).sin().max(0.) * 22.),
        2.59,
        0.,
        0.07 * t.sin(),
    );
}
