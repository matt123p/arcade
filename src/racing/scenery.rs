//! Paint the surroundings once, then animate small details over the cached board.
pub mod props;
use super::{
    race::PAINT,
    tracks::Location,
    trails::{POCKET_X, POCKET_Y, SPEAKERS, WOOFER_Y},
};
use crate::{
    canvas::*,
    launcher::{GOLD, INK, MINT, PAPER},
    model::{color as tint, streak},
    render::Scene,
};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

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

fn rim(c: &mut Canvas, x: f32, y: f32, r: f32, w: f32, col: u32, alpha: u8) {
    c.stroke(
        &tiny_skia::PathBuilder::from_circle(x, y, r).unwrap(),
        w,
        col,
        alpha,
    );
}

fn wood(c: &mut Canvas) {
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
}

fn desktop(c: &mut Canvas) {
    wood(c);
    let t = c.t;
    // Desktop monitor, stand and a little mountain wallpaper.
    c.fill(&rounded(502., 367., 146., 34., 12.), INK, 99);
    c.fill(&rounded(499., 360., 146., 34., 12.), 0x667490, 255);
    c.fill(&rounded(543., 323., 60., 59., 4.), 0x44536a, 255);
    c.fill(&rounded(463., 259., 221., 112., 10.), INK, 255);
    c.gradient(
        &rounded(471., 266., 205., 89., 5.),
        266.,
        355.,
        &[(0., 0x4753bd), (1., 0xf898ad)],
    );
    c.dot(620., 304., 23., GOLD, 255);
    c.poly(
        &[
            (471., 331.),
            (522., 287.),
            (574., 327.),
            (608., 311.),
            (676., 344.),
            (676., 355.),
            (471., 355.),
        ],
        0x33366e,
    );
    c.poly(
        &[
            (471., 337.),
            (508., 319.),
            (605., 350.),
            (641., 327.),
            (676., 344.),
            (676., 355.),
            (471., 355.),
        ],
        0x152b50,
    );
    c.dot(660., 363., 2., MINT, 255);
    c.line(
        &[(710., 455.), (742., 394.), (728., 348.), (671., 343.)],
        4.,
        INK,
        255,
    );
    c.t = t.pre_translate(707., 457.).pre_rotate(14.);
    c.fill(&rounded(-21., -30., 52., 82., 26.), INK, 85);
    c.fill(&rounded(-26., -38., 52., 82., 26.), 0xb5bfd8, 255);
    c.fill(&rounded(-26., -38., 52., 76., 26.), PAPER, 255);
    c.line(&[(0., -37.), (0., -5.)], 2., INK, 140);
    c.fill(&rounded(-4., -25., 8., 18., 4.), INK, 255);
    c.t = t.pre_translate(519., 467.).pre_rotate(-5.);
    c.fill(&rounded(-128., -48., 271., 119., 10.), INK, 91);
    c.fill(&rounded(-135., -58., 270., 120., 10.), 0x39445c, 255);
    c.fill(&rounded(-135., -58., 270., 112., 10.), INK, 255);
    for row in 0..5 {
        for col in 0..13 {
            if row == 4 && (4..9).contains(&col) {
                continue;
            }
            let x = col as f32 * 19.8 - 128.;
            let y = row as f32 * 21. - 53.;
            let w = if row == 4 && col == 3 { 117. } else { 17. };
            let cap = if row == 0 && col == 0 {
                0xff6861
            } else if col == 12 || row == 4 {
                0x8cded6
            } else {
                PAPER
            };
            c.fill(&rounded(x, y + 3., w, 16., 3.), 0x8591ad, 255);
            c.fill(&rounded(x, y, w, 15., 3.), cap, 255);
            c.line(&[(x + 4., y + 5.), (x + 7., y + 5.)], 1.8, INK, 140);
        }
    }
    c.t = t;
    pencil(c, 494., 563., -4., 0xffbb1b);
    pencil(c, 1007., 671., 23., 0xd93a4b);
    c.t = t.pre_translate(1004., 606.).pre_rotate(22.);
    c.fill(&rounded(-95., -9., 190., 23., 8.), INK, 95);
    c.fill(&rounded(-98., -13., 190., 20., 7.), 0x2357af, 255);
    c.fill(&rounded(-95., -13., 65., 20., 4.), INK, 255);
    c.line(&[(-86., -10.), (-13., -10.)], 4., PAPER, 222);
    c.poly(&[(92., -11.), (118., -3.), (92., 5.)], 0xcedde9);
    c.dot(117., -3., 3., INK, 255);
    c.t = t;
}

fn dining(c: &mut Canvas) {
    for i in 0..16 {
        let u = i as f32 * 78.;
        for w in [38., 48.] {
            c.line(&[(u, 0.), (u, 800.)], w, 0xca293a, 53);
            c.line(&[(0., u), (1200., u)], w, 0xca293a, 53);
        }
    }
    let t = c.t;
    c.t = t.pre_translate(486., 350.).pre_rotate(-9.);
    c.fill(&rounded(-150., -85., 300., 170., 8.), INK, 60);
    c.fill(&rounded(-154., -91., 300., 170., 8.), 0x318a92, 255);
    c.stroke(&rounded(-145., -83., 282., 153., 6.), 2., PAPER, 180);
    for x in [-115., 108.] {
        c.line(&[(x, -17.), (x, 60.)], 14., 0x879aac, 255);
        c.line(&[(x - 3., -17.), (x - 3., 60.)], 6., PAPER, 220);
        if x < 0. {
            c.fill(&rounded(x - 12., -40., 24., 26., 8.), 0xc1d0df, 255);
            for dx in [-10., -3., 4., 10.] {
                c.line(&[(x + dx, -33.), (x + dx, -63.)], 4., PAPER, 255);
            }
        } else {
            c.fill(&rounded(x - 10., -66., 17., 66., 8.), 0xe0ecee, 255);
        }
    }
    c.dot(5., 3., 89., INK, 95);
    c.dot(0., -4., 89., PAPER, 255);
    rim(c, 0., -4., 81., 3., 0x2187a0, 255);
    rim(c, 0., -4., 68., 3., 0xc7cfd2, 255);
    // A slice of pepperoni pizza.
    c.poly(&[(-55., -41.), (41., -52.), (14., 55.)], 0xce5b2a);
    c.poly(&[(-50., -38.), (37., -49.), (14., 49.)], 0xffcc52);
    c.line(
        &[(-54., -40.), (-15., -51.), (40., -52.)],
        16.,
        0xe9933e,
        255,
    );
    for (x, y) in [(-21., -24.), (16., -30.), (7., 4.)] {
        c.dot(x, y, 12., 0xd64127, 255);
    }
    c.t = t;
    c.dot(776., 354., 64., INK, 75);
    rim(c, 824., 339., 21., 12., PAPER, 255);
    c.dot(770., 344., 58., PAPER, 255);
    c.dot(770., 344., 47., 0x76402c, 255);
    rim(c, 770., 344., 42., 5., 0xcc8959, 255);
    for (x, y) in [(747., 321.), (754., 316.), (790., 367.)] {
        c.dot(x, y, 3., GOLD, 190);
    }
    for (x, y) in [
        (590., 655.),
        (527., 688.),
        (648., 695.),
        (76., 143.),
        (1123., 686.),
    ] {
        c.dot(x + 4., y + 6., 29., INK, 76);
        c.dot(x, y, 29., 0xdb8e48, 255);
        c.dot(x, y - 4., 28., 0xffc46c, 255);
        for (u, v) in [(-12., -10.), (10., -19.), (13., 1.), (-4., 11.)] {
            c.dot(x + u, y + v, 5., 0x693638, 255);
        }
    }
}

fn bedroom(c: &mut Canvas, f: &Fonts) {
    wood(c);
    let t = c.t;
    c.t = t.pre_translate(585., 421.).pre_rotate(-5.);
    for x in [-526., 526.] {
        for j in 0..51 {
            let y = j as f32 * 12. - 300.;
            c.line(&[(x, y), (x * 1.06, y + 3.)], 5., PAPER, 219);
        }
    }
    c.fill(&rounded(-527., -307., 1054., 614., 18.), 0x6760ad, 255);
    for r in [12., 30., 64.] {
        c.stroke(
            &rounded(-527. + r, -307. + r, 1054. - 2. * r, 614. - 2. * r, 10.),
            7.,
            0xffd1d3,
            203,
        );
    }
    for i in 0..13 {
        for j in 0..7 {
            c.star(i as f32 * 73. - 431., j as f32 * 68. - 217., 8., 0x9185cd);
        }
    }
    // Cropped duvet and pillow at the edge of the rug.
    c.t = t.pre_translate(630., 635.).pre_rotate(12.);
    c.fill(&rounded(-118., -117., 236., 306., 38.), INK, 85);
    c.fill(&rounded(-124., -125., 236., 306., 38.), 0x3985b4, 255);
    c.fill(&rounded(-103., -105., 194., 99., 30.), 0xacc2db, 255);
    c.fill(&rounded(-105., -113., 194., 99., 30.), PAPER, 255);
    c.fill(&rounded(-124., -26., 236., 211., 23.), 0x5cd2d3, 255);
    for y in [3., 43., 83., 123.] {
        c.line(&[(-119., y), (108., y)], 13., PAPER, 170);
    }
    c.t = t.pre_translate(314., 417.).pre_rotate(-16.);
    for x in [-49., 49.] {
        c.dot(x, -98., 29., 0x893d36, 255);
        c.dot(x, -98., 18., 0xffae78, 255);
        c.dot(x, -1., 29., 0x9d4c31, 255);
        c.dot(x, 54., 33., 0x953f2b, 255);
        c.dot(x, 54., 20., 0xffbe82, 255);
    }
    c.dot(0., 12., 56., 0xc87035, 255);
    c.dot(0., 22., 32., 0xffcf8d, 255);
    c.dot(0., -60., 65., 0xd68248, 255);
    for x in [-24., 24.] {
        c.dot(x, -70., 7., INK, 255);
        c.dot(x - 2., -72., 2., PAPER, 255);
        c.poly(&[(0., 0.), (x, -16.), (x, 13.)], 0xe13c46);
    }
    c.dot(0., -44., 27., 0xffce96, 255);
    c.dot(0., -51., 10., INK, 255);
    c.dot(0., 0., 10., 0xff6355, 255);
    c.t = t;
    brick(c, 402., 515., 22., PAINT[2], 3);
    brick(c, 902., 508., -22., PAINT[3], 4);
    brick(c, 73., 696., 14., PAINT[0], 3);
    brick(c, 1138., 152., 29., PAINT[1], 4);
    for x in [858., 942.] {
        c.dot(x, 311., 26., 0xfd5148, 255);
        c.line(&[(900., 361.), (x, 422.)], 13., INK, 255);
    }
    c.dot(900., 361., 67., 0xc43841, 255);
    c.dot(900., 356., 62., PAINT[0], 255);
    c.dot(900., 356., 53., PAPER, 255);
    for (x, y, n) in [
        (900., 318., "12"),
        (940., 356., "3"),
        (900., 394., "6"),
        (861., 356., "9"),
    ] {
        c.text(&f.sans, n, x, y, 16., INK, 0.);
    }
    c.line(&[(881., 344.), (900., 356.), (925., 328.)], 5., INK, 255);
    c.dot(900., 356., 5., INK, 255);
}
fn snooker(c: &mut Canvas) {
    c.stroke(&rounded(14., 92., 1172., 649., 25.), 42., 0x134938, 255);
    c.stroke(&rounded(6., 84., 1188., 667., 24.), 30., 0x713a2c, 255);
    c.stroke(&rounded(12., 90., 1176., 655., 24.), 4., 0xc57a42, 255);
    for x in POCKET_X {
        for y in POCKET_Y {
            c.dot(x, y, 32., 0xe5b864, 255);
            c.dot(x, y, 26., 0x080f1b, 255);
        }
    }
    c.line(&[(390., 115.), (390., 715.)], 2., PAPER, 182);
    let arc: Vec<_> = (0..=32)
        .map(|i| {
            let (s, v) = (i as f32 * TAU / 64.).sin_cos();
            (390. - 105. * s, 415. + 105. * v)
        })
        .collect();
    c.line(&arc, 2., PAPER, 182);
    let ball = |c: &mut Canvas, x: f32, y: f32, rgb| {
        c.dot(x + 5., y + 7., 20., 0x051327, 83);
        c.dot(x, y, 19., rgb, 255);
        rim(c, x, y, 17., 4., INK, 72);
        c.dot(x - 5., y - 7., 6., PAPER, 173);
        c.dot(x - 1., y - 10., 3., PAPER, 207);
    };
    for i in 0..5 {
        for j in 0..=i {
            ball(
                c,
                652. + 34. * i as f32,
                398. + 39. * (j as f32 - i as f32 * 0.5),
                0xda2032,
            );
        }
    }
    for (x, y, col) in [
        (390., 310., 0x119550),
        (390., 415., 0x824433),
        (410., 500., 0xffcb13),
        (500., 364., PAPER),
        (551., 415., 0x1965e4),
        (609., 398., 0xff97bd),
        (901., 330., 0x171827),
    ] {
        ball(c, x, y, col);
    }
    let t = c.t;
    c.t = t.pre_translate(591., 507.).pre_rotate(-11.);
    c.line(&[(-143., 0.), (136., 0.)], 14., INK, 88);
    c.poly(
        &[(-151., -15.), (134., -8.), (134., -1.), (-151., 4.)],
        0xffd795,
    );
    c.line(&[(-148., -5.), (-70., -5.)], 16., 0x733b29, 255);
    c.line(&[(130., -5.), (135., -5.)], 7., 0x62bbf0, 255);
    c.t = t;
}

fn vinyl(c: &mut Canvas) {
    for j in 0..45 {
        let x = j as f32 * 28.;
        let h = 43. + (x * 0.03).sin() * 31.;
        c.line(&[(x, 752.), (x, 752. - h)], 19., 0xff9a92, 140);
        c.line(&[(x, 81.), (x, 81. + h)], 19., 0x8af1f7, 95);
    }
    let t = c.t;
    for x in SPEAKERS {
        c.t = t
            .pre_translate(x, WOOFER_Y)
            .pre_scale(0.86, 0.78)
            .pre_translate(-x, -WOOFER_Y);
        c.fill(&rounded(x - 70., 326., 140., 230., 14.), 0x110b2c, 255);
        c.fill(&rounded(x - 70., 317., 140., 230., 14.), 0x30344f, 255);
        for (y, r) in [(379., 41.), (WOOFER_Y, 54.)] {
            c.dot(x, y, r, INK, 255);
            rim(c, x, y, r - 5., 3., 0xfc789e, 255);
            rim(c, x, y, r - 13., 3., 0x59607c, 255);
            c.dot(x, y, r * 0.4, 0x4a4764, 255);
        }
    }
    c.t = t
        .pre_translate(573., 471.)
        .pre_scale(0.84, 0.81)
        .pre_translate(-573., -471.);
    c.fill(&rounded(444., 397., 315., 177., 12.), 0x351f42, 255);
    c.fill(&rounded(444., 386., 315., 177., 12.), 0xf69a81, 255);
    c.fill(&rounded(451., 393., 301., 163., 9.), 0xf6cfa1, 255);
    c.dot(573., 471., 111., 0x131931, 255);
    for j in 0..14 {
        rim(c, 573., 471., 105. - j as f32 * 5., 1.5, 0x8399d0, 91);
    }
    c.dot(573., 471., 37., 0xf04f73, 255);
    rim(c, 573., 471., 31., 2., GOLD, 255);
    c.dot(573., 471., 6., INK, 255);
    c.dot(719., 419., 17., INK, 255);
    c.line(
        &[(719., 419.), (688., 504.), (646., 515.)],
        9.,
        0x57627d,
        255,
    );
    c.line(&[(717., 416.), (686., 501.), (646., 512.)], 4., PAPER, 255);
    c.fill(&rounded(631., 503., 32., 20., 5.), INK, 255);
    c.t = t;
}

fn backseat(c: &mut Canvas, f: &Fonts) {
    for x in [195., 599., 1003.] {
        let seat = rounded(x - 196., 98., 392., 637., 72.);
        c.fill(&seat, INK, 156);
        c.gradient(
            &rounded(x - 190., 102., 380., 625., 69.),
            105.,
            725.,
            &[(0., 0x20354f), (0.55, 0x5b7791), (1., 0x30455e)],
        );
        for i in -3..=3 {
            let x = x + i as f32 * 43.;
            c.fill(&rounded(x - 18., 147., 36., 535., 18.), INK, 44);
        }
        for side in [-1., 1.] {
            let x = x + side * 161.;
            for j in 0..43 {
                let y = j as f32 * 13. + 136.;
                c.line(&[(x, y), (x, y + 7.)], 1.6, 0xc7d8e9, 174);
            }
        }
    }
    let t = c.t;
    // Woven lap belt, buckle and release button.
    for (x, y, angle) in [(449., 379., 18.), (896., 464., -26.)] {
        c.t = t.pre_translate(x, y).pre_rotate(angle);
        c.fill(&rounded(-39., -423., 78., 548., 5.), 0x111a29, 255);
        for j in -10..=10 {
            let x = j as f32 * 3.4;
            c.line(&[(x, -422.), (x, 108.)], 1.3, PAPER, 45);
        }
        c.fill(&rounded(-45., -82., 90., 98., 9.), 0xc8d4e1, 255);
        c.fill(&rounded(-38., -70., 76., 34., 5.), 0x1b2640, 255);
        c.fill(&rounded(-56., -9., 112., 120., 20.), 0x101828, 255);
        c.fill(&rounded(-49., -6., 98., 100., 14.), 0x364151, 255);
        c.fill(&rounded(-41., 6., 82., 55., 8.), 0xaa2233, 255);
        c.fill(&rounded(-41., 1., 82., 51., 8.), 0xf54a42, 255);
        c.text(&f.sans, "PRESS", 0., 26., 15., PAPER, 1.);
        c.t = t;
    }
    c.t = t.pre_translate(614., 361.).pre_rotate(-12.);
    c.fill(&rounded(-94., -76., 193., 172., 4.), INK, 110);
    for j in 0..3 {
        let x = -99. + j as f32 * 64.;
        c.fill(
            &rounded(x, -81., 64., 168., 1.),
            if j == 1 { 0xd1d6b2 } else { PAPER },
            255,
        );
        c.fill(&rounded(x + 5., -73., 54., 151., 2.), 0x72b670, 127);
    }
    c.line(
        &[
            (-92., -44.),
            (-40., -54.),
            (10., -10.),
            (29., 62.),
            (86., 70.),
        ],
        14.,
        0x72bcdf,
        255,
    );
    c.line(
        &[
            (-74., 56.),
            (-47., 35.),
            (29., 31.),
            (18., -36.),
            (56., -57.),
        ],
        10.,
        PAPER,
        255,
    );
    c.line(
        &[
            (-74., 56.),
            (-47., 35.),
            (29., 31.),
            (18., -36.),
            (56., -57.),
        ],
        5.,
        0xea6d48,
        255,
    );
    c.dot(56., -57., 14., PAINT[0], 255);
    c.dot(56., -57., 6., PAPER, 255);
    c.t = t;
    // A pair of shades left on the seat.
    c.t = t.pre_translate(938., 216.).pre_rotate(13.);
    c.line(&[(-90., -26.), (90., -26.)], 11., 0xffbe59, 255);
    for x in [-45., 45.] {
        let lens = rounded(x - 40., -31., 80., 69., 26.);
        c.fill(&lens, 0x112446, 255);
        c.stroke(&lens, 7., 0xffbe59, 255);
        c.line(&[(x - 24., -3.), (x - 9., -19.)], 6., 0x81caef, 183);
    }
    c.t = t;
}

fn beach(c: &mut Canvas) {
    let mut rng = fastrand::Rng::with_seed(90);
    // Low relief patches in the same wind as the sand crossing the road.
    let base = c.t;
    let mut patches: Vec<Vec2> = Vec::new();
    for _ in 0..390 {
        let x = rng.f32() * 1200.;
        let y = rng.f32() * 800.;
        let phase = rng.f32() * TAU;
        c.t = base.pre_translate(x, y).pre_rotate(18. * phase.sin());
        let count = rng.i32(5..13);
        let center = vec2(x + 1.2 * count as f32, y);
        if patches
            .iter()
            .any(|p| p.distance_squared(center) < 38. * 38.)
        {
            continue;
        }
        patches.push(center);
        for i in 0..count {
            let u = i as f32 / count as f32;
            let start = 2.45 * i as f32;
            let length = 5. + (u * TAU * 0.5).sin() * 13.;
            let ridge = |offset: f32| {
                std::array::from_fn::<_, 15, _>(|j| {
                    let v = (j as f32 - 7.) / 7.;
                    let z = v * length;
                    (
                        start + offset + (z * 0.27 + phase + u).sin() + 0.009 * z * z,
                        z,
                    )
                })
            };
            c.line(&ridge(0.), 0.88, 0xaf5e27, 17);
            c.line(&ridge(0.97), 0.85, 0xfff9cc, 56);
        }
    }
    c.t = base;
    for _ in 0..11500 {
        c.dot(
            rng.f32() * 1200.,
            rng.f32() * 800.,
            0.25 + rng.f32().powi(3) * 0.8,
            if rng.bool() { 0xa6592e } else { 0xfff4c0 },
            66,
        );
    }
    // The sea comes in from the lower left, leaving a strip of wet sand.
    for (offset, rgb) in [
        (38., 0xebad65),
        (9., PAPER),
        (0., 0x62e5d8),
        (-39., 0x22bccc),
        (-90., 0x138ccc),
    ] {
        let mut coast = vec![(0., 800.)];
        for j in 0..76 {
            let x = j as f32 * 10.;
            coast.push((x, 291. + x * 0.73 + 22. * (x * 0.029).sin() - offset));
        }
        c.poly(&coast, rgb);
    }
    let t = c.t;
    c.t = t.pre_translate(740., 394.).pre_rotate(16.);
    c.fill(&rounded(-90., -105., 180., 210., 4.), INK, 38);
    c.fill(&rounded(-96., -115., 180., 210., 4.), PAPER, 255);
    for j in 0..6 {
        let y = j as f32 * 35. - 115.;
        c.fill(&rounded(-96., y, 180., 17., 0.), 0xf47654, 255);
    }
    c.t = t;
    c.dot(575., 392., 116., 0x732f30, 83);
    for i in 0..12 {
        let edge = |u: f32| {
            let (s, v) = (TAU * (i as f32 + u) / 12.).sin_cos();
            let r = if u == 0.5 { 112. } else { 120. };
            (548. + v * r, 366. + s * r)
        };
        c.poly(
            &[(548., 366.), edge(0.), edge(0.5), edge(1.)],
            if i % 2 == 0 { 0xea4a51 } else { PAPER },
        );
        c.line(&[(548., 366.), edge(0.)], 2., 0x924851, 92);
    }
    c.dot(548., 366., 12., GOLD, 255);
    // The crab leaves a little mound around its burrow, even while it's away.
    let hole = Location::Beach.trails()[0].anchor;
    c.t = t.pre_translate(hole.x, hole.y).pre_scale(1., 0.75);
    c.dot(0., 4., 24., 0xc77a40, 255);
    c.dot(0., 0., 24., 0xffe5a6, 255);
    c.dot(0., 0., 18., 0xaf602e, 255);
    c.dot(0., 3., 15., 0x5c2a23, 255);
    for i in 0..20 {
        let (y, x) = (i as f32 * 2.4).sin_cos();
        let r = 21. + rng.f32() * 11.;
        c.dot(x * r, y * r, 0.7 + rng.f32() * 1.9, 0xd9873c, 180);
    }
    c.t = t;
    for (x, y) in [
        (863., 327.),
        (73., 130.),
        (1061., 661.),
        (936., 585.),
        (314., 295.),
    ] {
        let pts: Vec<_> = (0..10)
            .map(|j| {
                let (s, v) = (j as f32 * TAU / 10. + x * 0.04_f32).sin_cos();
                let r = if j % 2 == 0 { 33. } else { 13. };
                (x + r * v, y + r * s)
            })
            .collect();
        c.poly(&pts, 0xe56739);
        for &(a, b) in pts.iter().step_by(2) {
            c.dot((a + x) * 0.5, (b + y) * 0.5, 2., GOLD, 255);
        }
    }
}
fn blackboard(c: &mut Canvas, f: &Fonts) {
    for w in [43., 28., 9.] {
        c.stroke(&rounded(0., 79., 1200., 675., 6.), w, 0xcb804b, 196);
    }
    let mut rng = fastrand::Rng::with_seed(30);
    for _ in 0..650 {
        let (x, y) = (rng.f32() * 1200., rng.f32() * 800.);
        c.line(
            &[(x, y), (x + 140., y - 34.)],
            rng.f32() * 16. + 2.,
            PAPER,
            4,
        );
    }
    let t = c.t;
    c.t = t.pre_translate(565., 332.).pre_rotate(-5.);
    c.text(&f.serif, "a² + b² = c²", 0., 0., 39., PAPER, 2.);
    c.line(&[(-123., 32.), (104., 30.)], 3., GOLD, 229);
    c.line(
        &[(-210., -52.), (-210., 77.), (-131., 77.), (-210., -52.)],
        4.,
        PAPER,
        192,
    );
    c.line(&[(-210., 62.), (-195., 62.), (-195., 77.)], 2., PAPER, 203);
    c.t = t;
    c.line(
        &[
            (832., 317.),
            (895., 368.),
            (790., 395.),
            (832., 317.),
            (864., 433.),
            (895., 368.),
        ],
        4.,
        GOLD,
        216,
    );
    for (x, y, a, col) in [
        (584., 593., 17., PAPER),
        (628., 631., 15., 0xf995b7),
        (530., 673., -16., 0x7de1fd),
    ] {
        c.t = t.pre_translate(x, y).pre_rotate(a);
        c.fill(&rounded(-51., -9., 110., 31., 7.), INK, 90);
        c.fill(&rounded(-56., -15., 110., 30., 7.), col, 255);
        c.line(&[(-49., 10.), (47., 10.)], 6., INK, 56);
        c.t = t;
    }
    pencil(c, 909., 413., 83., 0xffc651);
}

const SWEETS: [(f32, f32); 5] = [
    (740., 410.),
    (358., 346.),
    (870., 491.),
    (581., 493.),
    (500., 318.),
];
fn candy(c: &mut Canvas) {
    for j in -4..12 {
        let x = j as f32 * 126.;
        c.line(&[(x, 0.), (x + 492., 800.)], 52., PAPER, 58);
    }
    for (i, (x, y)) in SWEETS.into_iter().enumerate() {
        let hue = [0xe83166, 0x8845bb, 0x0badaa, 0xfa7125, 0x419de9][i];
        let t = c.t;
        c.t = t.pre_translate(x, y).pre_rotate(i as f32 * 41. + 13.);
        for d in [-1., 1.] {
            c.poly(
                &[
                    (d * 30., -15.),
                    (d * 80., -36.),
                    (d * 72., 0.),
                    (d * 80., 36.),
                    (d * 30., 15.),
                ],
                hue,
            );
            c.line(&[(d * 43., 0.), (d * 66., -14.)], 4., PAPER, 128);
        }
        c.dot(4., 8., 51., INK, 84);
        c.dot(0., 0., 51., PAPER, 255);
        rim(c, 0., 0., 49., 4., hue, 255);
        let spiral: Vec<_> = (0..155)
            .map(|j| {
                let (s, v) = (j as f32 * 0.1).sin_cos();
                (j as f32 * 0.28 * v, j as f32 * 0.28 * s)
            })
            .collect();
        c.line(&spiral, 9., hue, 255);
        c.t = t;
    }
}

fn space(c: &mut Canvas) {
    let mut rng = fastrand::Rng::with_seed(123);
    for _ in 0..570 {
        c.dot(
            rng.f32() * 1200.,
            rng.f32() * 800.,
            0.4 + 1.3 * rng.f32(),
            PAPER,
            rng.u8(70..210),
        );
    }
    let t = c.t;
    c.t = t.pre_translate(512., 333.).pre_rotate(-19.);
    c.dot(0., 0., 88., 0x9172d6, 255);
    c.dot(-8., -9., 77., 0xf2827d, 255);
    for (y, w) in [(-51., 51.), (-28., 65.), (11., 67.), (31., 55.)] {
        c.line(&[(-w - 7., y), (w - 7., y)], 11., GOLD, 165);
    }
    c.line(
        &[
            (-85., -16.),
            (-130., -11.),
            (-146., 2.),
            (-116., 18.),
            (-40., 26.),
            (57., 26.),
            (134., 16.),
            (148., 3.),
            (127., -9.),
            (88., -16.),
        ],
        12.,
        GOLD,
        255,
    );
    c.t = t;
    for (x, y, r) in [
        (804., 449., 43.),
        (547., 662., 62.),
        (88., 690., 39.),
        (1060., 162., 30.),
    ] {
        c.dot(x, y, r, 0x47549c, 255);
        c.dot(x - r * 0.1, y - r * 0.1, r * 0.88, 0x76b8da, 255);
        for (dx, dy, k) in [(-0.3, -0.4, 0.23), (0.33, 0.15, 0.18), (-0.32, 0.35, 0.13)] {
            c.dot(x + r * dx, y + r * dy, r * k, 0x4984b8, 255);
        }
    }
    c.t = t.pre_translate(346., 441.).pre_rotate(33.);
    c.poly(
        &[
            (-18., -13.),
            (-44., 21.),
            (-44., 41.),
            (0., 24.),
            (44., 41.),
            (44., 21.),
            (18., -13.),
        ],
        0xe54e53,
    );
    c.fill(&rounded(-24., -44., 48., 77., 19.), PAPER, 255);
    c.poly(&[(-23., -32.), (0., -67.), (23., -32.)], 0xff6249);
    c.dot(0., -9., 16., INK, 255);
    c.dot(0., -9., 11., MINT, 255);
    c.poly(&[(-12., 33.), (0., 65.), (12., 33.)], GOLD);
    c.t = t;
}

pub fn draw(c: &mut Canvas, location: Location, f: &Fonts) {
    use Location::*;
    match location {
        Desktop => desktop(c),
        Dining => dining(c),
        Bedroom => bedroom(c, f),
        Snooker => snooker(c),
        Vinyl => vinyl(c),
        Backseat => backseat(c, f),
        Beach => beach(c),
        Blackboard => blackboard(c, f),
        Candy => candy(c),
        Space => space(c),
    }
}

pub fn animate(s: &mut Scene, location: Location, t: f32) {
    use Location::*;
    let pulse = 0.5 + 0.5 * (t * 2.).sin();
    match location {
        Desktop => {
            s.light(vec2(660., 363.), 11., -94., MINT, 0.68 * pulse);
            let x = 478. + (t * 15.).rem_euclid(184.);
            let p = vec2(x, 284. + 4. * (t * 1.6).sin());
            let a = ((x - 478.).min(662. - x) / 25.).min(1.);
            s.light(p, 9., -94., PAPER, 0.22 * a);
            s.light(p, 3., -93., PAPER, 0.87 * a);
        }
        Dining => {
            for j in 0..3 {
                let u = (t * 0.29 + j as f32 / 3.).rem_euclid(1.);
                let p = vec2(770. + (t * 1.4 + j as f32 * 4.).sin() * 11., 337. - u * 74.);
                s.light(p, 13. + 12. * u, -94., PAPER, 0.4 * (u * TAU * 0.5).sin());
            }
        }
        Bedroom => {
            let p = vec2(900., 356.);
            let tip = p + Vec2::from_angle(t.floor() * TAU / 60.) * 42.;
            streak(s, p, tip, 2., -55., tint(0xdf4142, 0.93));
        }
        Snooker => {
            for (x, y) in [(500., 364.), (609., 398.), (754., 398.), (901., 330.)] {
                let p = vec2(x - 5. + (t * 0.85).sin() * 2., y - 7.);
                s.light(
                    p,
                    10.,
                    -94.,
                    PAPER,
                    0.44 * (0.5 + 0.5 * (x + t * 1.3).cos()),
                );
            }
        }
        Vinyl => {
            let p = vec2(573., 471.);
            let v = Vec2::from_angle(t * 1.9);
            streak(s, p + v * 13., p + v * 25., 5., -14., tint(PAPER, 0.78));
            for x in SPEAKERS {
                s.light(vec2(x, WOOFER_Y), 36., -94., 0xff87b8, 0.28 * pulse);
            }
        }
        Backseat => {
            for x in [895., 981.] {
                s.light(
                    vec2(x - 11. + pulse * 19., 201. + (x - 895.) * 0.23),
                    17.,
                    -94.,
                    0xc1eaff,
                    0.52 * pulse,
                );
            }
        }
        Beach => {
            for i in 0..24 {
                let x = 27. + (i as f32 * 59.) % 270.;
                let y = 580. + (i as f32 * 43.) % 153.;
                let u = t * 1.5 + i as f32;
                let p = vec2(x + u.cos() * 6., y + u.sin() * 3.);
                streak(
                    s,
                    p,
                    p + vec2(10., 4.),
                    2.,
                    66.,
                    tint(PAPER, 0.28 * (1. + u.sin())),
                );
            }
        }
        Blackboard => {
            for j in 0..18 {
                let u = (t * 0.13 + j as f32 * 0.37).rem_euclid(1.);
                let p = vec2(
                    442. + (j as f32 * 61.) % 228. + 8. * (t + u).sin(),
                    357. + u * 43.,
                );
                s.light(p, 2.7, -94., PAPER, 0.51 * (TAU * 0.5 * u).sin());
            }
        }
        Candy => {
            for (x, y) in SWEETS {
                let a = 0.5 + 0.5 * (1.8 * t + x).sin();
                s.light(vec2(x - 16. + a * 5., y - 24.), 17., -94., PAPER, 0.59 * a);
            }
        }
        Space => {
            for (x, y) in [
                (307., 335.),
                (612., 315.),
                (895., 386.),
                (459., 647.),
                (705., 704.),
                (1104., 600.),
                (88., 349.),
            ] {
                let p = vec2(x, y);
                let a = 0.5 + 0.5 * (1.8 * t + x).sin();
                s.light(p, 12., -94., MINT, 0.38 * a);
                s.light(p, 4., -93., PAPER, 0.9 * a);
            }
        }
    }
}
