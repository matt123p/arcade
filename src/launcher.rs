use crate::{
    canvas::*,
    music::{Change, Settings},
    racing::models,
    render::Scene,
    solitaire::{art, theme::Theme},
};
use glam::{Vec2, vec2};
use tiny_skia::{FillRule, FilterQuality, Mask, Pixmap, PixmapPaint, Transform};
pub const PAPER: u32 = 0xfffae8;
pub const GOLD: u32 = 0xffda80;
pub const MINT: u32 = 0x69eed7;
pub const MUTED: u32 = 0xbacbe2;
pub const INK: u32 = 0x101f37;

pub fn background(c: &mut Canvas) {
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        0.,
        800.,
        &[(0., 0x0c1933), (0.64, 0x253d5c), (1., 0x11233e)],
    );
    let mut rng = fastrand::Rng::with_seed(302);
    for _ in 0..180 {
        let (x, y) = (rng.f32() * 1200., rng.f32() * 760.);
        if x < 390. || x > 810. || y > 202. {
            c.dot(x, y, rng.f32() * 1.3 + 0.4, PAPER, rng.u8(30..138));
        }
    }
    for (x, y, s) in [
        (136., 114., 6.),
        (310., 73., 4.),
        (1029., 59., 5.),
        (906., 156., 4.),
        (57., 491., 5.),
        (1148., 331., 7.),
    ] {
        c.star(x, y, s, GOLD);
    }
    for side in [1., -1.] {
        let t = c.t;
        if side < 0. {
            c.t = t.pre_translate(1200., 0.).pre_scale(-1., 1.);
        }
        c.poly(
            &[
                (0., 572.),
                (220., 728.),
                (310., 676.),
                (570., 800.),
                (0., 800.),
            ],
            0x172e4b,
        );
        c.poly(&[(0., 678.), (100., 634.), (434., 800.), (0., 800.)], INK);
        for x in (0..380).step_by(15) {
            let x = x as f32;
            c.tree(
                x,
                810.,
                (170. - x * 0.45) * rng.f32().max(0.35),
                58.,
                0x0b192e,
            );
        }
        c.t = t;
    }
}
pub fn hit(pos: Vec2, x: f32, y: f32, w: f32, h: f32) -> bool {
    (pos - vec2(x, y)).abs().cmple(vec2(w, h) * 0.5).all()
}

const CENTRES: [f32; 7] = [96., 264., 432., 600., 768., 936., 1104.];
const SCALE: f32 = 156. / 484.;
pub fn choice(pos: Vec2) -> Option<usize> {
    CENTRES.iter().position(|&x| hit(pos, x, 435., 156., 332.))
}

fn cards(c: &mut Canvas, f: &Fonts, x: f32) {
    for (dx, dy, angle, id) in [(-84., 20., -18., 0), (84., 20., 18., 25), (0., 0., -3., 26)] {
        let mut image = art::card_art(f, id, Theme::Night);
        let mut mask = Mask::new(300, 420).unwrap();
        mask.fill_path(
            &rounded(0., 0., 100., 140., 7.),
            FillRule::Winding,
            true,
            Transform::from_scale(3., 3.),
        );
        image.apply_mask(&mask);
        let t = c.t;
        c.t = t
            .pre_translate(x + dx, 362. + dy)
            .pre_rotate(angle)
            .pre_scale(1.39, 1.39);
        c.fill(&rounded(-49., -64., 100., 140., 7.), 0x031128, 98);
        c.img.draw_pixmap(
            0,
            0,
            image.as_ref(),
            &PixmapPaint {
                quality: FilterQuality::Bilinear,
                ..Default::default()
            },
            c.t.pre_scale(1. / 3., 1. / 3.).pre_translate(-150., -210.),
            None,
        );
        c.t = t;
    }
}

pub fn checker(c: &mut Canvas, x: f32, y: f32, cols: usize, rows: usize, cell: f32, color: u32) {
    for i in 0..cols {
        for j in 0..rows {
            if (i + j) % 2 == 0 {
                c.fill(
                    &rounded(x + i as f32 * cell, y + j as f32 * cell, cell, cell, 0.),
                    color,
                    255,
                );
            }
        }
    }
}

const MUSIC_BUTTONS: [(f32, f32, Change); 3] = [
    (490., 150., Change::Toggle),
    (595., 42., Change::Lower),
    (762., 42., Change::Raise),
];
pub fn music_button(p: Vec2) -> Option<Change> {
    MUSIC_BUTTONS
        .into_iter()
        .find(|&(x, w, _)| hit(p, x, 670., w, 44.))
        .map(|(_, _, action)| action)
}
pub fn draw(f: &Fonts, selected: usize, music: Settings) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    background(&mut c);
    crate::about::button(&mut c, f, "About", 1085., 64., 122., false);
    c.dot(601., 54., 19., GOLD, 255);
    c.poly(
        &[
            (554., 76.),
            (585., 38.),
            (606., 62.),
            (622., 47.),
            (648., 76.),
        ],
        0x101d37,
    );
    c.line(&[(554., 76.), (585., 38.), (616., 76.)], 3., GOLD, 255);
    c.line(&[(606., 62.), (622., 47.), (648., 76.)], 3., GOLD, 255);
    c.star(638., 35., 6., GOLD);
    c.text(&f.serif, "Moonridge", 600., 123., 50., PAPER, -1.);
    c.text(&f.sans, "ARCADE", 600., 173., 16., GOLD, 7.);
    for side in [-1., 1.] {
        c.line(
            &[(600. + side * 87., 173.), (600. + side * 159., 173.)],
            1.,
            GOLD,
            142,
        );
    }
    for (i, &x) in CENTRES.iter().enumerate() {
        let edge = [MINT, GOLD, 0xff96dd, 0xb8ef85, 0x79ccff, 0xff887e, 0x68eaff][i];
        let hot = selected == i;
        let frame = rounded(x - 78., 269., 156., 332., 18.);
        c.fill(&rounded(x - 78., 281., 156., 332., 18.), 0x08142a, 156);
        let colors = if i == 0 {
            [0x132848, 0x24788a, 0x65c9b3]
        } else if i == 1 {
            [0xd74951, 0xff8846, 0xffcf72]
        } else if i == 2 {
            [0x111539, 0x4a257d, 0xdd549d]
        } else if i == 3 {
            [0x42c0cb, 0xffebb0, 0x75b865]
        } else if i == 4 {
            [0x142a53, 0x17788f, 0x30bdc2]
        } else if i == 5 {
            [0x443ba0, 0xfc665b, 0xffc563]
        } else {
            [0x101936, 0x543589, 0xef6097]
        };
        c.gradient(
            &frame,
            210.,
            505.,
            &[(0., colors[0]), (0.65, colors[1]), (1., colors[2])],
        );
        let t = c.t;
        c.t = t
            .pre_translate(x, 464.)
            .pre_scale(SCALE, SCALE)
            .pre_translate(-x, -525.);
        let left = x - 242.;
        if i == 0 {
            c.dot(x - 136., 302., 44., 0xffe3a0, 255);
            for (u, v) in [
                (-45., 258.),
                (-206., 331.),
                (166., 252.),
                (96., 276.),
                (210., 323.),
            ] {
                c.star(x + u, v, 5., 0xffefbd);
            }
            for side in [-1., 1.] {
                c.poly(
                    &[
                        (x, 507.),
                        (x + side * 170., 337.),
                        (x + side * 242., 408.),
                        (x + side * 242., 525.),
                        (x, 525.),
                    ],
                    0x19536a,
                );
                for k in 0..7 {
                    c.tree(
                        x + side * (126. + 16. * k as f32),
                        530.,
                        85. + ((k * 47) % 70) as f32,
                        45.,
                        0x10374d,
                    );
                }
            }
            cards(&mut c, f, x);
        } else if i == 1 {
            c.dot(x + 110., 326., 89., 0xffdd89, 255);
            for j in 0..7 {
                let y = 340. + j as f32 * 10.;
                c.line(&[(x + 15., y), (x + 208., y)], j as f32 + 1., 0xff9854, 255);
            }
            c.poly(
                &[
                    (left, 393.),
                    (left + 70., 340.),
                    (x, 420.),
                    (x + 150., 364.),
                    (x + 242., 400.),
                    (x + 242., 548.),
                    (left, 548.),
                ],
                0xb14a56,
            );
            c.poly(
                &[
                    (left, 425.),
                    (x + 242., 380.),
                    (x + 242., 560.),
                    (left, 560.),
                ],
                0x383958,
            );
            c.line(&[(left + 5., 438.), (x + 237., 394.)], 6., GOLD, 255);
            for j in 0..5 {
                let a = j as f32 * 98.;
                c.line(
                    &[
                        (left + a + 5., 510. - a * 0.09),
                        (left + a + 74., 504. - a * 0.09),
                    ],
                    7.,
                    PAPER,
                    220,
                );
            }
            checker(&mut c, left + 28., 243., 10, 3, 12., PAPER);
        } else if i == 2 {
            crate::shooter::marquee(&mut c, x);
        } else if i == 3 {
            crate::climb::marquee(&mut c, x);
        } else if i == 4 {
            crate::crossing::marquee(&mut c, x);
        } else if i == 5 {
            crate::gt::marquee(&mut c, x);
        } else {
            for i in -4..=4 {
                let d = i as f32 * 26.;
                c.line(&[(x + d, 367.), (x + 2.28 * d, 525.)], 3., 0xe588ff, 140);
            }
            for y in [375., 390., 415., 452., 502.] {
                c.line(&[(x - 235., y), (x + 235., y)], 3., 0xe588ff, 140);
            }
        }
        c.t = t;
        c.fill(&rounded(x - 78., 462., 156., 139., 18.), INK, 255);
        c.fill(&rounded(x - 78., 462., 156., 68., 0.), INK, 255);
        c.text(
            &f.serif,
            [
                "Solitaire",
                "Pocket Rally",
                "Nova Patrol",
                "Acorn Ascent",
                "Puddle Dash",
                "Sunset GT",
                "Prism Break",
            ][i],
            x,
            511.,
            18.5,
            PAPER,
            -0.65,
        );
        c.text(
            &f.sans,
            [
                "KLONDIKE  /  1 PLAYER",
                "TOY RACING  /  1–4 PLAYERS",
                "SPACE SHOOTER  /  1 PLAYER",
                "PLATFORMER  /  1 PLAYER",
                "CROSSING  /  1 PLAYER",
                "DRIFT RACING  /  1 PLAYER",
                "BRICK BREAKER  /  1 PLAYER",
            ][i],
            x,
            560.,
            9.,
            edge,
            0.18,
        );
        c.stroke(
            &frame,
            if hot { 4. } else { 1.8 },
            if hot { edge } else { 0x7c95b6 },
            255,
        );
        c.dot(x - 55., 294., 16., if hot { edge } else { INK }, 255);
        c.text(
            &f.sans,
            &(i + 1).to_string(),
            x - 55.,
            294.,
            16.,
            if hot { INK } else { PAPER },
            0.,
        );
    }
    let accent = if music.volume() == 0 { MUTED } else { MINT };
    for (x, w, _) in MUSIC_BUTTONS {
        let rect = rounded(x - w / 2., 648., w, 44., 13.);
        c.fill(&rect, INK, 250);
        c.stroke(&rect, 1.3, accent, 175);
    }
    // Draw the note here so the control also works with fonts without music glyphs.
    c.dot(437., 676., 4.6, accent, 255);
    c.line(
        &[(441., 676.), (441., 662.), (449., 660.), (449., 674.)],
        2.4,
        accent,
        255,
    );
    c.dot(445., 674., 4.6, accent, 255);
    if music.volume() == 0 {
        c.line(&[(433., 660.), (452., 679.)], 2.5, PAPER, 255);
    }
    c.text(
        &f.sans,
        &format!("Music {}", music.label()),
        503.,
        670.,
        16.,
        PAPER,
        0.,
    );
    for x in [595., 762.] {
        c.line(&[(x - 6., 670.), (x + 6., 670.)], 2.4, PAPER, 255);
    }
    c.line(&[(762., 664.), (762., 676.)], 2.4, PAPER, 255);
    for i in 0..10 {
        c.fill(
            &rounded(629. + i as f32 * 10., 662., 7., 16., 2.),
            if i < music.volume() / 10 {
                MINT
            } else {
                0x506384
            },
            255,
        );
    }
    c.text(
        &f.sans,
        "Click a game to play    ·    Arrow keys to choose    ·    Return to launch",
        600.,
        730.,
        17.,
        MUTED,
        0.,
    );
    c.text(
        &f.sans,
        "In any game    ·    0  Music on / off    ·    − / +  Volume    ·    M  Effects",
        600.,
        764.,
        14.,
        MUTED,
        0.,
    );
    c.img
}

pub fn scene(w: u32, h: u32, t: f32) -> Scene {
    let mut scene = Scene::arcade(w, h, false);
    models::vehicle(
        &mut scene,
        0,
        0,
        vec2(CENTRES[1], 406.),
        0.54 + 0.09 * (1.4 * t).sin(),
        6.35 * SCALE,
        t,
    );
    crate::shooter::attract(&mut scene, CENTRES[2], t);
    crate::climb::attract(&mut scene, CENTRES[3], t);
    crate::crossing::attract(&mut scene, CENTRES[4], t);
    crate::gt::attract(&mut scene, CENTRES[5], t);
    crate::prism::attract(&mut scene, CENTRES[6], t);
    scene
}
