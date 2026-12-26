//! Screen-printed scenes. Draw once with the cabinet, before the live inserts.
//! Keep the high values and hard white reflections for raised hardware.
use super::*;
use crate::canvas::path;

pub(super) fn paint(c: &mut Canvas, f: &Fonts, table: &game::Table) {
    scene(c, f, table);
    // Keep the playfield subdued under the hardware. The backglass uses full colour.
    c.fill(&rounded(0., 82., 402., 543., 0.), table.ink, 94);
}

pub(super) fn scene(c: &mut Canvas, f: &Fonts, table: &game::Table) {
    use Special::*;
    let base = table.ink;
    let sky = match table.special {
        Multiball => 0xed5270,
        UpperFlipper => 0x1590a4,
        Vault => 0xe07945,
        Flower => 0x509d80,
        Ice => 0x7768c4,
        Portals => 0x6135b3,
        Gravity => 0xa64b97,
        Magnet => 0x405db1,
        Drift => 0xe18162,
        SlowMotion => 0xb25b39,
    };
    let deck = rounded(0., 82., 402., 543., 0.);
    c.gradient(
        &deck,
        82.,
        625.,
        &[(0., base), (0.38, sky), (0.78, base), (1., base)],
    );
    match table.special {
        Multiball => speedway(c),
        UpperFlipper => reef(c),
        Vault => canyon(c),
        Flower => grove(c),
        Ice => summit(c),
        Portals => space(c),
        Gravity => castle(c),
        Magnet => storm(c),
        Drift => dunes(c),
        SlowMotion => clock(c, f),
    }
}
fn stars(c: &mut Canvas, col: u32) {
    for i in 0..100 {
        let x = 10. + (i * 97 % 380) as f32;
        let y = 92. + (i * i * 31 % 327) as f32;
        if i % 11 == 0 {
            c.star(x, y, 7., col);
        } else {
            c.dot(x, y, 1.4, col, 170);
        }
    }
}
fn sun(c: &mut Canvas, x: f32, y: f32, radius: f32, bottom: u32) {
    c.gradient(
        &PathBuilder::from_circle(x, y, radius).unwrap(),
        y - radius,
        y + radius,
        &[(0., 0xffdf97), (1., bottom)],
    );
}
fn skyline(c: &mut Canvas, floor: f32, lights: u32) {
    for j in 0..20 {
        let x = j as f32 * 20.;
        let h = 20. + (j * 71 % 93) as f32;
        c.fill(&rounded(x, floor - h, 20., h, 0.), DARK, 255);
        for i in 0..(h / 9.) as usize {
            if (j + i) % 3 != 1 {
                c.line(
                    &[
                        (x + 4., floor - h + 5. + i as f32 * 9.),
                        (x + 12., floor - h + 5. + i as f32 * 9.),
                    ],
                    3.,
                    lights,
                    152,
                );
            }
        }
    }
}
fn speedway(c: &mut Canvas) {
    sun(c, 200., 255., 96., 0xff4263);
    for j in 0..6 {
        let y = 233. + 14. * j as f32;
        c.line(&[(103., y), (297., y)], 2. + j as f32, 0xc94b72, 255);
    }
    skyline(c, 332., 0xff87b4);
    // The highway vanishes behind the windscreen.
    c.poly(
        &[
            (0., 492.),
            (166., 326.),
            (234., 326.),
            (400., 492.),
            (200., 540.),
        ],
        DARK,
    );
    for d in [-1., 1.] {
        let x = |u: f32| 200. + d * u;
        for k in [0., 12.] {
            c.line(
                &[(x(32. + k), 328.), (x(174. + k), 488.)],
                4.,
                0xff734a,
                210,
            );
        }
        c.fill(&rounded(x(85.) - 13., 406., 26., 45., 6.), DARK, 255);
        c.poly(
            &[
                (200., 342.),
                (x(54.), 342.),
                (x(79.), 377.),
                (x(105.), 389.),
                (x(99.), 432.),
                (200., 432.),
            ],
            0xf54172,
        );
        c.poly(
            &[(200., 349.), (x(51.), 349.), (x(68.), 375.), (200., 375.)],
            0x321746,
        );
        c.poly(
            &[(200., 378.), (x(68.), 378.), (x(89.), 389.), (200., 389.)],
            0xff897d,
        );
        c.poly(
            &[(200., 397.), (x(104.), 391.), (x(99.), 419.), (200., 419.)],
            DARK,
        );
        for i in [54., 80.] {
            c.line(&[(x(i), 405.), (x(i + 15.), 404.)], 9., 0xffdf93, 255);
        }
        c.line(&[(x(5.), 427.), (x(93.), 427.)], 3., 0xffbf73, 230);
    }
    c.poly(
        &[(173., 351.), (190., 351.), (171., 373.), (151., 373.)],
        0x8156aa,
    );
}
fn reef(c: &mut Canvas) {
    for x in [91., 121., 246., 297.] {
        c.fill(
            &path(&[(x, 89.), (x + 20., 89.), (x + 91., 435.)], true),
            0x99fff5,
            55,
        );
    }
    for i in 0..25 {
        let x = 20. + (i * 113 % 355) as f32;
        let y = 117. + (i * 29 % 320) as f32;
        c.stroke(
            &PathBuilder::from_circle(x, y, 4. + (i % 4) as f32 * 2.).unwrap(),
            1.5,
            0xa7ffed,
            133,
        );
    }
    // A humpback whale trailing a school of orange reef fish.
    let mut whale = PathBuilder::new();
    whale.move_to(45., 319.);
    whale.cubic_to(83., 181., 250., 313., 310., 164.);
    whale.quad_to(257., 175., 246., 122.);
    whale.quad_to(292., 124., 314., 149.);
    whale.quad_to(312., 106., 360., 93.);
    whale.quad_to(363., 144., 327., 164.);
    whale.cubic_to(297., 323., 170., 367., 77., 347.);
    whale.close();
    c.fill(&whale.finish().unwrap(), 0x063359, 255);
    let mut belly = PathBuilder::new();
    belly.move_to(45., 319.);
    belly.quad_to(113., 342., 224., 302.);
    belly.quad_to(130., 399., 45., 319.);
    c.fill(&belly.finish().unwrap(), 0x76d8c8, 255);
    c.poly(
        &[(135., 302.), (190., 313.), (212., 365.), (159., 341.)],
        0x12547d,
    );
    c.dot(89., 302., 6., 0x63ddd0, 255);
    c.dot(88., 303., 3., DARK, 255);
    for (x, y) in [
        (115., 188.),
        (156., 173.),
        (167., 211.),
        (314., 441.),
        (276., 472.),
        (81., 426.),
    ] {
        c.poly(
            &[
                (x - 17., y - 10.),
                (x + 3., y + 7.),
                (x + 18., y),
                (x + 3., y - 7.),
                (x - 17., y + 10.),
            ],
            0xff9871,
        );
        c.dot(x + 8., y - 1., 1.6, DARK, 255);
    }
    for j in 0..14 {
        let x = 14. + j as f32 * 28.;
        let y = 466. - (j * 41 % 80) as f32;
        c.line(&[(x, 498.), (x - 6., y + 30.), (x, y)], 8., 0x042a42, 225);
        c.line(
            &[(x - 5., y + 37.), (x + 10., y + 23.), (x + 12., y + 10.)],
            6.,
            0x042a42,
            225,
        );
    }
}
fn canyon(c: &mut Canvas) {
    sun(c, 191., 203., 83., 0xff8e50);
    for d in [-1., 1.] {
        let x = |u: f32| 200. + u * d;
        c.poly(
            &[
                (200., 336.),
                (x(48.), 264.),
                (x(64.), 181.),
                (x(82.), 181.),
                (x(89.), 156.),
                (x(126.), 156.),
                (x(131.), 246.),
                (x(200.), 212.),
                (x(200.), 402.),
                (200., 389.),
            ],
            0x8b3542,
        );
        c.poly(
            &[
                (x(82.), 181.),
                (x(89.), 156.),
                (x(126.), 156.),
                (x(118.), 237.),
                (x(140.), 291.),
                (x(91.), 261.),
            ],
            0x482136,
        );
        c.poly(
            &[
                (x(200.), 309.),
                (x(89.), 346.),
                (200., 442.),
                (x(200.), 488.),
            ],
            0x321a36,
        );
        let y = if d < 0. { 253. } else { 318. };
        let trunk = x(145.);
        c.line(&[(trunk, 442.), (trunk, y)], 16., DARK, 255);
        for dir in [-1., 1.] {
            let k = trunk + dir * 29.;
            c.line(
                &[(trunk, y + 72.), (k, y + 56.), (k, y + 31. + dir * 13.)],
                12.,
                DARK,
                255,
            );
        }
    }
    for (x, y) in [(159., 167.), (205., 151.), (223., 186.)] {
        c.line(
            &[(x - 14., y - 6.), (x, y), (x + 14., y - 6.)],
            4.,
            0x632842,
            255,
        );
    }
}
fn grove(c: &mut Canvas) {
    sun(c, 220., 196., 92., 0xfb8878);
    for (x, y, w) in [(107., 260., 50.), (222., 172., 76.), (323., 271., 48.)] {
        c.line(&[(x, y - 38.), (x, 391.)], 5., DARK, 255);
        for i in 0..3 {
            let r = w + 10. * i as f32;
            let y = y + 45. * i as f32;
            c.fill(
                &rounded(x - r * 0.53, y + 20., r * 1.06, 46., 0.),
                DARK,
                255,
            );
            for j in -2..=2 {
                c.line(
                    &[(x + j as f32 * 13., y + 28.), (x + j as f32 * 13., y + 40.)],
                    6.,
                    0xff9870,
                    255,
                );
            }
            c.poly(
                &[
                    (x - r, y + 10.),
                    (x - r * 0.59, y + 12.),
                    (x, y - 18.),
                    (x + r * 0.59, y + 12.),
                    (x + r, y + 10.),
                    (x + r * 0.66, y + 25.),
                    (x - r * 0.66, y + 25.),
                ],
                0x0b2632,
            );
        }
    }
    for (x, y) in [(40., 171.), (111., 258.), (277., 255.), (350., 178.)] {
        c.line(&[(x, 84.), (x, y + 50.)], 3., DARK, 190);
        c.fill(&rounded(x - 19., y - 24., 38., 53., 16.), 0xff5e52, 255);
        for i in -1..=1 {
            c.line(
                &[
                    (x - 16., y + 2. + i as f32 * 11.),
                    (x + 16., y + 2. + i as f32 * 11.),
                ],
                5.,
                0xffb464,
                255,
            );
        }
    }
    for j in 0..42 {
        c.dot(
            10. + (j * 71 % 380) as f32,
            325. + (j * 43 % 167) as f32,
            2.8,
            0xc6f070,
            193,
        );
    }
}
fn summit(c: &mut Canvas) {
    stars(c, 0xcedeef);
    sun(c, 281., 169., 58., 0xf3a4ce);
    for (x, y, r) in [(77., 218., 74.), (327., 238., 72.), (183., 126., 165.)] {
        let h = 398. - y;
        c.poly(&[(x - r, 398.), (x, y), (x + r, 398.)], 0x548cc4);
        c.poly(
            &[
                (x, y),
                (x + r, 398.),
                (x - 20., 398.),
                (x + 15., y + h * 0.55),
            ],
            0x233874,
        );
        c.poly(
            &[
                (x - r * 0.42, y + h * 0.42),
                (x, y),
                (x + r * 0.51, y + h * 0.51),
                (x + 15., y + h * 0.26),
                (x - 12., y + h * 0.45),
                (x - 20., y + h * 0.29),
            ],
            0xb0def5,
        );
    }
    for i in 0..30 {
        let x = 10. + i as f32 * 13.;
        let y = 336. + (i * 37 % 57) as f32;
        for j in 0..3 {
            let r = 10. + j as f32 * 4.;
            let y = y + j as f32 * 20.;
            c.poly(&[(x - r, y + 39.), (x, y), (x + r, y + 39.)], 0x0d234e);
        }
    }
}
fn space(c: &mut Canvas) {
    stars(c, 0xcab5ff);
    // A tilted ring passes behind the planet on the far side.
    let orbit = |c: &mut Canvas, sign: f32| {
        for (r, w, col) in [(174., 9., 0xab85ff), (157., 4., 0xffb799)] {
            let pts: Vec<_> = (0..=48)
                .map(|i| {
                    let dir = Vec2::from_angle(i as f32 * TAU / 96.);
                    (
                        200. + dir.x * r,
                        371. - dir.x * 53. + dir.y * sign * r * 0.25,
                    )
                })
                .collect();
            c.line(&pts, w, col, 255);
        }
    };
    orbit(c, -1.);
    c.gradient(
        &PathBuilder::from_circle(200., 371., 101.).unwrap(),
        270.,
        472.,
        &[(0., 0xff90c2), (0.42, 0x995cda), (1., 0x231046)],
    );
    c.dot(219., 386., 80., 0x311660, 122);
    orbit(c, 1.);
    // A little rocket climbing out of orbit.
    let old = c.t;
    c.t = old.pre_translate(222., 167.).pre_rotate(39.);
    c.poly(&[(-10., 24.), (0., 109.), (10., 24.)], 0xff826a);
    c.poly(
        &[
            (-27., 35.),
            (-21., 8.),
            (0., -14.),
            (21., 8.),
            (27., 35.),
            (0., 22.),
        ],
        0xf363a7,
    );
    c.poly(
        &[(-11., 30.), (-16., -8.), (0., -47.), (16., -8.), (11., 30.)],
        0xc5c7ff,
    );
    c.dot(0., -4., 10., 0x382468, 255);
    c.dot(-2., -7., 4., 0x65d4df, 255);
    c.t = old;
}
fn castle(c: &mut Canvas) {
    stars(c, 0xffb7dd);
    sun(c, 196., 282., 124., 0xd785ed);
    for (x, y, r) in [
        (80., 302., 26.),
        (320., 284., 28.),
        (147., 250., 31.),
        (253., 221., 32.),
        (202., 177., 33.),
    ] {
        c.fill(&rounded(x - r, y, r * 2., 418. - y, 0.), 0x201136, 255);
        c.poly(
            &[(x - r - 11., y + 8.), (x, y - 67.), (x + r + 11., y + 8.)],
            0x411b5b,
        );
        c.line(&[(x, y - 65.), (x, y - 89.)], 3., 0x251641, 255);
        c.poly(&[(x, y - 89.), (x + 34., y - 81.), (x, y - 74.)], 0xff609e);
        for i in -1..=1 {
            c.line(
                &[(x + 14. * i as f32, y + 25.), (x + 14. * i as f32, y + 47.)],
                6.,
                0xffc05e,
                240,
            );
        }
    }
    c.poly(
        &[
            (0., 336.),
            (141., 398.),
            (239., 409.),
            (400., 344.),
            (400., 466.),
            (0., 455.),
        ],
        0x17102f,
    );
    c.fill(&rounded(173., 337., 54., 95., 27.), 0x934689, 255);
    c.poly(
        &[(174., 399.), (226., 399.), (278., 489.), (114., 489.)],
        0x934689,
    );
    for i in 0..6 {
        let w = 27. + i as f32 * 9.;
        let y = 404. + i as f32 * 15.;
        c.line(&[(201. - w, y), (199. + w, y)], 5., 0x3b1b50, 225);
    }
}
fn storm(c: &mut Canvas) {
    stars(c, 0x86baf5);
    skyline(c, 460., 0xffcf5d);
    for (x, y) in [(54., 248.), (346., 216.)] {
        c.poly(&[(x - 29., 432.), (x, y), (x + 29., 432.)], DARK);
        for i in 0..6 {
            let y = y + 17. * i as f32;
            c.line(&[(x - 21., y), (x + 21., y)], 8., 0x60a8e1, 204);
        }
        c.dot(x, y - 19., 24., 0x6b91f2, 225);
        c.line(
            &[
                (x, y - 19.),
                (x * 0.7 + 60., y - 52.),
                (x * 0.6 + 80., y - 14.),
                (200., 201.),
            ],
            5.,
            0x90cfff,
            230,
        );
    }
    c.gradient(
        &path(
            &[
                (230., 128.),
                (133., 306.),
                (194., 290.),
                (142., 453.),
                (277., 238.),
                (218., 255.),
            ],
            true,
        ),
        125.,
        455.,
        &[(0., 0xff9d46), (0.55, 0xffdf72), (1., 0xff8643)],
    );
}
fn dunes(c: &mut Canvas) {
    sun(c, 144., 220., 112., 0xff8c69);
    for (x, y, r) in [(270., 182., 128.), (132., 233., 113.)] {
        c.poly(&[(x - r, 365.), (x, y), (x + r, 365.)], 0xd47455);
        c.poly(&[(x - r, 365.), (x, y), (x - 25., 365.)], 0x612b4a);
    }
    for (j, col) in [0xb74d53, 0x82314c, 0x401c3c].into_iter().enumerate() {
        let mut dune: Vec<_> = (0..=40)
            .map(|i| {
                let x = i as f32 * 10.;
                (
                    x,
                    349. + j as f32 * 50. + (x * 0.017 + j as f32 * 2.).sin() * 31.,
                )
            })
            .collect();
        dune.extend([(400., 499.), (0., 499.)]);
        c.poly(&dune, col);
    }
    for (x, y) in [(70., 336.), (220., 310.), (335., 368.)] {
        let mut trunk = vec![];
        for i in 0..=10 {
            let t = i as f32 / 10.;
            trunk.push((x + 19. * t * t, y + t * 105.));
        }
        c.line(&trunk, 8., DARK, 255);
        for sign in [-1., 1.] {
            for (len, rise) in [(58., 13.), (48., -7.), (31., -28.)] {
                c.poly(
                    &[
                        (x, y),
                        (x + sign * len * 0.55, y - rise - 15.),
                        (x + sign * len, y - rise + 8.),
                        (x + sign * len * 0.55, y - rise - 2.),
                    ],
                    DARK,
                );
            }
        }
    }
}
fn clock(c: &mut Canvas, f: &Fonts) {
    for (x, y, r) in [
        (107., 164., 56.),
        (269., 171., 74.),
        (65., 365., 47.),
        (326., 339., 51.),
    ] {
        for i in 0..16 {
            let d = Vec2::from_angle(i as f32 * TAU / 16.);
            c.line(
                &[
                    (x + d.x * r * 0.73, y + d.y * r * 0.73),
                    (x + d.x * r, y + d.y * r),
                ],
                14.,
                0x411d2b,
                255,
            );
        }
        circle(c, x, y, r * 0.71, 17., 0x411d2b);
        circle(c, x, y, r * 0.71, 2., 0xd67343);
    }
    let center = vec2(200., 346.);
    c.dot(200., 346., 126., 0x351d33, 255);
    circle(c, 200., 346., 119., 6., 0xe49351);
    circle(c, 200., 346., 80., 2., 0xe49351);
    for (i, label) in [
        "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "I", "II",
    ]
    .into_iter()
    .enumerate()
    {
        let p = center + Vec2::from_angle(i as f32 * TAU / 12.) * 99.;
        c.text(&f.serif, label, p.x, p.y, 19., 0xffbf78, 0.);
    }
    for end in [vec2(148., 312.), vec2(262., 286.)] {
        let u = (end - center).normalize().perp() * 7.;
        c.poly(
            &[
                center,
                center.lerp(end, 0.63) + u,
                end,
                center.lerp(end, 0.63) - u,
            ]
            .map(|p| (p.x, p.y)),
            0xe5954d,
        );
    }
}
