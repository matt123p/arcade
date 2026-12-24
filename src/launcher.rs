use crate::{
    canvas::*,
    music::{Change, Settings},
    render::Scene,
    solitaire::{art, theme::Theme},
};
use glam::{Vec2, vec2};
use tiny_skia::{FillRule, FilterQuality, Mask, PixmapPaint, Transform};
pub const SOURCE_CENTER: Vec2 = vec2(110., 60.);
pub const SOURCE_SIZE: f32 = 48.;
pub const PAPER: u32 = 0xfffae8;
pub const GOLD: u32 = 0xffda80;
pub const MINT: u32 = 0x69eed7;
pub const MUTED: u32 = 0xbacbe2;
pub const INK: u32 = 0x101f37;

const PINK: u32 = 0xff70af;
const VIOLET: u32 = 0x9a83ff;
const NIGHT: u32 = 0x100e26;

pub fn background(c: &mut Canvas) {
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        0.,
        800.,
        &[
            (0., 0x26194b),
            (0.24, NIGHT),
            (0.72, 0x12112e),
            (1., 0x30205b),
        ],
    );
    for y in (8..640).step_by(16) {
        for x in (8..1200).step_by(16) {
            c.dot(x as f32, y as f32, 1.15, VIOLET, 47);
        }
    }
    // Perspective floor, fading into the back of the cabinet shelf.
    for i in -16..=16 {
        let x = i as f32;
        c.line(
            &[(600. + x * 41., 634.), (600. + x * 101., 800.)],
            1.3,
            VIOLET,
            54,
        );
    }
    for y in [634., 645., 659., 678., 704., 740., 790.] {
        c.line(&[(0., y), (1200., y)], 1.3, VIOLET, 54);
    }
    c.fill(&rounded(266., 718., 668., 46., 23.), NIGHT, 229);
}

// Each row of a letter is a seven-bit mask. Draw the extrusion before the face
// so adjoining pixels form a solid stroke at any display scale.
fn marquee(c: &mut Canvas) {
    const A: [u8; 7] = [28, 54, 99, 99, 127, 99, 99];
    const LETTERS: [[u8; 7]; 10] = [
        [127, 127, 28, 28, 28, 28, 28],
        [126, 126, 24, 24, 24, 126, 126],
        [99, 115, 123, 127, 111, 103, 99],
        [99, 99, 54, 28, 28, 28, 28],
        A,
        [126, 99, 99, 126, 120, 108, 102],
        [62, 99, 96, 96, 96, 99, 62],
        A,
        [124, 102, 99, 99, 99, 102, 124],
        [127, 96, 96, 126, 96, 96, 127],
    ];
    for (i, letter) in LETTERS.iter().enumerate() {
        let x = 374. + 44. * i as f32 + if i >= 4 { 18. } else { 0. };
        let (top, mid, base, shadow) = if i < 4 {
            (0xfff9cf, 0xffdf72, 0xffb340, 0xba4268)
        } else {
            (0xe6fff9, 0x70ffe1, 0x35d7ea, 0x5556ce)
        };
        for (dy, expand) in [(8., 2.), (5., 0.), (0., 0.)] {
            for (row, bits) in letter.iter().enumerate() {
                let color = if expand > 0. {
                    0x080720
                } else if dy > 0. {
                    shadow
                } else {
                    [top, mid, mid, mid, base, base, base][row]
                };
                for col in 0..7 {
                    if bits & (64 >> col) != 0 {
                        c.fill(
                            &rounded(
                                x + col as f32 * 5.5 - expand,
                                41. + row as f32 * 8. + dy - expand,
                                5.5 + 2. * expand,
                                8. + 2. * expand,
                                0.,
                            ),
                            color,
                            255,
                        );
                    }
                }
            }
        }
    }
}

// A pair of tabletop arcade cabinets flank the music controls.
fn cabinet(c: &mut Canvas, x: f32, y: f32, trim: u32, side: u32) {
    let t = c.t;
    c.t = t.pre_translate(x, y);
    let block = |c: &mut Canvas, u: f32, v: f32, w: f32, h: f32, col| {
        c.fill(&rounded(u, v, w, h, 0.), col, 255)
    };
    let dark = 0x090922;
    block(c, -44., 107., 88., 6., dark);
    block(c, -36., 6., 72., 101., dark);
    block(c, -40., 0., 80., 24., side);
    block(c, -40., 0., 80., 19., trim);
    block(c, -34., 5., 68., 9., dark);
    for i in 0..5 {
        block(c, -27. + i as f32 * 12., 7., 6., 5., 0x594057);
    }
    for dx in [-36., 30.] {
        block(c, dx, 24., 6., 42., trim);
    }
    block(c, -26., 27., 52., 32., 0x252153);
    block(c, -40., 66., 80., 13., trim);
    block(c, -40., 79., 80., 5., side);
    block(c, -24., 60., 4., 9., PAPER);
    block(c, -27., 55., 10., 9., 0xff536e);
    block(c, -25., 56., 4., 3., PAPER);
    block(c, 9., 62., 8., 5., GOLD);
    block(c, 22., 62., 8., 5., PINK);
    block(c, -30., 84., 60., 20., side);
    block(c, -8., 88., 16., 13., dark);
    block(c, -4., 91., 8., 3., GOLD);
    c.t = t;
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
        arcade_mark(c, p, 1.);
    }
}

fn arcade_mark(c: &mut Canvas, center: Vec2, scale: f32) {
    for x in [-9., 1.] {
        for y in [-9., 1.] {
            let origin = center + vec2(x, y) * scale;
            c.fill(
                &rounded(origin.x, origin.y, 8. * scale, 8. * scale, 1.8 * scale),
                GOLD,
                255,
            );
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn icon(scale: u32) -> tiny_skia::Pixmap {
    let mut icon = Canvas::new(128, 128, scale);
    cabinet(&mut icon, 64., 7., MINT, 0x236ba2);
    // Freeze the launcher's animated lights with a wider smile for small icons.
    for (i, light) in [0xb57548, GOLD, PAPER, GOLD, 0xb57548]
        .into_iter()
        .enumerate()
    {
        icon.fill(&rounded(37. + i as f32 * 12., 14., 6., 5., 0.), light, 255);
    }
    for x in [53., 75.] {
        icon.fill(&rounded(x - 3.5, 38., 7., 13., 3.5), MINT, 255);
    }
    icon.line(
        &[(56., 54.), (59., 57.), (69., 57.), (72., 54.)],
        4.,
        MINT,
        255,
    );
    icon.img
}

const TILE_W: f32 = 210.;
const TILE_H: f32 = 220.;
const SCALE: f32 = TILE_W / 484.;
fn tile(i: usize) -> Vec2 {
    vec2(138. + 231. * (i % 5) as f32, 154. + 248. * (i / 5) as f32)
}

pub fn other_row(i: usize) -> usize {
    (i + 5) % crate::Arcade::GAMES.len()
}

pub fn choice(pos: Vec2) -> Option<usize> {
    (0..crate::Arcade::GAMES.len()).find(|&i| {
        let p = tile(i);
        hit(pos, p.x, p.y + TILE_H * 0.5, TILE_W, TILE_H)
    })
}

pub fn tile_click(pressed: &mut Option<usize>, pos: Vec2, down: bool) -> Option<usize> {
    let over = choice(pos);
    if down {
        *pressed = over;
        None
    } else {
        pressed.take().filter(|&i| Some(i) == over)
    }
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
const FULLSCREEN_X: f32 = 938.;
const FULLSCREEN_WIDTH: f32 = 144.;

pub fn fullscreen_button(p: Vec2) -> bool {
    hit(p, FULLSCREEN_X, 64., FULLSCREEN_WIDTH, 44.)
}

const VR_X: f32 = 247.;
const VR_WIDTH: f32 = 138.;

pub fn vr_button(p: Vec2) -> bool {
    hit(p, VR_X, 64., VR_WIDTH, 44.)
}

pub fn draw(gpu: &crate::Gpu, music: Settings, fullscreen: Option<bool>, vr: Option<bool>) {
    let f = &gpu.fonts;
    // Games replace the circuit texture on entry. In the launcher it holds
    // transparent selection frames, so changing tiles needs only one quad.
    let mut highlights = Canvas::new(1200, 800, 2);
    let mut c = Canvas::new(1200, 800, 2);
    background(&mut c);
    // GitHub's official white Invertocat includes the surrounding clear space.
    let mark = tiny_skia::Pixmap::decode_png(include_bytes!(
        "../assets/GitHub_Invertocat_White_Clearspace.png"
    ))
    .unwrap();
    let scale = SOURCE_SIZE / mark.width() as f32;
    let origin = SOURCE_CENTER - Vec2::splat(SOURCE_SIZE / 2.);
    c.img.draw_pixmap(
        0,
        0,
        mark.as_ref(),
        &PixmapPaint {
            quality: FilterQuality::Bicubic,
            ..Default::default()
        },
        c.t.pre_translate(origin.x, origin.y)
            .pre_scale(scale, scale),
        None,
    );
    if let Some(active) = vr {
        crate::about::button(
            &mut c,
            f,
            if active { "Exit VR" } else { "Enter VR" },
            VR_X,
            64.,
            VR_WIDTH,
            active,
        );
    }
    if let Some(active) = fullscreen {
        crate::about::button(
            &mut c,
            f,
            if active {
                "Exit fullscreen"
            } else {
                "Fullscreen"
            },
            FULLSCREEN_X,
            64.,
            FULLSCREEN_WIDTH,
            active,
        );
    }
    crate::about::button(&mut c, f, "About", 1085., 64., 122., false);
    c.text(
        &f.sans,
        concat!("Build ", env!("TINYARCADE_BUILD")),
        SOURCE_CENTER.x,
        96.,
        11.,
        MUTED,
        0.2,
    );
    let base = c.t;
    marquee(&mut c);
    cabinet(&mut c, 151., 655., PINK, 0x983d82);
    cabinet(&mut c, 1049., 655., MINT, 0x236ba2);
    for i in 0..crate::Arcade::GAMES.len() {
        let Vec2 { x, y } = tile(i);
        let edge = [
            MINT, 0xff96dd, 0xb8ef85, 0x79ccff, 0xff887e, 0x68eaff, 0xc5a1ff, 0xffad64, 0xbfef67,
            0x65ffe6,
        ][i];
        let frame = rounded(x - TILE_W / 2., y, TILE_W, TILE_H, 18.);
        c.fill(
            &rounded(x - TILE_W / 2., y + 7., TILE_W, TILE_H, 18.),
            0x07061a,
            156,
        );
        let colors = [
            [0x132848, 0x24788a, 0x65c9b3],
            [0x111539, 0x4a257d, 0xdd549d],
            [0x42c0cb, 0xffebb0, 0x75b865],
            [0x142a53, 0x17788f, 0x30bdc2],
            [0x130e46, 0x9224a6, 0xff598d],
            [0x101936, 0x543589, 0xef6097],
            [0x080c20, 0x141542, 0x342963],
            [0x1c0c2d, 0x4f173d, 0x270c2b],
            [0x76d9de, 0xffed9e, 0x77b548],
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
        if i == 0 {
            c.dot(x - 136., 302., 44., 0xffe3a0, 255);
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
            crate::shooter::marquee(&mut c, x);
        } else if i == 2 {
            crate::climb::marquee(&mut c, x);
        } else if i == 3 {
            crate::crossing::marquee(&mut c, x);
        } else if i == 4 {
            crate::cabinets::volt::marquee(&mut c, x);
        } else if i == 5 {
            for i in -4..=4 {
                let d = i as f32 * 26.;
                c.line(&[(x + d, 367.), (x + 2.28 * d, 525.)], 3., 0xe588ff, 140);
            }
            for y in [375., 390., 415., 452., 502.] {
                c.line(&[(x - 235., y), (x + 235., y)], 3., 0xe588ff, 140);
            }
        } else if i == 6 {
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
        } else if i == 7 {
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
        } else if i == 9 {
            crate::reef::marquee(&mut c, f, x);
        } else {
            crate::cabinets::orchard_marquee(&mut c, x);
        }
        c.t = t;
        c.fill(
            &rounded(x - TILE_W / 2., y + 151., TILE_W, 69., 18.),
            0x1b1839,
            255,
        );
        c.fill(
            &rounded(x - TILE_W / 2., y + 151., TILE_W, 32., 0.),
            0x1b1839,
            255,
        );
        let title = if i == 9 {
            "Reef Sweep"
        } else if i < 6 {
            [
                "Solitaire",
                "Nova Patrol",
                "Acorn Ascent",
                "Puddle Dash",
                crate::cabinets::Kind::Volt.title(),
                "Prism Break",
            ][i]
        } else {
            crate::cabinets::Kind::ALL[i - 6].title()
        };
        c.text(&f.sans, title, x, y + 175., 23., PAPER, -0.35);
        let genre = [
            "KLONDIKE",
            "SPACE SHOOTER",
            "PLATFORMER",
            "CROSSING",
            "JET SHOOTER",
            "BRICK BREAKER",
            "SPACE MINING",
            "RESCUE FLIGHT",
            "GARDEN SNAKE",
            "MINE PUZZLE",
        ][i];
        c.text(&f.sans, genre, x, y + 202., 12., edge, 1.4);
        c.stroke(&frame, 1.8, 0x716794, 255);
        highlights.stroke(&frame, 4., edge, 255);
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
        gpu.prompts.choose(
            "Click a game    ·    Arrow keys to choose    ·    Return to launch",
            "Stick or D-pad to choose    ·    A to play    ·    X for About",
            "Tap a game to play",
        ),
        600.,
        741.,
        17.,
        MUTED,
        0.,
    );
    gpu.overlay(&c.img);
    gpu.circuit(&highlights.img);
}

// Keep the static artwork cached. Only the moving lights need new geometry.
fn sparkle(s: &mut Scene, p: Vec2, size: f32, tint: u32, phase: f32) {
    let pulse = (0.5 + 0.5 * phase.sin()).powi(2);
    let radius = size * (0.32 + 0.88 * pulse);
    s.light(p, radius * 2.4, -90., tint, 0.36 * pulse);
    for axis in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
        let tip = p + axis * radius;
        let shoulder = p + axis * radius * 0.19;
        let edge = axis.perp() * radius * 0.19;
        for v in [tip, p] {
            s.triangle(
                [v, shoulder + edge, shoulder - edge].map(|v| v.extend(50.)),
                crate::model::color(tint, 1.),
            );
        }
    }
    s.light(p, radius * 0.48, 100., PAPER, pulse);
}

fn twinkle(s: &mut Scene, t: f32) {
    for (i, (x, y, size, tint)) in [
        (343., 47., 12., PINK),
        (324., 99., 8., GOLD),
        (841., 107., 9., MINT),
        (561., 26., 7., PINK),
        (207., 24., 7., MINT),
        (253., 118., 5., VIOLET),
        (713., 124., 5., GOLD),
        (1094., 116., 6., PINK),
        (405., 117., 6., MINT),
        (794., 24., 6., VIOLET),
        (245., 688., 8., MINT),
        (951., 713., 9., GOLD),
        (79., 742., 6., GOLD),
        (1120., 684., 7., PINK),
    ]
    .into_iter()
    .enumerate()
    {
        let phase = t * (2.3 + 0.43 * (i % 4) as f32) + i as f32 * 2.4;
        sparkle(s, vec2(x, y), size, tint, phase);
    }
}

fn cabinet_lights(s: &mut Scene, t: f32) {
    for (x, offset, tint) in [(151., 0., PINK), (1049., 1.65, MINT)] {
        let beat = t + offset;
        let gaze = 4. * (beat * 1.75).sin();
        // Close the eyes into horizontal lines, holding them shut for a few frames.
        let blink = (2. - ((beat % 3.6) - 1.).abs() * 10.).clamp(0., 1.);
        let axis = if blink < 0.5 {
            Vec2::Y * 3.5 * (1. - 2. * blink)
        } else {
            Vec2::X * 4. * (2. * blink - 1.)
        };
        for dx in [-10., 10.] {
            let p = vec2(x + dx + gaze, 694.);
            s.beam(p - axis, p + axis, 5. - 2. * blink, 100., tint);
        }
        let mouth = vec2(x + gaze, 705.);
        s.beam(mouth - Vec2::X * 4., mouth + Vec2::X * 4., 3., 100., tint);
        for side in [-1., 1.] {
            s.beam(
                mouth + vec2(side * 4., 0.),
                mouth + vec2(side * 6., -2.),
                3.,
                100.,
                tint,
            );
        }
        // A running light sweeps back and forth across each cabinet.
        let chase = 2. + 2. * (beat * 3.).sin();
        for i in 0..5 {
            let power = (1. - (i as f32 - chase).abs() * 0.75).max(0.);
            let p = vec2(x - 24. + 12. * i as f32, 664.5);
            s.light(p, 12., -90., GOLD, power * 0.5);
            crate::model::streak(
                s,
                p - 3. * Vec2::X,
                p + 3. * Vec2::X,
                5.,
                100.,
                crate::model::color(GOLD, power),
            );
        }
    }
}

fn bubbles(s: &mut Scene, x: f32, t: f32) {
    for i in 0..8 {
        let u = (t * (0.2 + 0.025 * (i % 3) as f32) + i as f32 / 8.).fract();
        let p = vec2(
            x + (i * 73 % 174) as f32 - 87. + 4. * (t * 2. + i as f32).sin(),
            442. - 124. * u,
        );
        let r = 2.5 + (i % 3) as f32;
        let fade = (u * (1. - u) * 6.).min(1.);
        crate::model::ring(
            s,
            p,
            Vec2::splat(r),
            50.,
            crate::model::color(MINT, fade * 0.4),
        );
        s.light(p - Vec2::splat(r * 0.55), 2.5, 100., PAPER, fade);
    }
}

pub fn scene(w: u32, h: u32, t: f32, selected: usize) -> Scene {
    let mut scene = Scene::arcade(w, h, false);
    let center = tile(selected) + vec2(0., TILE_H * 0.5);
    scene.circuit_piece(center, vec2(TILE_W + 8., TILE_H + 8.));
    twinkle(&mut scene, t);
    cabinet_lights(&mut scene, t);
    for i in 0..crate::Arcade::GAMES.len() {
        let Vec2 { x, y } = tile(i);
        let scale = match i {
            1 => 0.81,
            2..=3 | 5 | 6 => 0.92,
            _ => 1.,
        };
        scene.thumbnail(vec2(x, y + 76.), scale, |s| match i {
            0 => {
                for (i, (dx, dy)) in [(-80., -27.), (-20., -56.), (32., -46.), (80., -22.)]
                    .into_iter()
                    .enumerate()
                {
                    sparkle(
                        s,
                        vec2(x + dx, 380. + dy),
                        4.5,
                        GOLD,
                        t * 3. + i as f32 * 2.,
                    );
                }
            }
            1 => crate::shooter::attract(s, x, t),
            2 => crate::climb::attract(s, x, t),
            3 => crate::crossing::attract(s, x, t),
            4 => crate::cabinets::volt::attract(s, x, t),
            9 => bubbles(s, x, t),
            5 => crate::prism::attract(s, x, t),
            _ => crate::cabinets::attract(s, crate::cabinets::Kind::ALL[i - 6], x, t),
        });
    }
    scene
}

#[cfg(test)]
mod tests {
    use crate::{climb, crossing, prism, shooter, solitaire};
    use glam::vec2;
    use winit::keyboard::KeyCode;

    #[test]
    fn vr_button_has_a_separate_hit_target() {
        let p = vec2(super::VR_X, 64.);
        assert!(super::vr_button(p));
        assert!(!super::vr_button(p + vec2(0., 25.)));
        assert!(!super::vr_button(super::SOURCE_CENTER));
        assert!(crate::about::About::default().target(p).is_none());
        assert_eq!(super::choice(p), None);
    }

    #[test]
    fn all_tiles_are_distinct_and_fit_the_launcher() {
        for i in 0..crate::Arcade::GAMES.len() {
            let tile = super::tile(i);
            for x in [-103., 0., 103.] {
                for y in [3., 110., 217.] {
                    let p = tile + vec2(x, y);
                    assert_eq!(super::choice(p), Some(i));
                    assert!(super::music_button(p).is_none());
                    assert!(!super::fullscreen_button(p));
                    assert!(!super::vr_button(p));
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
