use super::*;
use crate::{
    canvas::{Canvas, Fonts, rounded},
    launcher::{GOLD, MINT, MUTED, PAPER},
};
use game::Special;
use std::f32::consts::TAU;
use tiny_skia::{PathBuilder, Pixmap};
const DARK: u32 = 0x090d26;

fn circle(c: &mut Canvas, x: f32, y: f32, r: f32, w: f32, col: u32) {
    c.stroke(&PathBuilder::from_circle(x, y, r).unwrap(), w, col, 255);
}
pub fn marquee(c: &mut Canvas, x: f32) {
    for d in [-1., 1.] {
        for i in 0..3 {
            let dy = i as f32 * 28.;
            c.line(
                &[(x + d * 224., 243. + dy), (x + d * 105., 350. + dy)],
                9.,
                GOLD,
                210,
            );
        }
        c.line(&[(x + d * 175., 415.), (x + d * 45., 481.)], 47., DARK, 255);
        c.line(
            &[(x + d * 175., 415.), (x + d * 45., 481.)],
            33.,
            0xff4676,
            255,
        );
        c.line(&[(x + d * 175., 407.), (x + d * 45., 473.)], 9., PAPER, 255);
        c.dot(x + d * 175., 415., 11., GOLD, 255);
    }
    let ball = PathBuilder::from_circle(x, 315., 73.).unwrap();
    c.gradient(
        &ball,
        242.,
        388.,
        &[
            (0., PAPER),
            (0.42, 0x63d5ff),
            (0.51, 0x261c57),
            (0.8, 0x8678df),
            (1., PAPER),
        ],
    );
    c.stroke(&ball, 4., PAPER, 255);
    c.dot(x - 24., 277., 17., PAPER, 255);
    c.star(x + 36., 332., 24., PAPER);
}
// Table badges are repeated on the slingshots.
fn badge(c: &mut Canvas, id: usize, x: f32, y: f32, r: f32) {
    let t = &TABLES[id];
    let a = t.neon;
    let b = t.gold;
    let old = c.t;
    c.t = old.pre_translate(x, y).pre_scale(r / 100., r / 100.);
    c.dot(0., 0., 100., DARK, 255);
    circle(c, 0., 0., 97., 3., a);
    c.dot(0., 0., 88., t.ink, 255);
    for j in 0..32 {
        let u = Vec2::from_angle(j as f32 * TAU / 32.) * 92.;
        c.dot(u.x, u.y, 1.6, b, 255);
    }
    match id {
        0 => {
            c.dot(0., -13., 57., b, 255);
            for i in 0..6 {
                let y = -21. + i as f32 * 10.;
                c.line(&[(-58., y), (58., y)], 2. + i as f32, t.ink, 255);
            }
            c.poly(
                &[
                    (-68., 46.),
                    (-19., 0.),
                    (19., 0.),
                    (68., 46.),
                    (35., 72.),
                    (-35., 72.),
                ],
                DARK,
            );
            for s in [-1., 1.] {
                c.line(&[(s * 18., 1.), (s * 61., 53.)], 6., a, 255);
            }
            for i in 0..3 {
                let y = 9. + i as f32 * 20.;
                c.line(&[(0., y), (0., y + 10.)], 3. + i as f32 * 3., PAPER, 255);
            }
        }
        1 => {
            for j in -4..=4 {
                let u = Vec2::from_angle(j as f32 * 0.33);
                let p = vec2(0., 44.) + vec2(u.y, -u.x) * 90.;
                c.line(&[(0., 44.), (p.x, p.y)], 17., a, 255);
                c.line(&[(0., 44.), (p.x, p.y)], 6., t.ink, 255);
            }
            c.dot(0., 9., 36., DARK, 255);
            c.dot(0., 9., 30., b, 255);
            c.dot(-4., 3., 25., 0xffdada, 255);
            c.star(-10., -4., 12., PAPER);
            c.line(&[(-48., 44.), (0., 57.), (48., 44.)], 10., b, 255);
        }
        2 => {
            c.dot(14., -16., 55., b, 255);
            c.poly(
                &[
                    (-76., 15.),
                    (-35., -9.),
                    (7., 23.),
                    (27., 8.),
                    (71., 41.),
                    (28., 68.),
                    (-34., 68.),
                ],
                a,
            );
            for s in [-1., 1.] {
                let x = s * 31.;
                let y = if s > 0. { -12. } else { -42. };
                c.line(&[(x, 55.), (x, y)], 14., DARK, 255);
                for d in [-1., 1.] {
                    c.line(
                        &[(x, y + 45.), (x + d * 20., y + 37.), (x + d * 20., y + 18.)],
                        10.,
                        DARK,
                        255,
                    );
                }
            }
        }
        3 => {
            for s in [-1., 1.] {
                c.line(&[(s * 69., -42.), (s * 48., 54.)], 8., a, 255);
                c.poly(&[(s * 57., 5.), (s * 79., -5.), (s * 75., 6.)], a);
            }
            c.line(&[(0., -75.), (0., 62.)], 5., b, 255);
            c.dot(0., -7., 44., b, 255);
            c.dot(0., -7., 30., GOLD, 255);
            for j in -2..=2 {
                let y = -7. + j as f32 * 18.;
                c.line(&[(-35., y), (35., y)], 4., DARK, 180);
            }
            c.star(0., -7., 18., PAPER);
        }
        4 => {
            c.dot(27., -30., 33., b, 255);
            c.poly(
                &[
                    (-75., 34.),
                    (-19., -60.),
                    (14., -8.),
                    (35., -26.),
                    (76., 34.),
                    (25., 70.),
                    (-31., 70.),
                ],
                a,
            );
            c.poly(&[(-19., -60.), (30., 57.), (3., 42.), (-8., 63.)], t.ink);
            c.poly(
                &[
                    (-47., -13.),
                    (-19., -60.),
                    (7., -17.),
                    (-15., -30.),
                    (-24., -12.),
                    (-30., -26.),
                ],
                PAPER,
            );
        }
        5 => {
            c.dot(0., 0., 52., a, 255);
            c.dot(8., -5., 46., DARK, 255);
            for i in 0..3 {
                let mut pts = vec![];
                for j in 0..60 {
                    let th = j as f32 * 0.055;
                    pts.push((
                        80. * th.cos(),
                        21. * th.sin() - 25. * th.cos() + i as f32 * 6.,
                    ));
                }
                c.line(&pts, 4., b, 255);
            }
            c.star(49., -51., 16., PAPER);
            c.star(-53., 41., 9., b);
        }
        6 => {
            c.dot(0., -13., 60., b, 255);
            for j in -1..=1 {
                let x = j as f32 * 37.;
                let y = if j == 0 { -33. } else { -2. };
                c.poly(
                    &[
                        (x - 15., 51.),
                        (x - 15., y),
                        (x, y - 26.),
                        (x + 15., y),
                        (x + 15., 51.),
                    ],
                    DARK,
                );
                c.line(&[(x, y + 9.), (x, y + 24.)], 6., a, 255);
            }
            c.star(0., 42., 15., a);
        }
        7 => {
            for i in 0..12 {
                let p = Vec2::from_angle(i as f32 * TAU / 12.);
                c.line(
                    &[(p.x * 78., p.y * 78.), (p.x * 47., p.y * 47.)],
                    6.,
                    a,
                    250,
                );
            }
            c.poly(
                &[
                    (4., -69.),
                    (-38., 12.),
                    (-6., 12.),
                    (-19., 71.),
                    (45., -16.),
                    (10., -16.),
                    (27., -64.),
                ],
                b,
            );
        }
        8 => {
            c.dot(0., -19., 44., a, 255);
            c.poly(&[(-76., 34.), (-13., -40.), (54., 45.), (-11., 65.)], b);
            c.poly(&[(-13., -40.), (54., 45.), (-2., 51.)], DARK);
            c.poly(&[(-35., 57.), (38., -3.), (75., 36.), (20., 70.)], a);
            c.star(-49., -29., 13., PAPER);
        }
        _ => {
            for i in 0..12 {
                let p = Vec2::from_angle(i as f32 * TAU / 12.);
                c.line(
                    &[(p.x * 76., p.y * 76.), (p.x * 54., p.y * 54.)],
                    15.,
                    a,
                    255,
                );
            }
            circle(c, 0., 0., 58., 8., b);
            c.line(&[(-27., -29.), (0., 0.), (38., -19.)], 9., PAPER, 255);
            c.dot(0., 0., 11., a, 255);
        }
    }
    c.t = old;
}
#[cfg(any(test, target_os = "windows", target_os = "linux"))]
#[path = "backbox.rs"]
pub(crate) mod backbox;
#[path = "murals.rs"]
mod murals;

fn playfield(c: &mut Canvas, f: &Fonts, id: usize) {
    let t = &TABLES[id];
    let a = t.neon;
    let b = t.gold;
    // Apron inserts and the two different rubber banks.
    for side in 0..2 {
        let pts = game::sling_points(id, side);
        c.poly(&pts.map(|p| (p.x, p.y)), DARK);
        let m = (pts[0] + pts[1] + pts[2]) / 3.;
        let inner = pts.map(|p| p.lerp(m, 0.24));
        c.poly(&inner.map(|p| (p.x, p.y)), a);
        c.poly(&pts.map(|p| p.lerp(m, 0.38)).map(|p| (p.x, p.y)), t.ink);
        for point in inner {
            c.dot(point.x, point.y, 4., DARK, 255);
            c.dot(point.x, point.y, 2.3, PAPER, 255);
        }
        badge(c, id, m.x, m.y, 12.);
        for i in 0..4 {
            let point = pts[0].lerp(pts[2], 0.3 + i as f32 * 0.13).lerp(m, 0.32);
            c.dot(point.x, point.y, 1.6, b, 255);
        }
        let sign = if side == 0 { -1. } else { 1. };
        for k in 0..4 {
            let y = 604. - k as f32 * 20.;
            let x = 200. + sign * (25. + k as f32 * 14.);
            c.line(&[(x - 8., y + 7.), (x, y), (x + 8., y + 7.)], 3., b, 154);
        }
        if game::outlanes(id) {
            let x = 200. + sign * (200. - game::DIVIDER * 0.5);
            let red = 0xff5264;
            c.line(
                &[(x, 500.), (x, 601.), (x - sign * 72., 673.)],
                24.,
                0x400e29,
                235,
            );
            for j in 0..3 {
                let y = 516. + j as f32 * 16.;
                c.line(&[(x - 6., y), (x, y + 6.), (x + 6., y)], 3., red, 255);
            }
            c.text(&f.sans, "OUT", x, 577., 10., PAPER, 0.);

            let lane = 200. + sign * (200. - game::INLANE);
            for j in 0..3 {
                c.dot(lane, 512. + j as f32 * 17., 3., MINT, 220);
            }
        } else {
            let edge = 200. + sign * 200.;
            c.poly(
                &[
                    (edge, 560.),
                    (edge, 705.),
                    (edge - sign * 151., 705.),
                    (edge - sign * 90., 644.),
                ],
                DARK,
            );
            for j in 0..3 {
                let y = 505. + j as f32 * 17.;
                c.dot(200. + sign * 178., y, 3., b, 185);
            }
        }
    }
    if t.special == Special::Vault {
        c.text(&f.sans, "VAULT", 200., 294., 15., b, 2.);
        for x in [169., 231.] {
            for y in [419., 433.] {
                c.line(&[(x - 9., y + 8.), (x, y), (x + 9., y + 8.)], 4., a, 195);
            }
        }
    }
    // A printed award card is visible from the VR seat as well.
    c.fill(&rounded(131., 511., 138., 37., 14.), DARK, 237);
    c.stroke(&rounded(131., 511., 138., 37., 14.), 1.6, a, 218);
    c.text(
        &f.sans,
        &game::shots::SHOTS[id].0.to_uppercase(),
        200.,
        523.,
        12.,
        PAPER,
        1.,
    );
    c.text(&f.sans, "15,000 WHEN LIT", 200., 539., 10., b, 0.6);
    for x in [111., 200., 289.] {
        c.text(&f.sans, "10K", x, 78., 10., b, 0.);
    }
}
pub(super) fn backdrop(f: &Fonts, g: &Game, menu: bool) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    let font = &f.sans;
    let t = &TABLES[g.id];
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        0.,
        800.,
        &[
            (0., DARK),
            (0.6, if menu { 0x251843 } else { t.ink }),
            (1., DARK),
        ],
    );
    for i in 0..210 {
        c.dot(
            (i * 271 % 1200) as f32,
            (i * 157 % 800) as f32,
            if i % 7 == 0 { 2. } else { 1. },
            PAPER,
            85,
        );
    }
    if menu {
        c.text(font, "P I N B A L L", 600., 61., 48., GOLD, 3.);
        c.text(font, "CHOOSE YOUR TABLE", 600., 111., 16., MINT, 4.);
        for (i, t) in TABLES.iter().enumerate() {
            let Vec2 { x, y } = tile(i);
            let card = rounded(x - 104., y - 115., 208., 231., 19.);
            c.gradient(&card, y - 115., y + 98., &[(0., t.ink), (1., DARK)]);
            c.stroke(
                &card,
                if i == g.id { 4. } else { 1.5 },
                if i == g.id { GOLD } else { t.neon },
                222,
            );
            badge(&mut c, i, x, y - 37., 66.);
            c.text(font, t.name, x, y + 54., 21., PAPER, -0.4);
            c.text(font, t.special.guide().0, x, y + 83., 14., t.neon, 0.);
        }
    } else {
        for x in [184., 1015.] {
            let panel = rounded(x - 165., 105., 330., 181., 20.);
            c.fill(&panel, DARK, 244);
            c.stroke(&panel, 2., t.neon, 185);
        }
        for (x, y, w, h, col) in [
            (366., 5., 468., 790., 0x637198),
            (371., 10., 458., 780., DARK),
            (379., 17., 442., 766., t.ink),
        ] {
            c.fill(&rounded(x, y, w, h, 14.), col, 255);
        }
        let base = c.t;
        c.t = base.pre_translate(380., 17.);
        murals::paint(&mut c, f, t);
        playfield(&mut c, f, g.id);
        c.fill(&rounded(407., 136., 28., 603., 6.), DARK, 255);
        for i in 0..20 {
            let y = 191. + i as f32 * 24.;
            c.line(
                &[(414., y + 6.), (421., y), (428., y + 6.)],
                3.,
                t.neon,
                186,
            );
        }
        c.fill(&rounded(0., 705., 396., 53., 9.), DARK, 254);
        let (_, action, reward) = t.special.guide();
        c.text(font, action, 200., 721., 16., t.gold, 0.5);
        c.text(font, reward, 200., 743., 15., PAPER, 0.4);
        c.t = base;
        badge(&mut c, g.id, 184., 415., 89.);

        let (title, line1, line2) = t.special.guide();
        c.text(font, &title.to_uppercase(), 1015., 336., 19., t.gold, 1.);
        c.text(font, line1, 1015., 371., 18., PAPER, 0.);
        c.text(font, line2, 1015., 397., 18., PAPER, 0.);
        c.text(font, "LIGHT EVERY BUMPER", 1015., 145., 19., t.gold, 1.);
        c.text(
            font,
            "5,000 points + triple scoring",
            1015.,
            185.,
            20.,
            PAPER,
            0.,
        );
        c.text(font, "for twelve seconds", 1015., 213., 19., PAPER, 0.);
        c.text(
            font,
            "Star lane   ·   10,000 points",
            1015.,
            255.,
            17.,
            t.neon,
            0.,
        );
    }
    c.img
}
pub(super) fn overlay(f: &Fonts, p: &Pinball, h: &Hud) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    let font = &f.sans;
    let g = &p.g;
    let t = &TABLES[g.id];
    HOME.draw(&mut c, h.hot);
    let music = p.music();
    let credit = format!("{}   ·   {}", music.title(), music.artist());
    if p.menu {
        c.text(font, &credit, 600., 771., 15., MUTED, 0.);
    } else {
        c.text(font, &credit, 1015., 62., 14., MUTED, 0.);
    }
    if p.menu {
        c.text(
            font,
            h.prompts.choose(
                "Arrows to choose     ·     Enter to play     ·     L for scores",
                "Stick to choose     ·     A to play     ·     Select for scores",
                "Tap a table to play",
            ),
            600.,
            724.,
            21.,
            PAPER,
            0.,
        );
    } else {
        c.text(font, t.name, 184., 133., 25., t.neon, 0.);
        // The VR display samples this seven-digit window. Keep the full
        // score inside it even after it rolls past 9,999,999.
        let score = format!("{:07}", h.score);
        let base = c.t;
        c.t = base
            .pre_translate(184., 184.)
            .pre_scale(7. / score.len() as f32, 1.);
        c.text(font, &score, 0., 0., 51., GOLD, 1.);
        c.t = base;
        c.text(
            font,
            &format!(
                "BALL  {} / 3      ·      {} / {} LIT",
                h.ball,
                h.lit,
                g.pops.len()
            ),
            184.,
            228.,
            17.,
            PAPER,
            1.,
        );
        let status = match g.phase {
            Phase::Ready if h.charged => "RELEASE TO FIRE".into(),
            Phase::Ready if h.pulling => "KEEP PULLING".into(),
            Phase::Ready => "LAUNCH".to_string(),
            Phase::Saved => "BALL SAVED".into(),
            Phase::Drain => "DRAIN".into(),
            Phase::Over => "GAME OVER".into(),
            _ if h.jackpot => "JACKPOT  +10,000".into(),
            _ if h.live_balls > 1 => format!("MULTIBALL   ·   {} LIVE", h.live_balls),
            _ if h.magic && g.special() == Special::Gravity => "REVERSE GRAVITY".into(),
            _ if h.magic && g.special() == Special::SlowMotion => "SLOW MOTION".into(),
            _ if h.bonus > 0 => format!("TRIPLE   {}s    ·    {}×", h.bonus, h.chain.max(1)),
            _ if h.save > 0 => format!("SAVE ON   {}s", h.save),
            _ => format!("{}×   CHAIN", h.chain.max(1)),
        };
        c.text(font, &status, 184., 263., 17., t.gold, 1.);
        if g.phase == Phase::Ready {
            c.text(font, "Change table   T", 184., 658., 16., t.neon, 0.);
        }
        c.text(font, "PERSONAL BEST", 184., 694., 15., MUTED, 2.);
        c.text(
            font,
            &format!("{:07}", p.board.best()),
            184.,
            738.,
            32.,
            PAPER,
            2.,
        );
        let name = game::shots::SHOTS[g.id].0;
        let shot = if h.collected {
            format!("{name}   +15,000!")
        } else if h.hurry > 0 {
            format!("{name}   +15,000   {}s", h.hurry)
        } else {
            format!("{name}   ·   3 targets or {}/12 spins", h.spins)
        };
        c.text(
            font,
            &shot,
            184.,
            575.,
            15.,
            if h.hurry > 0 { GOLD } else { t.neon },
            0.,
        );
        let (mask, petals, released) = h.progress;
        let progress = match g.special() {
            Special::Multiball if released => "Multiball used this ball".into(),
            Special::Multiball => format!("Pit ramp   ·   {} / 2", g.switches.made),
            Special::Vault if mask == 3 => "Vault open".into(),
            Special::Vault => format!("Doors down   ·   {} / 2", mask.count_ones()),
            Special::Ice => format!("Ice blocks   ·   {} / 4", mask.count_ones()),
            Special::Flower => format!("Petal hits   ·   {petals} / 2"),
            _ => t.special.guide().0.to_string(),
        };
        c.text(font, &progress, 184., 541., 19., t.gold, 0.5);
        c.text(
            font,
            "Both stars   ·   7s ball save",
            184.,
            607.,
            16.,
            MINT,
            0.,
        );
        c.text(font, "FLIPPERS", 1015., 437., 15., t.neon, 2.);
        c.text(
            font,
            h.prompts.choose(
                "Left / Right Shift or arrows",
                "Left / right triggers",
                "Tap left or right",
            ),
            1015.,
            462.,
            19.,
            PAPER,
            0.,
        );
        c.text(
            font,
            "Flip late to shoot across",
            1015.,
            490.,
            16.,
            t.gold,
            0.,
        );
        c.text(font, "PLUNGER", 1015., 529., 15., t.neon, 2.);
        c.text(
            font,
            h.prompts.choose(
                "Hold Space, then release",
                "Hold A, then release",
                "Hold Launch, then release",
            ),
            1015.,
            557.,
            20.,
            PAPER,
            0.,
        );
        for (y, label) in [
            (624., "Scores   L"),
            (
                684.,
                if h.muted {
                    "Sound off   M"
                } else {
                    "Sound on   M"
                },
            ),
            (744., "Pause   P"),
        ] {
            let r = rounded(881., y - 24., 268., 48., 12.);
            c.fill(&r, DARK, 246);
            c.stroke(&r, 1.5, t.neon, 180);
            c.text(font, label, 1015., y, 18., PAPER, 0.);
        }
        if g.phase != Phase::Live {
            let r = rounded(425., 507., 310., 87., 16.);
            c.fill(&r, DARK, 246);
            c.stroke(&r, 2., t.gold, 255);
            c.text(font, &status, 580., 537., 25., t.gold, 1.);
            let msg = match g.phase {
                Phase::Over => "Select to change tables",
                Phase::Ready if h.charged => "Longer hold, stronger shot",
                Phase::Ready if h.pulling => "Reach the green mark",
                Phase::Ready => h.prompts.choose(
                    "Hold Space for power",
                    "Hold A for power",
                    "Hold Launch for power",
                ),
                Phase::Saved => "Returning to the plunger",
                _ => "Next ball",
            };
            c.text(font, msg, 580., 571., 17., PAPER, 0.);
        }
    }
    p.board
        .draw(&mut c, f, p.title(), "ROUND", p.paused, h.prompts);
    c.img
}
