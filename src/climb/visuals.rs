use super::{Button, Hud, game::*};
use crate::{
    canvas::*,
    launcher::{GOLD, MINT, MUTED, PAPER},
    leaderboard::Board,
    model::Model,
    render::Scene,
};
use glam::{Mat3, Vec2, vec2};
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

pub fn landscape(stage: u32) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    let (sky, light, far, near) = match stage % 3 {
        2 => (0xd47491, 0xffde99, 0xb68b8e, 0x96687e),
        0 => (0x385687, 0xa5deda, 0x6184a0, 0x39527d),
        _ => (0x54bfc8, 0xfff1b3, 0x83bbac, 0x47968a),
    };
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        76.,
        660.,
        &[(0., sky), (0.54, light), (1., near)],
    );
    c.dot(861., 188., 93., 0xffedae, 69);
    c.dot(861., 188., 72., 0xfff1ad, 255);
    for (x, y, k) in [
        (84., 145., 1.4),
        (520., 187., 1.1),
        (966., 246., 1.65),
        (305., 272., 1.7),
        (1187., 119., 1.4),
    ] {
        cloud(&mut c, x, y, k);
    }
    for (x, y, w) in [
        (118., 192., 280.),
        (422., 325., 294.),
        (739., 237., 385.),
        (1116., 200., 350.),
    ] {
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
    let mut rng = fastrand::Rng::with_seed(3742);
    for (y, col) in [(588., near), (690., 0x27665e), (810., 0x194950)] {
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
            c.dot(5., y, 43. + rng.f32() * 30., 0x1b5850, 255);
            c.dot(0., y - 15., 32. + rng.f32() * 27., 0x347952, 255);
        }
        c.t = t;
    }
    for deck in 0..=TOP {
        let (left, right) = ends(deck);
        let t = c.t;
        c.t = t
            .pre_translate(left, height(deck, left))
            .pre_rotate((0.032 * direction(deck)).atan().to_degrees());
        bridge(&mut c, 0., 0., right - left);
        for i in 0..13 {
            let x = 21. + rng.f32() * (right - left - 42.);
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
        if deck > 0 {
            for x in ladders(stage, deck - 1) {
                ladder(&mut c, x, height(deck, x) + 5., height(deck - 1, x) - 4.);
            }
        }
    }
    let y = height(TOP, GOAL);
    c.line(&[(185., y), (185., y - 78.)], 5., PINE, 255);
    c.poly(
        &[(185., y - 78.), (246., y - 63.), (185., y - 48.)],
        0xf34955,
    );
    c.star(202., y - 63., 9., PAPER);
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
fn squirrel(s: &mut Scene, p: Vec2, t: f32) {
    let mut m = Model {
        scene: s,
        origin: p.extend(137.),
        matrix: Mat3::from_rotation_y(-0.32),
    };
    let fur = 0xda6534;
    let tip = (t * 4.).sin() * 5.;
    m.body([32., -35., -12.], [39., 65., 35.], 17., 0xb74536);
    m.body([38. + tip, -57., -6.], [36., 34., 37.], 15., fur);
    m.body([0., -24., 0.], [41., 48., 32.], 18., fur);
    m.body([0., -19., 15.], [25., 30., 9.], 11., 0xffcc88);
    m.body([0., -56., 0.], [58., 42., 38.], 17., fur);
    for d in [-1., 1.] {
        m.body([d * 20., -76., 0.], [14., 20., 14.], 6., 0xb74536);
        m.body([d * 14., -58., 19.], [7., 10., 5.], 3., EYE);
        m.body([d * 14., -60., 22.], [3., 3., 2.], 1., PAPER);
        m.body([d * 9., -47., 18.], [20., 16., 9.], 7., 0xffcf85);
        m.body([d * 15., -6., 5.], [23., 12., 26.], 5., 0xb74536);
        m.body([d * 22., -28. + tip, 11.], [15., 19., 17.], 7., fur);
    }
    m.body([0., -50., 23.], [9., 6., 6.], 3., EYE);
    m.body([0., -40., 21.], [8., 9., 5.], 2., PAPER);
}
fn chick(s: &mut Scene, p: Vec2, t: f32) {
    let mut m = Model {
        scene: s,
        origin: p.extend(128.),
        matrix: Mat3::from_rotation_y(0.18),
    };
    m.body([0., -19., 0.], [36., 34., 30.], 15., 0xffcc30);
    m.body([0., -37., 0.], [5., 10., 6.], 2., 0xff9929);
    for d in [-1., 1.] {
        m.body([d * 9., -22., 15.], [4., 6., 3.], 2., EYE);
        m.body(
            [d * 18., -15. + 5. * (t * 8.).sin(), 1.],
            [13., 14., 11.],
            5.,
            0xffad11,
        );
        m.body([d * 8., -3., 4.], [10., 6., 11.], 3., 0xfa8322);
    }
    m.body([0., -16., 16.], [10., 6., 5.], 2., 0xf7771e);
}
fn nut(s: &mut Scene, p: Vec2, k: f32, a: f32) {
    let mut m = Model {
        scene: s,
        origin: p.extend(140.),
        matrix: Mat3::from_rotation_z(a) * Mat3::from_rotation_y(0.24) * k,
    };
    m.body([0., 4., 0.], [30., 29., 28.], 13., 0xb84d22);
    m.body([-6., 4., 14.], [5., 11., 3.], 2., 0xffb74e);
    m.body([0., -8., 0.], [37., 14., 36.], 6., 0x582339);
    m.body([-2., -17., -1.], [6., 12., 6.], 2., 0x6c392b);
    for i in [-1., 0., 1.] {
        m.body([i * 8., -8., 18.], [4., 4., 2.], 1., 0xda8a39);
    }
}
fn carrot(s: &mut Scene, p: Vec2, t: f32) {
    let mut m = Model {
        scene: s,
        origin: p.extend(113.),
        matrix: Mat3::from_rotation_z(0.54) * Mat3::from_rotation_y((t * 3.).sin() * 0.5),
    };
    for i in 0..4 {
        let w = 18. - 4. * i as f32;
        m.body([0., i as f32 * 6. - 8., 0.], [w, 8., w], 3., 0xff7717);
    }
    for d in [-1., 1.] {
        m.body([d * 4., -17., 0.], [6., 13., 6.], 3., 0x4aab2e);
    }
}
pub fn field(s: &mut Scene, g: &Game) {
    let t = g.time;
    squirrel(s, vec2(1067., height(TOP, 1067.) - 3.), t);
    chick(
        s,
        vec2(GOAL, height(TOP, GOAL) - 4. - (t * 3.).sin().abs() * 5.),
        t,
    );
    if g.next_nut < 0.75 {
        nut(s, vec2(1035., height(TOP, 1035.) - 31.), 1., t);
    }
    for p in &g.carrots {
        carrot(s, *p + vec2(0., (t * 4. + p.x).sin() * 4.), t);
    }
    for a in &g.nuts {
        nut(s, a.pos, 1., a.angle);
    }
    if g.immune == 0. || (t * 26.).sin() > -0.45 {
        rabbit(
            s,
            g.hero,
            1.,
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
        vec2(x - 27., 433. - 18. * (t * 3.).sin().max(0.)),
        1.95,
        1.,
        (t * 4.).sin(),
        true,
    );
    nut(s, vec2(x + 70., 409.), 1.52, t * 2.);
}

pub(super) fn overlay(f: &Fonts, h: &Hud, board: &Board) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    let font = &f.sans;
    c.fill(&rounded(0., 0., 1200., 84., 0.), PINE, 255);
    c.fill(&rounded(0., 750., 1200., 50., 0.), PINE, 255);
    for (b, x, w, label) in [
        (Button::Arcade, 87., 126., "‹  Arcade"),
        (
            Button::Sound,
            1005.,
            110.,
            if h.muted { "Sound off" } else { "Sound on" },
        ),
        (Button::Pause, 1126., 100., "Pause"),
    ] {
        if b == Button::Pause && h.phase != Phase::Playing {
            continue;
        }
        let r = rounded(x - w / 2., 21., w, 42., 13.);
        c.fill(
            &r,
            if Some(b) == h.hover {
                0x357670
            } else {
                0x1f5053
            },
            255,
        );
        c.stroke(&r, 1., MINT, 150);
        c.text(font, label, x, 42., 16., PAPER, 0.);
    }
    let r = rounded(363., 9., 158., 66., 12.);
    c.fill(
        &r,
        if h.hover == Some(Button::Scores) {
            0x357670
        } else {
            0x1f5053
        },
        255,
    );
    c.stroke(&r, 1., GOLD, 200);
    for (x, s, n) in [
        (250., "SCORE", format!("{:06}", h.score)),
        (442., "BEST   ·   L", format!("{:06}", board.best())),
        (622., "STAGE", format!("{:02}", h.stage)),
        (804., "LIVES", String::new()),
    ] {
        c.text(font, s, x, 24., 12., GOLD, 2.);
        c.text(font, &n, x, 55., 26., PAPER, 1.);
    }
    for i in 0..3 {
        let x = 770. + i as f32 * 34.;
        let color = if i < h.lives { 0xff796d } else { 0x486665 };
        c.dot(x - 5., 51., 7., color, 255);
        c.dot(x + 5., 51., 7., color, 255);
        c.poly(&[(x - 11.5, 54.), (x + 11.5, 54.), (x, 67.)], color);
    }
    c.text(font,"← →  Move     ·     ↑ ↓  Climb     ·     Space  Jump     ·     P  Pause     ·     L  High scores     ·     Esc  Arcade",600.,775.,16.,PAPER,0.);
    if h.phase != Phase::Playing {
        c.fill(&rounded(0., 84., 1200., 666., 0.), PINE, 60);
        let panel = rounded(310., 303., 580., 207., 22.);
        c.fill(&panel, PINE, 250);
        c.stroke(&panel, 2.5, GOLD, 255);
        let (title, desc, action) = match h.phase {
            Phase::Ready => (
                "Acorn Ascent",
                "Dodge the acorns and reach the chick at the red flag.",
                "Start",
            ),
            Phase::Paused => (
                "Paused",
                "Press R to restart or Esc to visit the arcade.",
                "Resume",
            ),
            Phase::Over => (
                "Game over",
                "Collect carrots and jump over acorns for extra points.",
                "Try again",
            ),
            Phase::Playing => unreachable!(),
        };
        c.text(&f.serif, title, 600., 354., 41., PAPER, -1.);
        c.text(font, desc, 600., 406., 17., MUTED, 0.);
        c.fill(
            &rounded(484., 437., 232., 50., 16.),
            if h.hover == Some(Button::Start) {
                PAPER
            } else {
                GOLD
            },
            255,
        );
        c.text(
            font,
            &format!("{action}   ·   Space"),
            600.,
            462.,
            19.,
            PINE,
            0.,
        );
    } else if h.clear {
        c.fill(&rounded(377., 357., 446., 86., 21.), PINE, 247);
        c.text(&f.serif, "Chick rescued!", 600., 400., 36., GOLD, 0.);
    }
    board.draw(&mut c, f, "ACORN ASCENT", "STAGE");
    c.img
}
