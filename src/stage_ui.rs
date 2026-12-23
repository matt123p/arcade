//! Common HUD, hit testing and start/pause panels for the stage games.
use crate::{
    canvas::*,
    launcher::{GOLD, HOME, MINT, MUTED, PAPER, hit},
    leaderboard::Board,
    music::Theme,
};
use glam::Vec2;
use tiny_skia::Pixmap;
#[derive(Clone, Copy, PartialEq)]
pub enum BossStatus {
    Guardian(u32, u32),
    Fragments(usize),
}

pub enum Style {
    Cabinet {
        boss_status: Option<BossStatus>,
        flight_seconds: Option<u32>,
        bg: u32,
        name: &'static str,
        desc: &'static str,
        tip: &'static str,
        controls: &'static str,
        stat: &'static str,
        count: usize,
        track: Theme,
        selector: i8,
        header_only: bool,
    },
    Climb(&'static str),
    Crossing(&'static str, &'static str),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Button {
    Arcade,
    Scores,
    Sound,
    Pause,
    Quit,
    Start,
}

#[derive(PartialEq)]
pub struct Hud {
    pub phase: Phase,
    pub stage: u32,
    pub score: u32,
    pub lives: u8,
    pub notice: Option<&'static str>,
    pub muted: bool,
    pub hover: Option<Button>,
}

pub struct QuitButton(pub f32, pub f32);
impl QuitButton {
    const WIDTH: f32 = 210.;
    const HEIGHT: f32 = 44.;
    pub fn hit(&self, p: Vec2) -> bool {
        hit(p, self.0, self.1, Self::WIDTH, Self::HEIGHT)
    }
    pub fn draw(&self, c: &mut Canvas, f: &Fonts, hot: bool) {
        let rect = rounded(
            self.0 - Self::WIDTH / 2.,
            self.1 - Self::HEIGHT / 2.,
            Self::WIDTH,
            Self::HEIGHT,
            13.,
        );
        c.fill(&rect, if hot { 0x74334c } else { 0x24213e }, 255);
        c.stroke(&rect, 1.5, 0xff9c91, if hot { 255 } else { 165 });
        c.text(
            &f.sans,
            "Quit Game",
            self.0,
            self.1,
            17.,
            if hot { PAPER } else { 0xffc4bd },
            0.3,
        );
    }
}
pub(crate) const QUIT: QuitButton = QuitButton(600., 524.);

pub fn button(p: Vec2, phase: Phase) -> Option<Button> {
    if HOME.hit(p) {
        Some(Button::Arcade)
    } else if hit(p, 442., 42., 158., 66.) {
        Some(Button::Scores)
    } else if hit(p, 1005., 42., 110., 42.) {
        Some(Button::Sound)
    } else if phase == Phase::Playing && hit(p, 1126., 42., 100., 42.) {
        Some(Button::Pause)
    } else if phase == Phase::Paused && QUIT.hit(p) {
        Some(Button::Quit)
    } else if phase != Phase::Playing && hit(p, 600., 462., 232., 50.) {
        Some(Button::Start)
    } else {
        None
    }
}
const TRACK_ARROWS: [(f32, i8); 2] = [(866., -1), (1166., 1)];
pub fn track_button(p: Vec2) -> i8 {
    TRACK_ARROWS
        .into_iter()
        .find(|&(x, _)| hit(p, x, 775., 44., 44.))
        .map_or(0, |(_, dir)| dir)
}

fn header(c: &mut Canvas, f: &Fonts, h: &Hud, board: &Board, style: &Style, bg: u32) {
    let font = &f.sans;
    c.fill(&rounded(0., 0., 1200., 84., 0.), bg, 255);
    HOME.draw(c, h.hover == Some(Button::Arcade));
    for (b, x, w, label) in [
        (
            Button::Sound,
            1005.,
            110.,
            if h.muted { "FX off" } else { "FX on" },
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
        (804., "LIVES", String::new()),
    ] {
        c.text(font, s, x, 24., 12., GOLD, 2.);
        c.text(font, &n, x, 55., 26., PAPER, 1.);
    }
    if let Style::Cabinet {
        boss_status: Some(status),
        ..
    } = style
    {
        c.text(
            font,
            &format!("STAGE {:02}", h.stage),
            622.,
            24.,
            12.,
            GOLD,
            2.,
        );
        let label = match status {
            BossStatus::Guardian(hp, max) => format!("HP  {hp}/{max}"),
            BossStatus::Fragments(count) => format!("Fragments  {count}"),
        };
        c.text(font, &label, 622., 55., 18., MINT, 0.);
    } else {
        c.text(font, "STAGE", 622., 24., 12., GOLD, 2.);
        c.text(font, &format!("{:02}", h.stage), 622., 55., 26., PAPER, 1.);
    }
    if let Style::Cabinet {
        flight_seconds: Some(seconds),
        ..
    } = style
    {
        c.text(font, "TIME", 900., 24., 12., GOLD, 2.);
        c.text(
            font,
            &crate::canvas::timer(*seconds),
            900.,
            55.,
            18.,
            PAPER,
            0.,
        );
    }
    for i in 0..3 {
        let x = 770. + i as f32 * 34.;
        let color = if i < h.lives { 0xff796d } else { 0x486665 };
        c.dot(x - 5., 51., 7., color, 255);
        c.dot(x + 5., 51., 7., color, 255);
        c.poly(&[(x - 11.5, 54.), (x + 11.5, 54.), (x, 67.)], color);
    }
    if let Style::Cabinet { stat, count, .. } = style {
        c.text(font, stat, 124., 24., 12., MINT, 1.5);
        c.text(font, &count.to_string(), 124., 55., 25., PAPER, 0.);
    }
}

pub fn music_credit(c: &mut Canvas, f: &Fonts, track: Theme, x: f32, y: f32) {
    if track == Theme::Silent {
        return;
    }
    let label = format!("Music   ·   {}   —   {}", track.title(), track.artist());
    let width = label
        .chars()
        .map(|ch| {
            let id = f.sans.glyph_index(ch).unwrap_or_default();
            f.sans.glyph_hor_advance(id).unwrap_or(0) as f32
        })
        .sum::<f32>()
        * 15.
        / f.sans.units_per_em() as f32
        + 32.;
    c.fill(
        &rounded(x - width / 2., y - 14., width, 28., 14.),
        0x08172e,
        225,
    );
    c.text(&f.sans, &label, x, y, 15., MINT, 0.);
}

pub fn overlay(f: &Fonts, h: &Hud, board: &Board, style: Style) -> Pixmap {
    let (bg, name, desc, tip, controls) = match style {
        Style::Cabinet {
            bg,
            name,
            desc,
            tip,
            controls,
            ..
        } => (bg, name, desc, tip, controls),
        Style::Climb(_) => (
            0x123a40,
            "Acorn Ascent",
            "Dodge the acorns and reach the chick at the red flag.",
            "Grab gold-ringed boosts. Jump over red pipes and beetles.",
            "← →  Move     ·     ↑ ↓  Climb     ·     Space  Jump / bounce",
        ),
        Style::Crossing(_, hint) => (
            0x102441,
            "Puddle Dash",
            "Dodge traffic and trains. Ride logs to all three lily pads.",
            hint,
            "Arrows / WASD / click",
        ),
    };
    let compact = matches!(
        style,
        Style::Cabinet {
            header_only: true,
            ..
        }
    );
    let mut c = Canvas::new(1200, if compact { 84 } else { 800 }, 2);
    let font = &f.sans;
    header(&mut c, f, h, board, &style, bg);
    if compact {
        return c.img;
    }
    c.fill(&rounded(0., 750., 1200., 50., 0.), bg, 255);
    let controls_y = if h.phase == Phase::Ready { 787. } else { 775. };
    let center = match style {
        Style::Cabinet {
            track, selector, ..
        } => {
            c.text(
                font,
                "MUSIC     [  PREV     ]  NEXT",
                1016.,
                763.,
                10.,
                GOLD,
                0.8,
            );
            c.text(font, track.title(), 1016., 784., 16., PAPER, 0.);
            for (x, dir) in TRACK_ARROWS {
                let hot = selector == dir;
                c.fill(
                    &rounded(x - 20., 756., 40., 38., 10.),
                    MINT,
                    if hot { 100 } else { 32 },
                );
                let dx = dir as f32 * 4.;
                c.line(
                    &[(x - dx, 767.), (x + dx, 775.), (x - dx, 783.)],
                    2.5,
                    PAPER,
                    255,
                );
            }
            420.
        }
        Style::Climb(level) => {
            c.text(font, level, 130., controls_y, 17., GOLD, 0.);
            710.
        }
        Style::Crossing(level, hint) => {
            c.text(font, level, 118., controls_y, 17., GOLD, 0.);
            c.label(font, hint, 234., controls_y, 15., PAPER);
            912.
        }
    };
    c.text(
        font,
        &match style {
            Style::Cabinet { .. } => {
                format!("{controls}     ·     Esc / P Pause    L Scores")
            }
            Style::Crossing(..) => {
                format!("{controls}   ·   Esc / P Pause   ·   L Scores")
            }
            Style::Climb(_) => {
                format!("{controls}     ·     Esc / P  Pause     ·     L  High scores")
            }
        },
        center,
        controls_y,
        16.,
        PAPER,
        0.,
    );
    if h.phase != Phase::Playing {
        c.fill(&rounded(0., 84., 1200., 666., 0.), bg, 60);
        if h.phase == Phase::Ready {
            let track = match style {
                Style::Cabinet { track, .. } => track,
                Style::Climb(_) => Theme::Acorn,
                Style::Crossing(..) => Theme::Puddle,
            };
            let x = if matches!(style, Style::Cabinet { .. }) {
                center
            } else {
                600.
            };
            music_credit(&mut c, f, track, x, 762.);
        }
        let panel = rounded(
            310.,
            303.,
            580.,
            if h.phase == Phase::Paused { 266. } else { 207. },
            22.,
        );
        c.fill(&panel, bg, 250);
        c.stroke(&panel, 2.5, GOLD, 255);
        if h.phase == Phase::Paused {
            QUIT.draw(&mut c, f, h.hover == Some(Button::Quit));
        }
        let (title, desc, action) = match h.phase {
            Phase::Ready => (name, desc, "Start"),
            Phase::Paused => (
                "Paused",
                "Press R to restart or Esc to visit the arcade.",
                "Resume",
            ),
            Phase::Over => ("Game over", tip, "Try again"),
            Phase::Playing => unreachable!(),
        };
        c.text(&f.serif, title, 600., 354., 41., PAPER, -1.);
        if matches!(style, Style::Cabinet { .. }) && h.phase == Phase::Ready {
            c.text(font, desc, 600., 393., 17., PAPER, 0.);
            c.text(font, tip, 600., 417., 15., MUTED, 0.);
        } else {
            c.text(font, desc, 600., 406., 17., MUTED, 0.);
        }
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
            &format!(
                "{action}   ·   {}",
                if h.phase == Phase::Paused {
                    "P"
                } else {
                    "Space"
                }
            ),
            600.,
            462.,
            19.,
            bg,
            0.,
        );
    } else if let Some(notice) = h.notice {
        c.fill(&rounded(377., 357., 446., 86., 21.), bg, 247);
        c.text(&f.serif, notice, 600., 400., 36., GOLD, 0.);
    }
    board.draw(
        &mut c,
        f,
        &name.to_uppercase(),
        "STAGE",
        matches!(
            style,
            Style::Cabinet {
                flight_seconds: Some(_),
                ..
            }
        ),
    );
    c.img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_updates_match_the_top_of_the_full_overlay() {
        let fonts = Fonts::new();
        let board = Board::default();
        let hud = Hud {
            phase: Phase::Playing,
            stage: 2,
            score: 1250,
            lives: 2,
            notice: None,
            muted: false,
            hover: None,
        };
        let draw = |header_only| {
            overlay(
                &fonts,
                &hud,
                &board,
                Style::Cabinet {
                    boss_status: Some(BossStatus::Guardian(110, 110)),
                    flight_seconds: Some(95),
                    bg: 0x1b103c,
                    name: "Volt Vixen",
                    desc: "",
                    tip: "",
                    controls: "",
                    stat: "C READY",
                    count: 6,
                    track: Theme::Roadway,
                    selector: 0,
                    header_only,
                },
            )
        };
        let full = draw(false);
        let strip = draw(true);
        assert_eq!((strip.width(), strip.height()), (full.width(), 168));
        assert!(full.data().starts_with(strip.data()));
    }
}
