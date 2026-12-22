use crate::{
    canvas::*,
    music::{Change, Settings},
    racing::models,
    render::Scene,
    solitaire::{art, theme::Theme},
};
use glam::{Vec2, vec2};
use tiny_skia::{FillRule, FilterQuality, Mask, PixmapPaint, Transform};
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

/// Return to the launcher. Keep drawing and pointer bounds together in logical pixels.
pub struct HomeButton(pub Vec2);
pub const HOME: HomeButton = HomeButton(vec2(36., 48.));

impl HomeButton {
    pub fn hit(&self, p: Vec2) -> bool {
        hit(p, self.0.x, self.0.y, 44., 44.)
    }

    pub fn draw(&self, c: &mut Canvas, hot: bool) {
        let p = self.0;
        let face = rounded(p.x - 22., p.y - 22., 44., 44., 22.);
        c.fill(&face, if hot { 0x2b5761 } else { 0x0d2938 }, 244);
        c.stroke(
            &face,
            1.3,
            if hot { GOLD } else { 0xa7ccc5 },
            if hot { 255 } else { 136 },
        );
        for x in [-9., 1.] {
            for y in [-9., 1.] {
                c.fill(&rounded(p.x + x, p.y + y, 8., 8., 1.8), GOLD, 255);
            }
        }
    }
}

const TILE_W: f32 = 210.;
const TILE_H: f32 = 220.;
const SCALE: f32 = TILE_W / 484.;
fn tile_scale(i: usize) -> f32 {
    if i < 5 { 1. } else { 0.84 }
}
fn tile(i: usize) -> Vec2 {
    if i < 5 {
        vec2(138. + 231. * i as f32, 154.)
    } else {
        vec2(120. + 192. * (i - 5) as f32, 406.)
    }
}

pub fn other_row(i: usize) -> usize {
    let row = if i < 5 {
        5..crate::Arcade::GAMES.len()
    } else {
        0..5
    };
    row.min_by_key(|&j| (tile(i).x - tile(j).x).abs() as u32)
        .unwrap()
}

pub fn choice(pos: Vec2) -> Option<usize> {
    (0..crate::Arcade::GAMES.len()).find(|&i| {
        let p = tile(i);
        let scale = tile_scale(i);
        hit(
            pos,
            p.x,
            p.y + TILE_H * scale * 0.5,
            TILE_W * scale,
            TILE_H * scale,
        )
    })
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
pub fn draw(gpu: &crate::Gpu, music: Settings) {
    let f = &gpu.fonts;
    // Games replace the circuit texture on entry. In the launcher it holds
    // transparent selection frames, so changing tiles needs only one quad.
    let mut highlights = Canvas::new(1200, 800, 2);
    let mut c = Canvas::new(1200, 800, 2);
    background(&mut c);
    crate::about::button(&mut c, f, "GitHub source    ", 140., 64., 172., false);
    c.line(&[(196., 69.), (206., 59.)], 1.8, MINT, 255);
    c.line(&[(197., 59.), (206., 59.), (206., 68.)], 1.8, MINT, 255);
    crate::about::button(&mut c, f, "About", 1085., 64., 122., false);
    c.text(
        &f.sans,
        concat!("Build ", env!("MOONRIDGE_BUILD")),
        140.,
        105.,
        14.,
        MUTED,
        0.5,
    );
    let base = c.t;
    c.t = base
        .pre_translate(600., -3.)
        .pre_scale(0.76, 0.76)
        .pre_translate(-600., 0.);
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
    c.t = base;
    for i in 0..crate::Arcade::GAMES.len() {
        let Vec2 { x, y } = tile(i);
        let k = tile_scale(i);
        c.t = base
            .pre_translate(x, y)
            .pre_scale(k, k)
            .pre_translate(-x, -y);
        highlights.t = c.t;
        let edge = [
            MINT, GOLD, 0xff96dd, 0xb8ef85, 0x79ccff, 0xff887e, 0x68eaff, 0xc5a1ff, 0xffad64,
            0xbfef67, 0x65ffe6,
        ][i];
        let frame = rounded(x - TILE_W / 2., y, TILE_W, TILE_H, 18.);
        c.fill(
            &rounded(x - TILE_W / 2., y + 7., TILE_W, TILE_H, 18.),
            0x08142a,
            156,
        );
        let colors = [
            [0x132848, 0x24788a, 0x65c9b3],
            [0xd74951, 0xff8846, 0xffcf72],
            [0x111539, 0x4a257d, 0xdd549d],
            [0x42c0cb, 0xffebb0, 0x75b865],
            [0x142a53, 0x17788f, 0x30bdc2],
            [0x130e46, 0x9224a6, 0xff598d],
            [0x101936, 0x543589, 0xef6097],
            [0x080c20, 0x141542, 0x342963],
            [0x1c0c2d, 0x4f173d, 0x270c2b],
            [0x3293bc, 0x31aebb, 0x11618f],
            [0x138b98, 0x0a4d70, 0x112344],
        ][i];
        c.gradient(
            &frame,
            y,
            y + 152.,
            &[(0., colors[0]), (0.65, colors[1]), (1., colors[2])],
        );
        let t = c.t;
        c.t = t
            .pre_translate(x, y + 151.)
            .pre_scale(SCALE, 0.35)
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
            crate::cabinets::volt::marquee(&mut c, x);
        } else if i == 6 {
            for i in -4..=4 {
                let d = i as f32 * 26.;
                c.line(&[(x + d, 367.), (x + 2.28 * d, 525.)], 3., 0xe588ff, 140);
            }
            for y in [375., 390., 415., 452., 502.] {
                c.line(&[(x - 235., y), (x + 235., y)], 3., 0xe588ff, 140);
            }
        } else if i == 7 {
            for j in 0..63 {
                c.dot(
                    x - 220. + (j * 83 % 436) as f32,
                    136. + (j * 113 % 380) as f32,
                    2.,
                    PAPER,
                    195,
                );
            }
            let orbit = tiny_skia::PathBuilder::from_circle(x + 108., 305., 110.).unwrap();
            c.stroke(&orbit, 3., 0x907eff, 120);
            for j in -2..=2 {
                let dy = j as f32 * 40.;
                let dx = (110. * 110. - dy * dy).sqrt();
                c.line(
                    &[(x + 108. - dx, 305. + dy), (x + 108. + dx, 305. + dy)],
                    2.,
                    0x907eff,
                    98,
                );
            }
        } else if i == 8 {
            for j in -6..=6 {
                let dy = j as f32 * 11.;
                let dx = (72. * 72. - dy * dy).sqrt();
                c.line(
                    &[(x + 111. - dx, 251. + dy), (x + 111. + dx, 251. + dy)],
                    4.,
                    0xffab53,
                    218,
                );
            }
            for d in [-1., 1.] {
                let at = |u: f32, v| (x + u * d, v);
                c.line(
                    &[at(239., 291.), at(70., 517.), at(239., 401.)],
                    4.,
                    0xff9544,
                    235,
                );
                c.line(
                    &[at(239., 291.), at(194., 438.), at(70., 517.)],
                    2.,
                    0xff5368,
                    225,
                );
            }
            c.line(&[(x - 229., 517.), (x + 229., 517.)], 5., 0xff632a, 255);
        } else if i == 10 {
            crate::reef::marquee(&mut c, f, x);
        } else {
            for i in 0..45 {
                let u = x - 213. + (i * 73 % 405) as f32;
                let v = 153. + (i * 89 % 365) as f32;
                c.line(&[(u, v), (u + 25., v)], 3., 0xb3fff7, 116);
            }
            for side in [-1., 1.] {
                let px = x + 202. * side;
                for j in 0..3 {
                    let py = 420. + j as f32 * 32.;
                    c.fill(&rounded(px - 35., py, 70., 30., 3.), 0xd9894c, 255);
                    c.line(
                        &[(px - 31., py + 4.), (px + 31., py + 4.)],
                        3.,
                        0xffcc82,
                        255,
                    );
                }
                c.dot(px, 441., 15., 0x67354a, 255);
                c.dot(px, 436., 12., 0xffd793, 255);
            }
        }
        c.t = t;
        c.fill(
            &rounded(x - TILE_W / 2., y + 151., TILE_W, 69., 18.),
            INK,
            255,
        );
        c.fill(
            &rounded(x - TILE_W / 2., y + 151., TILE_W, 32., 0.),
            INK,
            255,
        );
        let title = if i == 10 {
            "Reef Sweep"
        } else if i < 7 {
            [
                "Solitaire",
                "Pocket Rally",
                "Nova Patrol",
                "Acorn Ascent",
                "Puddle Dash",
                crate::cabinets::Kind::Volt.title(),
                "Prism Break",
            ][i]
        } else {
            crate::cabinets::Kind::ALL[i - 7].title()
        };
        c.text(&f.serif, title, x, y + 175., 22., PAPER, -0.55);
        let genre = [
            "KLONDIKE",
            "TOY RACING",
            "SPACE SHOOTER",
            "PLATFORMER",
            "CROSSING",
            "JET SHOOTER",
            "BRICK BREAKER",
            "SPACE MINING",
            "RESCUE FLIGHT",
            "HARBOUR TOW",
            "MINE PUZZLE",
        ][i];
        let players = if i == 1 { "1–4 PLAYERS" } else { "1 PLAYER" };
        c.text(
            &f.sans,
            &format!("{genre}  /  {players}"),
            x,
            y + 202.,
            10.,
            edge,
            0.32,
        );
        for (layer, width, border, badge, digit) in [
            (&mut c, 1.8, 0x7c95b6, INK, PAPER),
            (&mut highlights, 4., edge, edge, INK),
        ] {
            layer.stroke(&frame, width, border, 255);
            layer.dot(x - 82., y + 23., 15., badge, 255);
            layer.text(
                &f.sans,
                ["1", "2", "3", "4", "5", "6", "7", "8", "9", "C", "M"][i],
                x - 82.,
                y + 23.,
                16.,
                digit,
                0.,
            );
        }
    }
    c.t = base;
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
        "In any game    ·    0  Music on / off    ·    − / +  Volume    ·    M  Effects    ·    F3  FPS",
        600.,
        764.,
        14.,
        MUTED,
        0.,
    );
    gpu.overlay(&c.img);
    gpu.circuit(&highlights.img);
}

pub fn starlight(s: &mut Scene, t: f32, garage: bool) {
    let mut rng = fastrand::Rng::with_seed(327);
    for i in 0..48 {
        let u = i as f32;
        let p = vec2(18. + rng.f32() * 1160., 15. + rng.f32() * 193.);
        if (!garage && p.y > 143.)
            || (p.x - 600.).abs() < 225.
            || garage
                && (hit(p, HOME.0.x, HOME.0.y, 68., 68.)
                    || hit(p, 1060., 68., 152., 65.)
                    || hit(p, 969., 169., 240., 65.)
                    || hit(p, 367., 169., 190., 48.)
                    || hit(p, 600., 68., 780., 54.))
        {
            continue;
        }
        let pulse = (0.5 + 0.5 * (t * (1.2 + (u % 3.) * 0.3) + u).sin()).powi(3);
        s.light(p, 9., -96., GOLD, pulse * 0.24);
        s.light(p, 3., -95., PAPER, pulse * 0.93);
    }
}

fn night_sky(s: &mut Scene, t: f32) {
    s.aurora(t);
    starlight(s, t, false);
    for (start, offset) in [(vec2(378., 40.), 0.), (vec2(1150., 55.), 6.)] {
        let u = (t + offset) % 12. / 1.55;
        if u < 1. {
            let p = start + vec2(-266., 88.) * u;
            let glow = (u * std::f32::consts::PI).sin();
            for j in 0..24 {
                let v = j as f32 / 24.;
                let a = p + vec2(85., -40.) * v;
                crate::model::streak(
                    s,
                    a,
                    a + vec2(3.6, -1.7),
                    2. * (1. - v),
                    -60.,
                    crate::model::color(MINT, glow * (1. - v).powi(2)),
                );
            }
            s.light(p, 12., -90., MINT, 0.29 * glow);
            s.light(p, 4., -89., PAPER, glow);
        }
    }
}

pub fn scene(w: u32, h: u32, t: f32, selected: usize) -> Scene {
    let mut scene = Scene::arcade(w, h, false);
    let center = tile(selected) + vec2(0., TILE_H * 0.5 * tile_scale(selected));
    scene.circuit_piece(
        center,
        vec2(TILE_W + 8., TILE_H + 8.) * tile_scale(selected),
    );
    night_sky(&mut scene, t);
    for i in 1..crate::Arcade::GAMES.len() {
        let Vec2 { x, y } = tile(i);
        let scale = match i {
            2 => 0.81,
            3..=4 | 6 | 7 => 0.92,
            _ => 1.,
        };
        scene.thumbnail(
            vec2(x, y + 76. * tile_scale(i)),
            scale * tile_scale(i),
            |s| match i {
                1 => models::vehicle(
                    s,
                    0,
                    0,
                    vec2(x, 406.),
                    0.54 + 0.09 * (1.4 * t).sin(),
                    5.8 * SCALE,
                    t,
                ),
                2 => crate::shooter::attract(s, x, t),
                3 => crate::climb::attract(s, x, t),
                4 => crate::crossing::attract(s, x, t),
                5 => crate::cabinets::volt::attract(s, x, t),
                10 => (),
                6 => crate::prism::attract(s, x, t),
                _ => crate::cabinets::attract(s, crate::cabinets::Kind::ALL[i - 7], x, t),
            },
        );
    }
    scene
}

#[cfg(test)]
mod tests {
    use crate::{climb, crossing, prism, shooter, solitaire};
    use glam::vec2;
    use winit::keyboard::KeyCode;

    #[test]
    fn all_tiles_are_distinct_and_fit_the_launcher() {
        for i in 0..crate::Arcade::GAMES.len() {
            let tile = super::tile(i);
            for x in [-103., 0., 103.] {
                for y in [3., 110., 217.] {
                    let p = tile + vec2(x, y) * super::tile_scale(i);
                    assert_eq!(super::choice(p), Some(i));
                    assert!(super::music_button(p).is_none());
                }
            }
        }
        assert_eq!(super::choice(vec2(595., 670.)), None);
        for t in [0., 1., 3., 12.] {
            assert!(super::scene(1200, 800, t, 0).fits_vertex_buffer());
        }
    }
    #[test]
    fn home_pauses_play_and_respects_modal_input() {
        let home = vec2(36., 48.);
        let mut patrol = shooter::Patrol::preview("battle", 1, None);
        patrol.pointer(vec2(120., 45.));
        assert!(!patrol.interactive());
        patrol.pointer(home);
        assert!(patrol.interactive() && patrol.mouse(true) && patrol.paused());

        let mut climb = climb::Climb::preview("ascent", 1, Some(0.2));
        climb.pointer(home);
        assert!(climb.interactive() && climb.click() && climb.paused());

        let mut puddle = crossing::Crossing::preview("crossing", 1, 0.2);
        puddle.pointer(home);
        assert!(puddle.interactive() && puddle.click() && puddle.paused());

        let mut prism = prism::Prism::preview(false, 1, None);
        prism.key(KeyCode::Space, true);
        prism.pointer(vec2(1120., 719.));
        assert!(!prism.interactive());
        prism.pointer(vec2(1055., 719.));
        assert!(prism.interactive() && prism.click() && prism.paused());

        let mut initials = shooter::Patrol::preview("initials", 1, None);
        initials.pointer(home);
        assert!(!initials.mouse(true));
        assert!(initials.board.visible());

        let mut cards = solitaire::preview(&[]);
        use solitaire::play::Button;
        assert!(solitaire::ui::button_at(&cards, home) == Some(Button::Arcade));
        cards.command(Button::Settings);
        assert!(solitaire::ui::button_at(&cards, home).is_none());
    }
}
