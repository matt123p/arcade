//! The tabletop is painted once per race. The same sampled spline drives the physics.
use super::{
    TRACKS,
    race::{PAD_RADIUS, PAINT, Power, Track, WIDTH},
};
use crate::{
    canvas::*,
    launcher::{INK, PAPER, checker},
};
use tiny_skia::Pixmap;

fn brick(c: &mut Canvas, x: f32, y: f32, angle: f32, color: u32, rows: i32) {
    let t = c.t;
    c.t = t.pre_translate(x, y).pre_rotate(angle);
    let w = rows as f32 * 22.;
    c.fill(&rounded(-w / 2. + 5., -10., w, 44., 6.), 0x422131, 80);
    c.fill(&rounded(-w / 2., -14., w, 44., 4.), color, 255);
    c.fill(&rounded(-w / 2., -14., w, 44., 4.), INK, 104);
    let top = rounded(-w / 2., -22., w, 44., 4.);
    c.fill(&top, color, 255);
    c.stroke(&top, 1.6, PAPER, 115);
    for i in 0..rows {
        for y in [-11., 11.] {
            let x = (i as f32 + 0.5) * 22. - w / 2.;
            c.dot(x, y + 3., 7.6, INK, 88);
            c.dot(x, y, 7.6, color, 255);
            c.line(
                &[(x - 6., y - 2.), (x - 3., y - 5.5), (x + 1., y - 6.)],
                1.6,
                PAPER,
                149,
            );
        }
    }
    c.t = t;
}
fn pencil(c: &mut Canvas, x: f32, y: f32, angle: f32, color: u32) {
    let t = c.t;
    c.t = t.pre_translate(x, y).pre_rotate(angle);
    c.fill(&rounded(-113., -7., 225., 21., 5.), 0x561924, 74);
    c.fill(&rounded(-116., -11., 205., 22., 5.), 0xf07d68, 255);
    c.fill(&rounded(-94., -11., 182., 22., 0.), color, 255);
    c.fill(&rounded(-94., 3., 182., 8., 0.), INK, 67);
    c.fill(&rounded(-94., -10., 182., 5., 0.), PAPER, 94);
    c.fill(&rounded(-100., -11., 18., 22., 0.), 0xb3c7c5, 255);
    c.line(&[(-98., -6.), (-84., -6.)], 3., PAPER, 200);
    c.poly(&[(88., -11.), (119., 0.), (88., 11.)], 0xffe2ac);
    c.poly(&[(110., -3.), (119., 0.), (110., 3.)], INK);
    c.t = t;
}

fn note(c: &mut Canvas, f: &Fonts, x: f32, y: f32, text: &str, angle: f32) {
    let t = c.t;
    c.t = t.pre_translate(x, y).pre_rotate(angle);
    c.fill(&rounded(-77., -47., 165., 109., 3.), 0x482333, 72);
    c.fill(&rounded(-82., -54., 164., 108., 2.), 0xfff2b0, 255);
    for j in 0..7 {
        let y = -39. + j as f32 * 14.;
        c.line(&[(-81., y), (81., y)], 1., 0x578cad, 92);
    }
    c.fill(&rounded(-28., -63., 56., 19., 0.), PAPER, 180);
    c.text(&f.sans, text, 0., -14., 18., 0x2c426d, 0.);
    c.text(&f.sans, "3 LAPS", 0., 15., 14., 0xae5137, 2.);
    c.line(&[(-37., 31.), (42., 27.)], 2., 0xd66a4c, 255);
    c.t = t;
}

pub fn draw(track: &Track, course: usize, f: &Fonts) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    let info = &TRACKS[course];
    let palette = info.palette;
    let board = rounded(0., 0., 1200., 800., 0.);
    c.gradient(&board, 0., 800., &[(0., palette[0]), (1., palette[1])]);
    let mut rng = fastrand::Rng::with_seed(432);
    for j in 0..8 {
        let y = j as f32 * 106. + 38.;
        c.line(&[(0., y), (1200., y)], 3., 0x381c34, 64);
        c.line(&[(0., y + 3.), (1200., y + 3.)], 2., PAPER, 76);
    }
    for _ in 0..490 {
        let (x, y) = (rng.f32() * 1320. - 160., rng.f32() * 800.);
        let len = rng.f32() * 265.;
        c.line(
            &[(x, y), (x + len * 0.5, y + 1.2), (x + len, y)],
            rng.f32() * 2. + 0.5,
            if rng.bool() { PAPER } else { 0x642747 },
            21,
        );
    }
    for (i, (x, y)) in [(62., 126.), (1138., 157.), (1087., 720.), (101., 698.)]
        .into_iter()
        .enumerate()
    {
        brick(
            &mut c,
            x,
            y,
            -21. + i as f32 * 16.,
            PAINT[(i + course) % 4],
            3,
        );
    }
    let (x, y) = info.note;
    note(
        &mut c,
        f,
        x,
        y,
        info.name,
        if course % 2 == 1 { 5. } else { -8. },
    );
    match course {
        0 => {
            pencil(&mut c, 566., 506., -6., 0xffbb1b);
            pencil(&mut c, 598., 541., -6., 0xdd4947);
            brick(&mut c, 717., 338., 21., PAINT[1], 4);
            brick(&mut c, 710., 399., -10., PAINT[3], 2);
            brick(&mut c, 393., 492., 25., PAINT[2], 2);
            brick(&mut c, 958., 576., 16., PAINT[0], 3);
        }
        1 | 8 => {
            let sweets = if course == 8 {
                [
                    (746., 401.),
                    (346., 348.),
                    (898., 471.),
                    (640., 542.),
                    (482., 302.),
                ]
            } else {
                [
                    (785., 348.),
                    (362., 413.),
                    (918., 525.),
                    (591., 637.),
                    (430., 690.),
                ]
            };
            for (i, (x, y)) in sweets.into_iter().enumerate() {
                c.dot(x + 3., y + 6., 36., INK, 82);
                c.dot(x, y, 36., PAPER, 255);
                c.dot(x, y, 32., PAINT[i % 4], 255);
                for r in [11., 17., 23.] {
                    c.stroke(
                        &tiny_skia::PathBuilder::from_circle(x, y, r).unwrap(),
                        2.,
                        PAPER,
                        185,
                    );
                }
                c.dot(x - 11., y - 15., 5., PAPER, 219);
            }
        }
        2 | 9 => {
            let stars = if course == 9 {
                [
                    (380., 340.),
                    (716., 420.),
                    (548., 675.),
                    (366., 424.),
                    (660., 701.),
                ]
            } else {
                brick(&mut c, 902., 385., 18., PAINT[0], 4);
                brick(&mut c, 934., 454., -20., PAINT[2], 3);
                [
                    (601., 556.),
                    (547., 675.),
                    (669., 648.),
                    (922., 520.),
                    (263., 520.),
                ]
            };
            for (i, (x, y)) in stars.into_iter().enumerate() {
                c.star(x + 3., y + 6., 36., 0x735c88);
                c.star(x, y, 36., 0xffdf66);
                c.star(x, y, 21., if i % 2 == 0 { PAPER } else { 0xff933c });
            }
        }
        3 => {
            for (x, y, pips) in [
                (374., 335., 3),
                (778., 361., 5),
                (534., 532., 4),
                (711., 511., 2),
            ] {
                let t = c.t;
                c.t = t.pre_translate(x, y).pre_rotate(17. * pips as f32);
                c.fill(&rounded(-34., -27., 68., 68., 9.), INK, 99);
                c.fill(&rounded(-34., -34., 68., 68., 9.), PAPER, 255);
                for (j, (a, b)) in [(-18., -18.), (18., 18.), (-18., 18.), (18., -18.)]
                    .into_iter()
                    .enumerate()
                {
                    if j < pips / 2 * 2 {
                        c.dot(a, b, 5., INK, 255);
                    }
                }
                if pips % 2 == 1 {
                    c.dot(0., 0., 5., PAINT[0], 255);
                }
                c.t = t;
            }
        }
        4 | 6 => {
            let records = course == 4;
            let centers = if records {
                [(315., 463.), (876., 481.), (579., 347.)]
            } else {
                [(397., 301.), (593., 375.), (555., 511.)]
            };
            for (i, (x, y)) in centers.into_iter().enumerate() {
                let r = if records { 70. } else { 46. };
                c.dot(x + 3., y + 6., r, INK, 95);
                c.dot(x, y, r, if records { INK } else { PAINT[i + 1] }, 255);
                for j in 0..if records { 6 } else { 1 } {
                    c.stroke(
                        &tiny_skia::PathBuilder::from_circle(x, y, r - 7. - j as f32 * 6.).unwrap(),
                        2.,
                        PAPER,
                        88,
                    );
                }
                if records {
                    c.dot(x, y, 23., PAINT[i], 255);
                    c.dot(x, y, 5., INK, 255);
                } else {
                    for dx in [-10., 10.] {
                        for dy in [-10., 10.] {
                            c.dot(x + dx, y + dy, 6., INK, 255);
                        }
                    }
                }
            }
        }
        5 => {
            for (i, (x, y)) in [
                (488., 310.),
                (589., 368.),
                (302., 485.),
                (766., 454.),
                (870., 492.),
            ]
            .into_iter()
            .enumerate()
            {
                brick(&mut c, x, y, i as f32 * 19. - 29., PAINT[i % 4], 4);
            }
        }
        _ => {
            for (x, y) in [(405., 355.), (805., 371.), (884., 456.)] {
                c.dot(x, y, 32., PAPER, 44);
                c.stroke(
                    &tiny_skia::PathBuilder::from_circle(x, y, 33.).unwrap(),
                    3.,
                    PAPER,
                    180,
                );
                c.line(
                    &[(x - 12., y + 8.), (x, y - 11.), (x + 12., y + 8.)],
                    4.,
                    PAPER,
                    212,
                );
            }
            pencil(&mut c, 613., 635., 16., 0x80abfc);
        }
    }
    let curve = path(
        &track.path.iter().map(|v| (v.x, v.y)).collect::<Vec<_>>(),
        true,
    );
    let t = c.t;
    c.t = t.pre_translate(4., 8.);
    c.stroke(&curve, WIDTH * 2. + 20., 0x24192f, 94);
    c.t = t.pre_translate(0., 4.);
    c.stroke(&curve, WIDTH * 2. + 18., 0x141c30, 255);
    c.t = t;
    c.stroke(&curve, WIDTH * 2. + 18., 0x252a3a, 255);
    c.stroke(&curve, WIDTH * 2. + 12., 0xfff3cb, 255);
    let count = (track.length / 48.) as usize;
    for j in 0..count {
        let s = j as f32 * track.length / count as f32;
        let pts = [0., 8., 16., 24.].map(|d| track.sample(s + d).0);
        let a = track.sample(s).1.perp() * (WIDTH + 6.);
        let b = track.sample(s + 24.).1.perp() * (WIDTH + 6.);
        let mid = track.sample(s + 12.).1.perp() * (WIDTH + 6.);
        for side in [-1., 1.] {
            let p = [
                pts[0] + a * side,
                pts[1] + mid * side,
                pts[2] + mid * side,
                pts[3] + b * side,
                pts[3] + b * side * 0.74,
                pts[0] + a * side * 0.74,
            ];
            c.poly(&p.map(|v| (v.x, v.y)), 0xf45145);
        }
    }
    c.stroke(&curve, WIDTH * 2. - 8., 0x232a3c, 255);
    c.stroke(&curve, WIDTH * 2. - 16., 0x424b61, 255);
    c.stroke(&curve, WIDTH * 2. - 28., 0x394358, 255);
    for i in 0..count {
        let s = i as f32 * track.length / count as f32;
        let points = [s, s + 11., s + 22.].map(|d| {
            let v = track.sample(d).0;
            (v.x, v.y)
        });
        c.line(&points, 3., 0xf6f3df, 125);
        if i % 10 == 5 {
            let (v, dir) = track.sample(s);
            c.t = t
                .pre_translate(v.x, v.y)
                .pre_rotate(dir.to_angle().to_degrees());
            for y in [-47., 47.] {
                c.line(&[(-7., y - 6.), (4., y), (-7., y + 6.)], 4., PAPER, 150);
            }
            c.t = t;
        }
    }
    for pad in &track.pads {
        badge(
            &mut c,
            pad.center.x,
            pad.center.y,
            pad.power,
            pad.dir.to_angle().to_degrees(),
        );
    }
    let start = track.path[0];
    c.fill(
        &rounded(start.x - 10., start.y - 60., 20., 120., 0.),
        INK,
        255,
    );
    checker(&mut c, start.x - 10., start.y - 60., 2, 12, 10., PAPER);
    for i in 0..4 {
        let (p, d) = track.sample(-34. - (i / 2) as f32 * 62.);
        let p = p + d.perp() * if i % 2 == 0 { -23. } else { 23. };
        c.t = t
            .pre_translate(p.x, p.y)
            .pre_rotate(d.to_angle().to_degrees());
        c.line(
            &[(-12., -18.), (20., -18.), (20., 18.), (-12., 18.)],
            2.,
            PAPER,
            127,
        );
    }
    c.t = t;
    c.img
}

pub fn badge(c: &mut Canvas, x: f32, y: f32, power: Power, angle: f32) {
    let t = c.t;
    c.t = t.pre_translate(x, y);
    c.dot(0., 1., PAD_RADIUS + 3., INK, 224);
    c.dot(0., 0., PAD_RADIUS, power.color(), 255);
    match power {
        Power::Turbo => {
            c.t = c.t.pre_rotate(angle);
            for x in [-7., 1.] {
                c.line(&[(x, -7.), (x + 6., 0.), (x, 7.)], 3., INK, 255);
            }
        }
        Power::Shield => {
            c.poly(
                &[
                    (-9., -6.),
                    (0., -10.),
                    (9., -6.),
                    (7., 4.),
                    (0., 10.),
                    (-7., 4.),
                ],
                INK,
            );
            c.line(&[(0., -5.), (0., 4.)], 2., power.color(), 255);
        }
        Power::Ram => {
            c.poly(
                &[
                    (-9., -8.),
                    (9., -8.),
                    (9., 0.),
                    (2., 0.),
                    (2., 10.),
                    (-2., 10.),
                    (-2., 0.),
                    (-9., 0.),
                ],
                INK,
            );
        }
        Power::Grip => {
            for y in [-7., 0., 7.] {
                c.line(&[(-7., y - 1.), (0., y + 2.), (7., y - 1.)], 3., INK, 255);
            }
        }
    }
    c.t = t;
}
