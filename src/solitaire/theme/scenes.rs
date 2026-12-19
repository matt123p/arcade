//! Back illustrations and motion layers, in 100 × 140 card units.
use super::*;

pub(super) fn back(theme: Theme) -> Pixmap {
    let mut p = Canvas::new(100, 140, 3);
    match theme {
        Night => crate::solitaire::art::back(&mut p),
        Easter => easter(&mut p),
        Xmas => xmas(&mut p),
        Summer => summer(&mut p),
        Winter => winter(&mut p),
        Morning => morning(&mut p),
        Day => day(&mut p),
        Evening => evening(&mut p),
        Holiday => holiday(&mut p),
        Cars => cars(&mut p),
        Boats => boats(&mut p),
        Planes => planes(&mut p),
    }
    if theme != Night {
        let ink = theme.palette().black;
        p.stroke(&rounded(0., 0., 100., 140., 8.), 5., WHITE, 255);
        p.stroke(&rounded(4., 4., 92., 132., 5.), 2.9, ink, 255);
        p.stroke(&rounded(5., 5., 90., 130., 4.), 0.8, GOLD, 255);
        for (x, y) in [(8., 8.), (92., 8.), (92., 132.), (8., 132.)] {
            p.star(x, y, 2.7, WHITE);
        }
    }
    p.img
}

// Pixel positions are shared with the static illustration. Independent
// silhouettes can travel without moving the background behind them.
pub(super) fn motion_layer(theme: Theme) -> Pixmap {
    let mut p = Canvas::new(100, 140, 3);
    match theme {
        Easter => {
            // Closed eyes replace the two open eyes during the blink.
            for x in [40., 60.] {
                p.dot(x, 71., 3.7, WHITE, 255);
                p.line(
                    &[(x - 2.6, 71.), (x, 72.4), (x + 2.6, 71.)],
                    1.5,
                    0x392644,
                    255,
                );
            }
        }
        Xmas => {
            // Each lamp carries a phase and rate in its red and green channels.
            // Alpha describes its lens, rays and surrounding halo.
            for (i, (x, y)) in BULBS
                .into_iter()
                .chain([(50., 28.), (27., 16.), (73., 16.)])
                .enumerate()
            {
                let phase = (i * 97 % 256) as u32;
                let rate = [2, 3, 4, 2, 4, 3, 3, 2, 3, 2, 2, 3][i];
                let code = (phase << 16) | ((rate * 50) << 8);
                for (r, a) in [(5., 26), (4., 47), (3., 72), (2.35, 175), (1.5, 255)] {
                    p.dot(x, y, r, code, a);
                }
                p.star(x, y, 5.7, code);
            }
        }
        Summer => {
            // A small striped bee above the sunflower heads.
            for x in [24., 28.] {
                ellipse(&mut p, x, 46., 2.2, 3.2, WHITE);
            }
            ellipse(&mut p, 26., 50., 4.7, 3.2, 0x533724);
            for x in [24., 27.] {
                p.line(&[(x, 48.), (x, 52.)], 1.6, 0xffcb28, 255);
            }
            p.dot(30., 50., 1.75, INK, 255);
        }
        Winter => {
            for x in [42., 63.] {
                glow(&mut p, x, 84., 0xffca68);
            }
        }
        Morning => birds(&mut p, 29., 31., 0x753951),
        Day => balloon(&mut p, 52., 50., 1.22 * 20.),
        Evening => {
            for (x, y) in [(17., 72.), (38., 65.), (49., 52.), (72., 69.)] {
                glow(&mut p, x, y, GOLD);
            }
            ripples(&mut p, 90., 117., GOLD);
        }
        Night => {
            glints(
                &mut p,
                &[(22., 32.), (76., 22.), (83., 46.), (36., 17.), (15., 51.)],
                WHITE,
            );
            for i in 0..9 {
                let y = 85. + 2.7 * i as f32;
                let w = 9. - 0.8 * i as f32;
                p.line(&[(50. - w, y), (50. + w, y)], 1.25, 0xffefc6, 225);
            }
        }
        Holiday => ripples(&mut p, 114., 126., WHITE),
        Cars => {
            glow(&mut p, 83., 84., GOLD);
            glow(&mut p, 16., 84., 0xff6a37);
        }
        Boats => ripples(&mut p, 92., 126., 0xe3fdff),
        Planes => glow(&mut p, 42., 91., 0xff8d65),
    }
    p.img
}

fn glow(p: &mut Canvas, x: f32, y: f32, c: u32) {
    for (r, a) in [(5., 27), (3.5, 64), (2.2, 133), (1.2, 210)] {
        p.dot(x, y, r, c, a);
    }
}

fn glints(p: &mut Canvas, pts: &[(f32, f32)], color: u32) {
    for &(x, y) in pts {
        p.dot(x, y, 5., color, 36);
        p.star(x, y, 5.5, color);
        p.dot(x, y, 1.35, WHITE, 255);
    }
}

fn ripples(p: &mut Canvas, start: f32, end: f32, c: u32) {
    for i in 0..14 {
        let x = 12. + (i * 37 % 68) as f32;
        let y = start + (end - start) * i as f32 / 14.;
        p.line(&[(x, y), (x + 3. + (i % 4) as f32 * 2., y)], 1.25, c, 215);
    }
}

fn sky(p: &mut Canvas, top: u32, base: u32, y: f32) {
    p.gradient(
        &rounded(0., 0., 100., 140., 0.),
        0.,
        y,
        &[(0., top), (1., base)],
    );
}

fn ground(p: &mut Canvas, y: f32, c: u32) {
    p.fill(&rounded(0., y, 100., 140. - y, 0.), c, 255);
}

fn cloud(p: &mut Canvas, x: f32, y: f32, s: f32, c: u32) {
    ellipse(p, x, y, 21. * s, 3.4 * s, c);
    ellipse(p, x - 6. * s, y - 2. * s, 9. * s, 5. * s, c);
    p.dot(x + 2. * s, y - 5. * s, 7. * s, c, 255);
    p.dot(x + 10. * s, y - 2. * s, 5. * s, c, 255);
}

fn flags(p: &mut Canvas, colors: &[u32]) {
    let mut prev = (3., 9.);
    for i in 1..=10 {
        let x = 3. + i as f32 * 9.4;
        let y = 14. - 5. * ((x - 50.) / 47.).powi(2);
        p.line(&[prev, (x, y)], 0.85, WHITE, 230);
        p.poly(
            &[prev, (x - 4.7, y + 7.), (x, y)],
            colors[(i - 1) % colors.len()],
        );
        prev = (x, y);
    }
}

fn birds(p: &mut Canvas, x: f32, y: f32, c: u32) {
    for (dx, dy, s) in [(0., 0., 1.), (10., -6., 0.66), (-8., 8., 0.53)] {
        let x = x + dx;
        let y = y + dy;
        p.line(
            &[
                (x - 5. * s, y - 2. * s),
                (x - 2. * s, y - 1.6 * s),
                (x, y),
                (x + 2. * s, y - 2. * s),
                (x + 6. * s, y - 3. * s),
            ],
            1.25 * s,
            c,
            245,
        );
    }
}

fn easter(p: &mut Canvas) {
    sky(p, 0x8966bf, 0xffdbcf, 87.);
    flags(p, &[0xffc257, 0xff849c, 0x96ebcb, WHITE]);
    cloud(p, 10., 51., 0.95, 0xffefe7);
    cloud(p, 88., 38., 0.65, 0xffefe7);
    ellipse(p, 10., 97., 82., 33., 0x7ec596);
    ellipse(p, 85., 103., 76., 31., 0x429978);
    ground(p, 104., 0x33795d);
    for (x, rot) in [(39., -13.), (61., 13.)] {
        let t = p.t;
        p.t = t.pre_translate(x, 51.).pre_rotate(rot);
        ellipse(p, 0., 0., 7.4, 24., WHITE);
        ellipse(p, 0., -1., 3.7, 18., 0xf3a3b8);
        p.t = t;
    }
    ellipse(p, 50., 100., 23., 25., 0xf8e6dd);
    ellipse(p, 50., 73., 25., 21., WHITE);
    for x in [40., 60.] {
        p.dot(x, 71., 2.55, 0x392644, 255);
        p.dot(x + 0.55, 70.3, 0.8, WHITE, 255);
        ellipse(p, x + (x - 50.) * 0.55, 77., 4., 2.7, 0xffb8bb);
    }
    p.poly(&[(47., 75.), (53., 75.), (50., 78.)], 0xc45b73);
    p.line(
        &[(46., 79.), (48., 80.), (50., 78.), (52., 80.), (54., 79.)],
        0.95,
        0x542b4c,
        255,
    );
    egg(p, 23., 106., 11., 0xd98fe6, 0xffdc81);
    egg(p, 76., 108., 13., 0x5bbbd1, 0xffedba);
    egg(p, 48., 106., 15., 0xf67395, 0xffdd6b);
    for x in [34., 62.] {
        ellipse(p, x, 99., 5., 7., WHITE);
    }
    ellipse(p, 50., 138., 89., 20., 0x286959);
    for (x, y) in [(14., 121.), (31., 126.), (68., 125.), (86., 120.)] {
        flower(p, x, y, 5., WHITE, 0xffaf31);
    }
}

const BULBS: [(f32, f32); 9] = [
    (46., 50.),
    (56., 56.),
    (38., 66.),
    (53., 72.),
    (65., 75.),
    (31., 84.),
    (44., 91.),
    (58., 95.),
    (72., 94.),
];

fn xmas(p: &mut Canvas) {
    sky(p, 0x061f32, 0x30887b, 120.);
    snow(p, 110.);
    flags(p, &[0xd33839, GOLD, 0x0a7056]);
    ellipse(p, 50., 130., 85., 27., 0xfde9cd);
    for x in [14., 88.] {
        p.tree(x, 110., 52., 22., 0x144346);
    }
    p.fill(&rounded(45., 94., 10., 22., 0.), 0x66381b, 255);
    for (y, w) in [(107., 35.), (86., 28.), (68., 21.), (52., 14.)] {
        p.poly(
            &[
                (50. - w, y),
                (50., y - 1.6 * w),
                (50. + w, y),
                (50., y + 4.),
            ],
            0x093f35,
        );
        p.poly(
            &[
                (50. - w, y - 3.),
                (50., y - 1.6 * w),
                (50. + w, y - 3.),
                (50., y + 1.),
            ],
            0x118359,
        );
    }
    for (x, y, r) in [(38., 56., 26.), (34., 70., 35.), (24., 88., 50.)] {
        p.line(
            &[(x, y - 6.), (x + r * 0.45, y + 2.), (x + r, y + 6.)],
            1.,
            0xffce6d,
            230,
        );
    }
    for (i, (x, y)) in BULBS.into_iter().enumerate() {
        p.dot(x, y, 2.7, if i % 2 == 0 { 0xef3947 } else { 0xffba21 }, 255);
        p.dot(x - 0.5, y - 1., 0.85, WHITE, 255);
    }
    p.star(50., 28., 10., 0xffd248);
    for (x, y, w, c) in [
        (26., 107., 18., 0xc52437),
        (64., 110., 16., 0xed5335),
        (45., 114., 13., 0x13576c),
    ] {
        p.fill(&rounded(x - w / 2., y, w, 14., 1.), c, 255);
        p.line(&[(x, y), (x, y + 13.)], 3., GOLD, 255);
        p.line(
            &[(x - w / 2., y + 3.), (x + w / 2., y + 3.)],
            1.3,
            GOLD,
            255,
        );
    }
}

fn summer(p: &mut Canvas) {
    sky(p, 0x0599bf, 0xffed96, 91.);
    sun(p, 66., 35., 13., 0xffe476);
    cloud(p, 15., 26., 0.9, WHITE);
    cloud(p, 90., 50., 0.82, WHITE);
    ellipse(p, 11., 104., 101., 34., 0x8caf35);
    ellipse(p, 96., 116., 89., 42., 0x4a863c);
    ground(p, 110., 0x135e47);
    for (x, y, r) in [
        (19., 84., 12.),
        (80., 100., 15.),
        (44., 73., 22.),
        (27., 115., 16.),
        (63., 111., 14.),
    ] {
        p.line(&[(x, y), (x - 2., 139.)], 3.4, 0x21622b, 255);
        p.poly(
            &[
                (x, y + r + 10.),
                (x + r, y + r),
                (x + r * 0.7, y + r + 10.),
                (x, y + r + 13.),
            ],
            0x80b93c,
        );
        flower(p, x, y, r, 0xf18e12, 0x754222);
        flower(p, x, y, r * 0.89, 0xffd836, 0x74361d);
        for i in 0..9 {
            let (u, v) = (TAU * i as f32 / 9.).sin_cos();
            p.dot(
                x + r * 0.255 * u,
                y + r * 0.255 * v,
                r * 0.045,
                0xd89236,
                255,
            );
        }
    }
}

fn snow(p: &mut Canvas, bottom: f32) {
    let mut rng = fastrand::Rng::with_seed(87);
    for _ in 0..70 {
        p.dot(
            5. + 90. * rng.f32(),
            7. + bottom * rng.f32(),
            0.3 + rng.f32() * 0.7,
            WHITE,
            196,
        );
    }
}

fn winter(p: &mut Canvas) {
    sky(p, 0x273d79, 0xa2d6e6, 85.);
    p.dot(69., 33., 14., 0xfaffee, 255);
    // Distant snow remains a fine speckle behind the moving flakes.
    snow(p, 82.);
    snowflake(p, 27., 21., 8., 0xc7f6ff);
    p.poly(
        &[
            (0., 65.),
            (33., 33.),
            (63., 66.),
            (84., 46.),
            (100., 69.),
            (100., 108.),
            (0., 108.),
        ],
        0x719fc8,
    );
    p.poly(
        &[
            (14., 51.),
            (33., 33.),
            (50., 52.),
            (33., 41.),
            (29., 48.),
            (27., 44.),
        ],
        0xedf6ff,
    );
    ground(p, 90., 0xcbe6f4);
    for (x, h) in [(9., 47.), (23., 56.), (80., 46.), (94., 54.)] {
        p.tree(x, 104., h, 28., 0x164474);
    }
    p.fill(&rounded(32., 75., 40., 26., 0.), 0x793f39, 255);
    p.fill(&rounded(60., 58., 6., 15., 0.), 0x643b35, 255);
    p.poly(&[(23., 77.), (51., 52.), (79., 77.)], 0x352e44);
    p.line(&[(24., 75.), (51., 52.), (78., 75.)], 5., 0xffffff, 255);
    p.fill(&rounded(49., 81., 7., 20., 1.), INK, 255);
    for x in [42., 63.] {
        p.fill(&rounded(x - 4., 80., 8., 9., 0.), 0xffb644, 255);
        p.line(&[(x, 80.), (x, 89.)], 1., 0x62393a, 255);
        p.line(&[(x - 4., 84.), (x + 4., 84.)], 1., 0x62393a, 255);
    }
    ellipse(p, 12., 126., 85., 30., 0xf5ffff);
    ellipse(p, 95., 139., 78., 32., 0x92bcdd);
    for (x, y, h) in [(15., 125., 50.), (28., 132., 32.), (85., 124., 45.)] {
        p.tree(x, y, h, 23., 0x103461);
    }
}

fn morning(p: &mut Canvas) {
    sky(p, 0xbf5775, 0xffde85, 66.);
    sun(p, 51., 55., 19., 0xfff0bb);
    for (i, col) in [0xed9865, 0xc7665c, 0x914764, 0x673b60, 0x302c50]
        .into_iter()
        .enumerate()
    {
        let y = 50. + i as f32 * 14.;
        let mut points = vec![(0., 140.)];
        for j in 0..=10 {
            let x = j as f32 * 10.;
            points.push((
                x,
                y + (x * 0.073 + i as f32 * 2.).sin() * 9. + (x * 0.22).sin() * 3.,
            ));
        }
        points.push((100., 140.));
        p.poly(&points, col);
    }

    for x in [9., 16., 25., 33., 79., 89., 96.] {
        p.tree(x, 138., 29. + (x - 50.).abs() * 0.81, 18., 0x241f3f);
    }
}

fn day(p: &mut Canvas) {
    sky(p, 0x1468b7, 0x6edafa, 92.);
    cloud(p, 17., 22., 0.88, WHITE);
    cloud(p, 88., 31., 0.85, WHITE);
    cloud(p, 10., 70., 1.2, WHITE);
    cloud(p, 85., 89., 1., WHITE);
    ellipse(p, 13., 126., 93., 30., 0x8fc955);
    ellipse(p, 91., 131., 70., 30., 0x32855e);
    for x in [17., 22., 84., 89.] {
        p.tree(x, 116., 16., 8., 0x0c5d50);
    }
    ellipse(p, 0., 141., 104., 29., 0x176353);

    balloon(p, 18., 85., 6.8);
}

fn evening(p: &mut Canvas) {
    sky(p, 0x352365, 0xff836c, 66.);
    for (x, y) in [(17., 24.), (84., 38.), (45., 13.), (31., 32.), (69., 17.)] {
        p.star(x, y, 2.35, GOLD);
    }
    skyline(p, 50., 60., 1.1);
    p.gradient(
        &rounded(0., 87., 100., 53., 0.),
        87.,
        140.,
        &[(0., 0xce5073), (1., 0x232657)],
    );
    for i in 0..24 {
        let y = 88. + i as f32 * 1.9;
        let x = 63. + (i as f32 * 5.).sin() * 4.;
        let w = 17. - i as f32 * 0.52;
        p.line(&[(x - w, y), (x + w, y)], 1., 0xffb764, 175);
    }
    for x in [0., 95.] {
        p.tree(x, 138., 68., 36., 0x181838);
    }
    p.poly(&[(0., 109.), (90., 140.), (0., 140.)], 0x161732);
}

fn holiday(p: &mut Canvas) {
    sky(p, 0xff7978, 0xffda86, 72.);
    p.dot(66., 48., 18., 0xfff3c4, 255);
    birds(p, 68., 28., 0x99444d);
    ground(p, 68., 0x009798);
    ground(p, 82., 0x11bab6);
    ripples(p, 69., 96., 0xb8f9da);
    ellipse(p, 18., 93., 43., 19., 0x16745a);
    ellipse(p, 5., 103., 68., 23., 0xffe295);
    palm(p, 29., 83., 1.24);
    palm(p, 47., 86., 0.79);
    p.poly(
        &[
            (0., 88.),
            (92., 114.),
            (100., 115.),
            (100., 140.),
            (0., 140.),
        ],
        0x02a7ae,
    );
    p.line(&[(0., 89.), (92., 115.)], 2., WHITE, 255);
    for x in [7., 86.] {
        flower(p, x, 129., 10., 0xff6971, 0xffc73d);
    }
}

fn cars(p: &mut Canvas) {
    sky(p, 0xe15147, 0xffbf6a, 78.);
    p.dot(56., 47., 19., 0xffedb2, 255);
    p.poly(
        &[
            (0., 55.),
            (18., 53.),
            (21., 44.),
            (32., 44.),
            (34., 61.),
            (62., 65.),
            (73., 49.),
            (78., 51.),
            (80., 41.),
            (98., 39.),
            (100., 89.),
            (0., 89.),
        ],
        0xb54034,
    );
    ground(p, 74., 0x81363d);
    ground(p, 89., 0x302a40);
    p.line(&[(0., 90.), (100., 90.)], 2.2, 0xffc36a, 255);
    for x in [8., 45., 82.] {
        p.line(&[(x, 110.), (x + 21., 110.)], 2.4, 0xffcf7b, 255);
    }
    car(p, 50., 91., 1.);
    for y in [6., 122.] {
        for i in 0..15 {
            for j in 0..2 {
                p.fill(
                    &rounded(5. + i as f32 * 6., y + 6. * j as f32, 6., 6., 0.),
                    if (i + j) % 2 == 0 { 0xfff6df } else { INK },
                    255,
                );
            }
        }
    }
}

fn boats(p: &mut Canvas) {
    sky(p, 0x2368a9, 0x9ce1eb, 81.);
    flags(p, &[0xe23837, WHITE, 0x173860]);
    cloud(p, 8., 43., 1.1, WHITE);
    cloud(p, 91., 59., 1.1, WHITE);
    birds(p, 72., 35., INK);
    p.poly(
        &[
            (0., 78.),
            (33., 69.),
            (62., 77.),
            (100., 61.),
            (100., 96.),
            (0., 96.),
        ],
        0x238c89,
    );
    ground(p, 78., 0x1a649e);
    sail(p, 50., 87., 1.21);
    for (i, c) in [0x098eaf, 0x126aa0, 0x164d86, 0x17365b]
        .into_iter()
        .enumerate()
    {
        let y = 93. + i as f32 * 11.;
        for j in 0..6 {
            let x = j as f32 * 23. - 13.;
            ellipse(p, x, y + (x * 0.2 + i as f32).cos() * 2., 23., 10., c);
            p.line(&[(x, y - 7.), (x + 8., y - 7.)], 0.9, 0xb5eef1, 200);
        }
        ground(p, y + 2., c);
    }
}

fn planes(p: &mut Canvas) {
    sky(p, 0x25387a, 0x55b7eb, 92.);
    p.dot(71., 33., 14., 0xffddb0, 255);
    cloud(p, 9., 46., 1.25, 0xd6f4fd);
    for y in [51., 55.] {
        p.line(&[(0., y), (100., y - 42.)], 1.25, WHITE, 105);
    }
    for y in [71., 75.] {
        p.line(&[(0., y + 9.), (32., y)], 1.5, WHITE, 145);
    }
    jet(p, 51., 66., 1.03, 0xfff7ed);
    for (i, c) in [0xffe5d5, 0xfef9ee, 0x8dc6e7, 0x528dc3]
        .into_iter()
        .enumerate()
    {
        let y = 104. + i as f32 * 11.;
        for j in 0..4 {
            cloud(
                p,
                j as f32 * 36. - 6.,
                y + 3. * (i as f32 + j as f32).cos(),
                1.27,
                c,
            );
        }
        ground(p, y, c);
    }
}
