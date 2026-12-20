use super::{Action, Hud, race::*};
use crate::{
    canvas::*,
    launcher::{GOLD, MINT, MUTED, PAPER},
    leaderboard::Board,
    model::tint,
    render::Scene,
};
use glam::{Vec2, vec2};
use tiny_skia::Pixmap;
const INK: u32 = 0x10152e;
const RED: u32 = 0xff4c4d;

pub fn marquee(c: &mut Canvas, x: f32) {
    c.dot(x + 72., 215., 101., 0xffe790, 255);
    for i in 0..6 {
        let y = 221. + i as f32 * 15.;
        c.line(
            &[(x - 39., y), (x + 183., y)],
            2. + i as f32 * 1.6,
            0xff744d,
            255,
        );
    }
    for d in [-1., 1.] {
        c.poly(
            &[
                (x, 339.),
                (x + d * 153., 238.),
                (x + d * 242., 274.),
                (x + d * 242., 525.),
                (x, 525.),
            ],
            0x70376c,
        );
    }
    c.poly(
        &[
            (x - 242., 460.),
            (x - 52., 323.),
            (x + 52., 323.),
            (x + 242., 460.),
            (x + 242., 525.),
            (x - 242., 525.),
        ],
        0x343052,
    );
    for d in [-1., 1.] {
        c.line(&[(x + d * 30., 323.), (x + d * 209., 520.)], 7., GOLD, 255);
    }
}
fn map_pos(track: &Track, distance: f32) -> Vec2 {
    let p = track.pos(distance);
    vec2(1075., 189.) + vec2(p.x - 240., 85. - p.z) * 0.215
}
fn clock(time: f32) -> String {
    let centis = (time * 100.) as u32;
    format!(
        "{:02}:{:02}.{:02}",
        centis / 6000,
        centis / 100 % 60,
        centis % 100
    )
}
pub(super) fn mute_x(racing: bool) -> f32 {
    if racing { 976. } else { 1110. }
}

pub(super) fn overlay(f: &Fonts, r: &Race, h: &Hud, board: &Board) -> Pixmap {
    use Action::*;
    let mut c = Canvas::new(1200, 800, 2);
    let font = &f.sans;
    let button = |c: &mut Canvas, x: f32, y: f32, w: f32, a: Action, label: &str| {
        let active = h.hover == Some(a);
        let col = if active {
            PAPER
        } else if a == Play {
            MINT
        } else {
            0x293356
        };
        c.fill(&rounded(x - w / 2., y - 22., w, 44., 11.), col, 249);
        c.text(
            font,
            label,
            x,
            y,
            if a == Play { 19. } else { 16. },
            if a == Play || active { INK } else { PAPER },
            0.,
        );
    };
    let racing = matches!(r.phase, Phase::Grid | Phase::Race);
    if matches!(r.phase, Phase::Result | Phase::Paused) {
        c.fill(&rounded(0., 0., 1200., 800., 0.), INK, 101);
    }
    if racing {
        button(&mut c, 1118., 47., 116., Pause, "Pause  ·  P");
    } else {
        crate::launcher::HOME.draw(&mut c, h.hover == Some(Arcade));
    }
    button(
        &mut c,
        mute_x(racing),
        47.,
        132.,
        Mute,
        if h.muted { "FX off" } else { "FX on" },
    );
    if r.phase == Phase::Menu {
        c.fill(&rounded(38., 82., 450., 528., 22.), INK, 238);
        let t = c.t;
        c.t = t
            .pre_translate(261., 148.)
            .pre_concat(tiny_skia::Transform::from_row(1., 0., -0.22, 1., 0., 0.));
        for (y, color) in [(5., RED), (0., PAPER)] {
            c.text(font, "SUNSET GT", 0., y, 54., color, 1.);
        }
        c.t = t;
        c.text(
            font,
            "2 LAPS     /     7 DRIVERS",
            263.,
            203.,
            14.,
            GOLD,
            2.8,
        );
        c.line(&[(68., 234.), (455., 234.)], 1., MUTED, 80);
        button(&mut c, 92., 283., 50., Prev, "‹");
        button(&mut c, 433., 283., 50., Next, "›");
        c.text(font, NAMES[r.track.id], 263., 278., 24., PAPER, -0.45);
        c.text(
            font,
            &format!(
                "{:.2} km    ·    {}",
                r.track.length / 1000.,
                ["Coast", "Mountain", "City"][r.track.id]
            ),
            263.,
            313.,
            15.,
            MUTED,
            0.2,
        );
        button(&mut c, 265., 377., 360., Paint, "Change paint    ·    C");
        c.dot(119., 377., 11., PAINT[h.paint], 255);
        button(&mut c, 265., 474., 360., Play, "Start race    ·    Return");
        button(&mut c, 265., 544., 360., Scores, "High scores    ·    L");
    } else if racing {
        c.fill(&rounded(24., 23., 295., 87., 17.), INK, 228);
        for (x, label, num) in [
            (100., "PLACE", format!("{} / 7", h.place)),
            (242., "LAP", format!("{} / 2", h.lap)),
        ] {
            c.text(font, label, x, 47., 13., MINT, 2.8);
            c.text(font, &num, x, 81., 28., PAPER, 0.);
        }
        c.fill(&rounded(485., 23., 230., 58., 14.), INK, 232);
        c.fill(&rounded(25., 679., 253., 96., 18.), INK, 231);
        c.text(font, "NITRO   /   SHIFT", 149., 709., 15., MINT, 1.6);
        c.fill(&rounded(933., 679., 243., 96., 18.), INK, 231);
        c.text(font, "km/h", 1126., 732., 20., PAPER, 0.);
        c.fill(&rounded(967., 89., 208., 201., 18.), INK, 162);
        let points = (0..=150)
            .map(|i| map_pos(&r.track, r.track.length * i as f32 / 150.).into())
            .collect::<Vec<(f32, f32)>>();
        c.line(&points, 8., INK, 230);
        c.line(&points, 4., 0xeee9ff, 255);
        if let Some(advice) = h.advice {
            let (message, color) = match advice {
                Advice::Brake(speed) => (format!("BRAKE    ↓    {speed} km/h"), 0xff7563),
                Advice::Understeer => ("UNDERSTEER   ·   LIFT".into(), GOLD),
                Advice::Oversteer => ("OVERSTEER   ·   COUNTERSTEER".into(), GOLD),
                Advice::Drift => ("DRIFT".into(), MINT),
            };
            let width = match advice {
                Advice::Oversteer => 344.,
                Advice::Drift => 132.,
                _ => 256.,
            };
            let panel = rounded(600. - width / 2., 98., width, 42., 12.);
            c.fill(&panel, INK, 235);
            c.stroke(&panel, 1.6, color, 255);
            c.text(font, &message, 600., 119., 17., color, 0.75);
        }
        if h.grid != 0 {
            c.dot(600., 240., 53., INK, 221);
            c.text(font, &h.grid.to_string(), 600., 240., 59., GOLD, 0.);
            c.fill(&rounded(428., 320., 344., 40., 10.), INK, 228);
            c.text(
                font,
                "Hold ↑ or W to accelerate",
                600.,
                340.,
                17.,
                PAPER,
                0.,
            );
        }
    } else {
        c.fill(&rounded(351., 150., 498., 500., 24.), INK, 244);
        let done = r.phase == Phase::Result;
        c.text(font, NAMES[r.track.id], 600., 202., 19., GOLD, 1.);
        c.text(
            font,
            &if done {
                format!("FINISH    {} / 7", r.place())
            } else {
                "PAUSED".to_owned()
            },
            600.,
            274.,
            42.,
            PAPER,
            1.,
        );
        let details = if done {
            format!("{}     ·     {} points", clock(r.time), r.points())
        } else {
            "Brake early. Tap Space to slide, then countersteer.".to_string()
        };
        c.text(font, &details, 600., 340., 18., MINT, 0.);
        let sub = if done {
            format!(
                "Best lap   {}     ·     Drift   {}",
                clock(r.lap_one.min(r.time - r.lap_one)),
                r.drift_points
            )
        } else {
            "Use Shift when 5 nitro bars are lit.".to_string()
        };
        c.text(font, &sub, 600., 380., 17., MUTED, 0.);
        button(
            &mut c,
            600.,
            453.,
            342.,
            Play,
            if done {
                "Race again    ·    Return"
            } else {
                "Resume    ·    P"
            },
        );
        button(&mut c, 600., 518., 342., Menu, "Choose circuit    ·    G");
        button(&mut c, 600., 583., 342., Scores, "High scores    ·    L");
    }
    if !racing {
        c.fill(&rounded(50., 727., 1100., 50., 14.), INK, 231);
        c.text(font,"W / ↑  Gas      ·      S / ↓  Brake      ·      A D / ← →  Steer      ·      Space  Drift      ·      Shift  Nitro      ·      Esc  Arcade",600.,752.,17.,PAPER,0.);
    }
    board.draw(&mut c, f, &NAMES[r.track.id].to_uppercase(), "PLACE");
    c.img
}
fn rect(s: &mut Scene, x: f32, y: f32, w: f32, h: f32, rgb: u32) {
    let [a, b, c, d] = [
        vec2(x, y),
        vec2(x + w, y),
        vec2(x + w, y + h),
        vec2(x, y + h),
    ]
    .map(|p| p.extend(800.));
    let col = tint(rgb, 1., 0.);
    s.triangle([a, b, c], col);
    s.triangle([a, c, d], col);
}
// Numeric instruments stay in the mesh stream. Only changes to static
// labels or race state require a full-resolution overlay upload.
fn digits(s: &mut Scene, text: &str, x: f32, y: f32, k: f32, col: u32) {
    let mut x = x;
    for ch in text.bytes() {
        if ch == b':' || ch == b'.' {
            if ch == b':' {
                rect(s, x, y + 4. * k, 2. * k, 2. * k, col);
            }
            rect(
                s,
                x,
                y + if ch == b':' { 10. } else { 14. } * k,
                2. * k,
                2. * k,
                col,
            );
            x += 5. * k;
            continue;
        }
        let mask = [63, 6, 91, 79, 102, 109, 125, 7, 127, 111][(ch - b'0') as usize];
        for (i, (u, v, w, h)) in [
            (1., 0., 7., 2.),
            (7., 1., 2., 7.),
            (7., 8., 2., 7.),
            (1., 14., 7., 2.),
            (0., 8., 2., 7.),
            (0., 1., 2., 7.),
            (1., 7., 7., 2.),
        ]
        .into_iter()
        .enumerate()
        {
            if mask & (1 << i) != 0 {
                rect(s, x + u * k, y + v * k, w * k, h * k, col);
            }
        }
        x += 12. * k;
    }
}
pub fn instruments(s: &mut Scene, r: &Race) {
    digits(s, &clock(r.time), 528., 38., 1.8, PAPER);
    digits(
        s,
        &format!("{:03}", (r.cars[0].speed * 3.6).round() as i32),
        957.,
        703.,
        3.55,
        if r.boost > 0. { MINT } else { PAPER },
    );
    for i in 0..10 {
        let filled = r.nitro * 10. >= i as f32 + 1.;
        let x = 46. + i as f32 * 21. + if i >= 5 { 6. } else { 0. };
        rect(
            s,
            x,
            733.,
            16.,
            21.,
            if filled {
                if r.drifting { GOLD } else { MINT }
            } else {
                0x485676
            },
        );
    }
    for (i, c) in r.cars.iter().enumerate().rev() {
        if c.distance >= r.track.length * LAPS as f32 {
            continue;
        }
        let p = map_pos(&r.track, c.distance);
        let d = if i == 0 { 6. } else { 3.5 };
        rect(
            s,
            p.x - d,
            p.y - d,
            d * 2.,
            d * 2.,
            if i == 0 { MINT } else { RED },
        );
    }
}
