use crate::launcher::HOME;
use crate::solitaire::{
    art::*,
    game::{Passes, Pile::*, Rules},
    play::{Button::*, *},
    theme::Theme,
};
use glam::Vec2;
use tiny_skia::{PathBuilder, Pixmap};

const MUTED: u32 = 0xacccc8;

#[derive(Copy, Clone)]
struct Control(Button, f32, f32, f32, &'static str);

pub fn tile_center(theme: Theme) -> Vec2 {
    let i = theme.index();
    Vec2::new(327. + 182. * (i % 4) as f32, 266. + 144. * (i / 4) as f32)
}

pub const THUMB_SCALE: f32 = 0.21;
pub const THUMB_ANGLE: f32 = 6.;
pub const THUMB_OFFSET: Vec2 = Vec2::new(27., -13.);

const ROWS: [f32; 4] = [267., 342., 417., 492.];

fn settings_buttons(p: &Play, r: Rules) -> Vec<Control> {
    let changed = r != p.board.rules;
    let [draw, passes, empty, foundations] = ROWS;
    let mut buttons = if p.modes_open {
        let mut gallery: Vec<_> = Theme::ALL
            .into_iter()
            .map(|theme| {
                let center = tile_center(theme);
                Control(PickTheme(theme), center.x, center.y, 168., theme.name())
            })
            .collect();
        gallery.push(Control(
            Motion,
            342.,
            708.,
            194.,
            if p.draft.animate {
                "Animation on"
            } else {
                "Animation off"
            },
        ));
        gallery
    } else {
        vec![
            Control(
                Choose(Rules {
                    draw_three: false,
                    ..r
                }),
                672.,
                draw,
                154.,
                "One",
            ),
            Control(
                Choose(Rules {
                    draw_three: true,
                    ..r
                }),
                838.,
                draw,
                154.,
                "Three",
            ),
            Control(
                Choose(Rules {
                    passes: Passes::One,
                    ..r
                }),
                634.,
                passes,
                78.,
                "1",
            ),
            Control(
                Choose(Rules {
                    passes: Passes::Three,
                    ..r
                }),
                724.,
                passes,
                78.,
                "3",
            ),
            Control(
                Choose(Rules {
                    passes: Passes::Unlimited,
                    ..r
                }),
                845.,
                passes,
                140.,
                "Unlimited",
            ),
            Control(
                Choose(Rules {
                    any_card: false,
                    ..r
                }),
                672.,
                empty,
                154.,
                "Kings only",
            ),
            Control(
                Choose(Rules {
                    any_card: true,
                    ..r
                }),
                838.,
                empty,
                154.,
                "Any card",
            ),
            Control(
                Choose(Rules {
                    lock_foundations: false,
                    ..r
                }),
                672.,
                foundations,
                154.,
                "Allowed",
            ),
            Control(
                Choose(Rules {
                    lock_foundations: true,
                    ..r
                }),
                838.,
                foundations,
                154.,
                "Locked",
            ),
            Control(Defaults, 369., 621., 168., "Reset defaults"),
        ]
    };
    let top = if p.modes_open { 145. } else { 192. };
    let bottom = if p.modes_open { 708. } else { 621. };
    buttons.extend([
        Control(Settings, 510., top, 168., "Game rules"),
        Control(Modes, 690., top, 168., "Card Designs"),
        Control(Cancel, 609., bottom, 138., "Cancel"),
        Control(
            Confirm,
            805.,
            bottom,
            220.,
            if changed {
                "Apply & start new deal"
            } else if p.draft != p.look {
                "Apply changes"
            } else {
                "Done"
            },
        ),
    ]);
    buttons
}

fn buttons(p: &Play) -> Vec<Control> {
    let scores = Scores(p.board.rules.draw_three);
    if let Some(m) = p.modal {
        return match m {
            Modal::Settings(r) => settings_buttons(p, r),
            Modal::Paused => {
                use crate::pause::{QUIT, RESUME, WIDTH};
                vec![
                    Control(Confirm, RESUME.0, RESUME.1, WIDTH, "Resume"),
                    Control(Quit, QUIT.0, QUIT.1, WIDTH, "Quit Game"),
                ]
            }
            Modal::Help => vec![Control(Confirm, 600., 594., 166., "Got it")],
            Modal::Won => vec![
                Control(scores, 501., 487., 178., "High scores"),
                Control(Confirm, 699., 487., 178., "Play again"),
            ],
            Modal::Scores(_) => vec![
                Control(Scores(false), 512., 191., 162., "Draw One"),
                Control(Scores(true), 688., 191., 162., "Draw Three"),
                Control(Confirm, 600., 692., 166., "Back"),
            ],
            Modal::New | Modal::Restart => vec![
                Control(Cancel, 511., 460., 148., "Cancel"),
                Control(
                    Confirm,
                    689.,
                    460.,
                    170.,
                    if m == Modal::New {
                        "New deal"
                    } else {
                        "Restart"
                    },
                ),
            ],
        };
    }
    let mut b = vec![
        Control(scores, 783., 48., 42., ""),
        Control(Sound, 837., 48., 42., ""),
        Control(Settings, 891., 48., 42., ""),
        Control(Help, 945., 48., 42., ""),
        Control(New, 1051., 48., 146., "New deal"),
        Control(Modes, 170., 742., 184., "Card Designs"),
        Control(Undo, 377., 742., 130., "Undo"),
        Control(Redo, 522., 742., 130., "Redo"),
        Control(Hint, 667., 742., 130., "Hint"),
        Control(Restart, 820., 742., 146., "Restart"),
    ];
    if p.board.finishable() && !p.auto {
        b.push(Control(Finish, 1032., 742., 160., "Finish"));
    }
    b
}

pub(super) fn home_visible(p: &Play) -> bool {
    matches!(p.modal, None | Some(Modal::Won | Modal::Paused))
}

pub fn button_at(p: &Play, xy: Vec2) -> Option<Button> {
    if home_visible(p) && HOME.hit(xy) {
        return Some(Arcade);
    }
    buttons(p).into_iter().find_map(|Control(b, x, y, w, _)| {
        let h = if matches!(b, PickTheme(_)) { 66. } else { 23. };
        ((xy.x - x).abs() < w / 2. && (xy.y - y).abs() < h && p.enabled(b)).then_some(b)
    })
}

fn icon(c: &mut Canvas, button: Button, x: f32, y: f32, col: u32, muted: bool) {
    let t = c.t;
    c.t = t.pre_translate(x, y);
    let mut pb = PathBuilder::new();
    match button {
        Scores(_) => {
            pb.move_to(-6., -9.);
            pb.line_to(6., -9.);
            pb.cubic_to(6., 7., -6., 7., -6., -9.);
            pb.close();
            for side in [-1., 1.] {
                pb.move_to(side * 6., -7.);
                pb.line_to(side * 10., -7.);
                pb.quad_to(side * 10., 0., side * 4., 0.);
            }
            c.line(&[(0., 3.), (0., 9.)], 1.8, col, 255);
            c.line(&[(-5., 9.), (5., 9.)], 1.8, col, 255);
        }
        Modes => {
            c.stroke(&rounded(-5., -10., 14., 20., 2.5), 1.5, col, 255);
            c.line(
                &[(-8., -7.), (-10., -6.), (-10., 6.), (-8., 8.)],
                1.5,
                col,
                255,
            );
            c.star(2., 0., 5., col);
        }
        Settings => {
            for (y, knob) in [(-7., -3.), (0., 4.), (7., -2.)] {
                c.line(&[(-10., y), (knob - 2.5, y)], 1.6, col, 255);
                c.line(&[(knob + 2.5, y), (10., y)], 1.6, col, 255);
                c.stroke(
                    &PathBuilder::from_circle(knob, y, 2.35).unwrap(),
                    1.6,
                    col,
                    255,
                );
            }
        }
        New => {
            c.stroke(&rounded(-9., -8., 12., 15., 2.), 1.6, col, 255);
            c.line(
                &[(6., -5.), (9., -5.), (9., 10.), (-2., 10.)],
                1.6,
                col,
                255,
            );
            c.star(-3., -0.5, 3.6, col);
        }
        Help => {
            pb.move_to(-4., -5.);
            pb.cubic_to(-4., -11., 6., -10., 4., -4.);
            pb.cubic_to(3., -1., 0., -2., 0., 3.);
            c.dot(0., 7., 1.4, col, 255);
        }
        Sound => {
            c.line(
                &[
                    (-9., -3.),
                    (-5., -3.),
                    (0., -8.),
                    (0., 8.),
                    (-5., 3.),
                    (-9., 3.),
                    (-9., -3.),
                ],
                1.8,
                col,
                255,
            );
            if muted {
                for a in [-1., 1.] {
                    c.line(&[(4., -3. * a), (10., 3. * a)], 1.7, col, 255);
                }
            } else {
                pb.move_to(4., -4.);
                pb.quad_to(8., 0., 4., 4.);
                pb.move_to(7., -7.);
                pb.quad_to(14., 0., 7., 7.);
            }
        }
        Undo | Redo => {
            if button == Redo {
                c.t = c.t.pre_scale(-1., 1.);
            }
            c.line(&[(-3., -9.), (-9., -3.), (-3., 3.)], 2., col, 255);
            pb.move_to(-8., -3.);
            pb.line_to(1., -3.);
            pb.cubic_to(12., -3., 12., 8., 2., 8.);
            pb.line_to(-4., 8.);
        }
        Hint => {
            pb.move_to(-3., 4.);
            pb.cubic_to(-3., 1., -7., 0., -7., -4.);
            pb.cubic_to(-7., -13., 7., -13., 7., -4.);
            pb.cubic_to(7., 0., 3., 1., 3., 4.);
            pb.close();
            c.line(&[(-2., 8.), (2., 8.)], 2., col, 255);
        }
        Restart => {
            pb.move_to(-8., -2.);
            pb.cubic_to(-5., -13., 10., -9., 8., 1.);
            pb.cubic_to(7., 10., -4., 11., -8., 5.);
            c.line(&[(-9., -8.), (-9., -2.), (-3., -2.)], 1.8, col, 255);
        }
        _ => {}
    }
    if let Some(p) = pb.finish() {
        c.stroke(&p, 1.9, col, 255);
    }
    c.t = t;
}

fn button(c: &mut Canvas, p: &Play, f: &Fonts, Control(b, x, y, w, label): Control) {
    let hot = Some(b) == p.hover;
    if let PickTheme(theme) = b {
        draw_pair(c, f, theme, x, y, p.draft.theme == theme, hot);
        return;
    }
    let settings_tab = matches!(p.modal, Some(Modal::Settings(_))) && matches!(b, Settings | Modes);
    let tab = settings_tab || matches!(p.modal, Some(Modal::Scores(_))) && matches!(b, Scores(_));
    let selected = matches!(b, Choose(r) if p.modal == Some(Modal::Settings(r)))
        || (settings_tab && ((b == Modes) == p.modes_open))
        || matches!(b, Scores(draw) if p.modal == Some(Modal::Scores(draw)))
        || (b == Motion && p.draft.animate);
    let main = matches!(b, New | Confirm | Finish);
    let enabled = p.enabled(b);
    let shape = rounded(
        x - w / 2.,
        y - 22.,
        w,
        44.,
        if label.is_empty() { 21. } else { 12. },
    );
    let color = if selected {
        0xb1ffe3
    } else if main {
        INK
    } else if !enabled {
        0x779499
    } else {
        WHITE
    };
    if selected {
        c.fill(&shape, 0x15504d, 255);
        c.stroke(&shape, 1.6, 0x7aedc4, 245);
        let x = x - w / 2. + 19.;
        c.line(
            &[(x - 5., y), (x - 1., y + 4.), (x + 6., y - 4.)],
            2.,
            0x8ef4cf,
            255,
        );
    } else if main {
        c.gradient(
            &shape,
            y - 22.,
            y + 22.,
            &[
                (0., if hot { 0xfff4ca } else { 0xffe4a9 }),
                (1., if hot { GOLD } else { 0xeeb66c }),
            ],
        );
    } else {
        c.fill(&shape, if hot { 0x2b5761 } else { 0x0d2938 }, 220);
        c.stroke(
            &shape,
            1.2,
            if hot { GOLD } else { 0xa7ccc5 },
            if hot {
                240
            } else if enabled {
                105
            } else {
                48
            },
        );
    }
    let has_icon = !tab
        && !matches!(
            b,
            Quit | Cancel | Confirm | Finish | Choose(_) | Defaults | Motion
        );
    if has_icon {
        icon(
            c,
            b,
            if label.is_empty() {
                x
            } else if matches!(b, Modes | Scores(_)) {
                x - w * 0.323
            } else if b == New || b == Restart {
                x - w * 0.29
            } else {
                x - w * 0.235
            },
            y,
            if !main && enabled { GOLD } else { color },
            p.muted,
        );
    }
    c.text(
        &f.sans,
        label,
        x + if has_icon {
            14.
        } else if selected {
            8.
        } else {
            0.
        },
        y,
        17.,
        color,
        0.,
    );
}

fn header(c: &mut Canvas, p: &Play, f: &Fonts) {
    c.text(&f.serif, "Tiny Arcade", 166., 40., 27., WHITE, -0.6);
    c.text(&f.sans, "SOLITAIRE", 166., 66., 11., GOLD, 4.6);
    for (x, name, val) in [
        (435., "TIME", timer(p.elapsed as u32)),
        (560., "MOVES", p.moves().to_string()),
        (685., "SCORE", p.score().to_string()),
    ] {
        c.text(&f.sans, name, x, 33., 11., MUTED, 2.2);
        c.text(&f.sans, &val, x, 59., 23., WHITE, 0.);
    }
    for x in [498., 622.] {
        c.line(&[(x, 33.), (x, 62.)], 1., MUTED, 75);
    }
    for (x, end) in [(78., 584.), (616., 1122.)] {
        c.line(&[(x, 94.), (end, 94.)], 1., GOLD, 88);
    }
    c.star(600., 94., 6., GOLD);
}

fn slots(c: &mut Canvas, p: &Play, f: &Fonts) {
    let rules = p.board.rules;
    for pile in PILES {
        let pos = slot(pile);
        let (x, y) = (pos.x, pos.y);
        let r = rounded(x - 62., y - 84., 124., 168., 9.);
        c.fill(&r, 0x021222, 72);
        c.stroke(&r, 1.65, 0x97d0c3, 115);
        match pile {
            Home(i) => c.suit(i, x, y, 42., 0x96c6bc, 113),
            Column(_) if rules.any_card => c.text(&f.sans, "Any", x, y, 20., 0x568581, 0.),
            Column(_) => c.text(&f.serif, "K", x, y, 30., 0x568581, 0.),
            Stock => {
                if p.board.can_draw() {
                    icon(c, Restart, x, y, 0x87b9af, false);
                } else if !p.board.waste.is_empty() {
                    c.text(&f.sans, "No passes", x, y, 15., MUTED, 0.);
                }
                let count = p.board.stock.len();
                let status = match rules.passes.limit() {
                    Some(limit) => {
                        format!("{count} left  ·  Pass {}/{}", p.board.recycles + 1, limit)
                    }
                    None if rules.draw_three => format!("{count} left  ·  Draw 3"),
                    None => format!("{count} left"),
                };
                c.text(&f.sans, &status, x, 309., 14., MUTED, 0.);
            }
            Waste => {
                c.stroke(&rounded(x - 17., y - 16., 24., 35., 3.), 2., MUTED, 70);
                c.stroke(&rounded(x - 8., y - 22., 24., 35., 3.), 2., MUTED, 70);
            }
        }
    }
}

fn high_scores(c: &mut Canvas, p: &Play, f: &Fonts, draw_three: bool) {
    let entries = p.scores.entries(draw_three);
    let mint = 0x89f3d1;
    if entries.is_empty() {
        let t = c.t;
        c.t = t.pre_translate(600., 368.).pre_scale(2.6, 2.6);
        icon(c, Scores(draw_three), 0., 0., GOLD, false);
        c.t = t;
        c.star(546., 352., 5., GOLD);
        c.star(654., 352., 5., GOLD);
        c.text(&f.serif, "No wins yet", 600., 438., 24., WHITE, 0.);
        let draw = if draw_three { "Draw Three" } else { "Draw One" };
        c.text(
            &f.sans,
            &format!("Win a {draw} deal to earn a place here."),
            600.,
            479.,
            17.,
            MUTED,
            0.,
        );
    } else {
        let columns = [346., 458., 588., 714., 840.];
        for (x, label) in columns
            .into_iter()
            .zip(["RANK", "SCORE", "TIME", "MOVES", "DESIGN"])
        {
            c.text(&f.sans, label, x, 245., 12., MUTED, 1.7);
        }
        c.line(&[(296., 264.), (904., 264.)], 1., GOLD, 105);
        for (i, entry) in entries.iter().enumerate() {
            let rank = i + 1;
            let y = 286. + 36. * i as f32;
            let current = p.board.rules.draw_three == draw_three && p.win_rank == Some(rank);
            let row = rounded(296., y - 17., 608., 34., 9.);
            if current {
                c.fill(&row, 0x15504d, 255);
                c.stroke(&row, 1.2, mint, 185);
            } else if i % 2 == 0 {
                c.fill(&row, 0x031727, 85);
            }
            if let Some(&medal) = [GOLD, 0xdce5f1, 0xe5a27d].get(i) {
                c.dot(columns[0], y, 13., medal, 255);
                c.text(&f.sans, &rank.to_string(), columns[0], y, 16., INK, 0.);
            } else {
                c.text(&f.sans, &rank.to_string(), columns[0], y, 17., MUTED, 0.);
            }
            let color = if current { mint } else { WHITE };
            c.text(
                &f.sans,
                &entry.points().to_string(),
                columns[1],
                y,
                18.,
                GOLD,
                0.,
            );
            c.text(
                &f.sans,
                &timer(entry.seconds),
                columns[2],
                y,
                17.,
                color,
                0.,
            );
            c.text(
                &f.sans,
                &entry.moves.to_string(),
                columns[3],
                y,
                17.,
                color,
                0.,
            );
            c.text(&f.sans, entry.theme.name(), columns[4], y, 17., color, 0.);
        }
    }
    if p.paused() {
        return;
    }
    c.text(
        &f.sans,
        "Top 10 wins   ·   1 bonus point per second under 10 minutes",
        600.,
        646.,
        15.,
        MUTED,
        0.,
    );
}

pub(super) fn modal_size(p: &Play, m: Modal) -> (f32, f32) {
    match m {
        Modal::Settings(_) if p.modes_open => (780., 720.),
        Modal::Settings(_) => (710., 600.),
        Modal::Help => (610., 494.),
        Modal::Won => (510., 298.),
        Modal::Scores(_) | Modal::Paused => (690., 680.),
        _ => (484., 224.),
    }
}

fn modal(c: &mut Canvas, p: &Play, f: &Fonts, m: Modal, prompts: crate::prompts::Prompts) {
    c.fill(&rounded(0., 0., 1200., 800., 0.), 0x010e1b, 165);
    let (w, h) = modal_size(p, m);
    let top = 400. - h * 0.5;
    let r = rounded(600. - w * 0.5, top, w, h, 24.);
    c.gradient(&r, top, top + h, &[(0., 0x174651), (1., 0x081f30)]);
    c.stroke(&r, 1.5, GOLD, 148);
    if !matches!(m, Modal::Settings(_)) {
        c.star(600., top + 31., 9., GOLD);
    }
    let title = match m {
        Modal::Settings(_) => "Game settings",
        Modal::Paused => "Paused",
        Modal::Help => "How to play",
        Modal::Won => "You won!",
        Modal::Scores(_) => "High scores",
        Modal::Restart => "Restart this deal?",
        Modal::New => "Start a new deal?",
    };
    let title_y = if matches!(m, Modal::Settings(_)) {
        top + 46.
    } else {
        top + 70.
    };
    c.text(&f.serif, title, 600., title_y, 29., WHITE, -0.3);
    match m {
        Modal::Paused => {
            let three = p.board.rules.draw_three;
            c.text(
                &f.sans,
                if three {
                    "High scores   ·   Draw Three"
                } else {
                    "High scores   ·   Draw One"
                },
                600.,
                192.,
                21.,
                GOLD,
                0.,
            );
            high_scores(c, p, f, three);
        }
        Modal::Scores(draw_three) => high_scores(c, p, f, draw_three),
        Modal::Settings(draft) if p.modes_open => {
            let note = if draft != p.board.rules {
                "Your rule changes will start a new deal."
            } else {
                "Changing the cards keeps your current deal."
            };
            c.text(
                &f.sans,
                note,
                600.,
                651.,
                16.,
                if draft != p.board.rules { GOLD } else { MUTED },
                0.,
            );
        }
        Modal::Settings(draft) => {
            for (y, (heading, detail)) in ROWS.into_iter().zip([
                ("Cards per draw", "How many cards to turn over."),
                ("Stock passes", "Includes the first pass through the deck."),
                ("Empty columns", "Which cards can start a column."),
                ("Foundation moves", "Can cards return to the columns?"),
            ]) {
                c.line(&[(285., y - 37.), (915., y - 37.)], 1., MUTED, 48);
                c.label(&f.sans, heading, 285., y - 10., 18., WHITE);
                c.label(&f.sans, detail, 285., y + 13., 14., MUTED);
            }
            c.line(&[(285., 530.), (915., 530.)], 1., MUTED, 48);
            let changed = draft != p.board.rules;
            let note = if changed && p.moves() > 0 {
                "Starting a new deal will replace your current game."
            } else {
                "Rule changes take effect when you start a new deal."
            };
            c.text(
                &f.sans,
                note,
                600.,
                562.,
                16.,
                if changed { GOLD } else { MUTED },
                0.,
            );
        }
        Modal::Help => {
            let r = p.board.rules;
            let draw = if r.draw_three {
                "Draw up to three cards."
            } else {
                "Draw one card."
            };
            let passes = match r.passes {
                Passes::One => "One stock pass.",
                Passes::Three => "Three stock passes.",
                Passes::Unlimited => "Unlimited stock passes.",
            };
            let stock = format!("{draw} {passes}");
            for (i, (heading, a, b)) in [
                (
                    "Build the foundations",
                    "Start each suit with its ace and build up to the king.",
                    if r.lock_foundations {
                        "Cards stay there. Move all 52 cards to the foundations."
                    } else {
                        "You can move cards back. Get all 52 onto foundations."
                    },
                ),
                (
                    "Arrange the columns",
                    "Build down in alternating colors. Move cards or runs.",
                    if r.any_card {
                        "Any card can start an empty column."
                    } else {
                        "Only kings can start an empty column."
                    },
                ),
                (
                    "Move and draw",
                    prompts.choose(
                        "Drag or click to move. Double-click to send a card home.",
                        "Move the cursor with the stick. Hold A to drag a card.",
                        "Drag or tap to move. Double-tap to send a card home.",
                    ),
                    &stock,
                ),
                (
                    prompts.choose("Shortcuts", "Controller", "Table controls"),
                    prompts.choose(
                        "Space draws. Z undoes, Y redoes and H gives a hint.",
                        "X draws. Y undoes. Select opens high scores.",
                        "Tap the stock to draw. Use Undo or Redo to revisit a move.",
                    ),
                    prompts.choose(
                        "S opens settings, L shows high scores and F finishes.",
                        "Press Start to pause or B to go back.",
                        "Tap Hint for a suggestion or the trophy for high scores.",
                    ),
                ),
            ]
            .iter()
            .enumerate()
            {
                let y = top + 121. + i as f32 * 79.;
                c.text(&f.sans, heading, 600., y, 17., GOLD, 0.);
                c.text(&f.sans, a, 600., y + 24., 16., WHITE, 0.);
                c.text(&f.sans, b, 600., y + 45., 16., WHITE, 0.);
            }
        }
        Modal::Won => {
            c.text(
                &f.sans,
                &format!(
                    "{} moves   ·   {}   ·   {} points",
                    p.moves(),
                    timer(p.elapsed as u32),
                    p.score()
                ),
                600.,
                374.,
                19.,
                GOLD,
                0.,
            );
            let note = match p.win_rank {
                Some(1) => "New high score!".to_owned(),
                Some(rank) => format!("You placed #{rank} in the top 10!"),
                None => "All four suits complete!".to_owned(),
            };
            c.text(&f.sans, &note, 600., 417., 18., 0x89f3d1, 0.);
        }
        Modal::New | Modal::Restart => {
            c.text(
                &f.sans,
                "Your progress on this deal will be lost.",
                600.,
                top + 118.,
                17.,
                MUTED,
                0.,
            );
        }
    }
}

pub fn draw(p: &Play, f: &Fonts, prompts: crate::prompts::Prompts) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    header(&mut c, p, f);
    if let Some(m) = p.modal {
        modal(&mut c, p, f, m, prompts);
    } else {
        slots(&mut c, p, f);
        if !p.notice.is_empty() {
            c.text(&f.sans, &p.notice, 600., 704., 16., GOLD, 0.);
        }
    }
    if p.credit.visible() && p.modal.is_none() {
        crate::stage_ui::music_credit(&mut c, f, crate::music::Theme::Solitaire, 600., 783.);
    }
    if home_visible(p) {
        HOME.draw(&mut c, p.hover == Some(Arcade));
    }
    for ctl in buttons(p) {
        button(&mut c, p, f, ctl);
    }
    c.img
}

// Build the picker thumbnails once. Hovering over a tile only repaints the UI.
fn draw_pair(c: &mut Canvas, f: &Fonts, theme: Theme, x: f32, y: f32, selected: bool, hot: bool) {
    use std::sync::OnceLock;
    use tiny_skia::{FilterQuality, PixmapPaint, Transform};
    static PAIRS: OnceLock<Vec<[Pixmap; 2]>> = OnceLock::new();
    let all = PAIRS.get_or_init(|| {
        Theme::ALL
            .into_iter()
            .map(|theme| {
                let back = theme.back();
                let mut cards = [card_art(f, 0, theme), back];
                let mut mask = tiny_skia::Mask::new(300, 420).unwrap();
                mask.fill_path(
                    &rounded(0., 0., 100., 140., 7.),
                    tiny_skia::FillRule::Winding,
                    true,
                    Transform::from_scale(3., 3.),
                );
                for card in &mut cards {
                    card.apply_mask(&mask);
                }
                cards
            })
            .collect()
    });
    let pair = &all[theme.index()];
    let r = rounded(x - 84., y - 66., 168., 132., 13.);
    let mint = 0x89f3d1;
    c.fill(
        &r,
        if selected {
            0x15504d
        } else if hot {
            0x244759
        } else {
            0x0b2434
        },
        255,
    );
    c.stroke(
        &r,
        if selected { 2. } else { 1. },
        if selected {
            mint
        } else if hot {
            GOLD
        } else {
            0x416071
        },
        255,
    );
    let paint = PixmapPaint {
        quality: FilterQuality::Bilinear,
        ..Default::default()
    };
    for (i, card) in pair.iter().enumerate() {
        let side = if i == 0 { -1. } else { 1. };
        let t =
            c.t.pre_translate(x + side * THUMB_OFFSET.x, y + THUMB_OFFSET.y)
                .pre_rotate(THUMB_ANGLE * side)
                .pre_scale(THUMB_SCALE, THUMB_SCALE)
                .pre_translate(-150., -210.);
        c.img.draw_pixmap(0, 0, card.as_ref(), &paint, t, None);
    }
    if selected {
        c.dot(x + 68., y - 50., 9., mint, 255);
        c.line(
            &[(x + 64., y - 50.), (x + 67., y - 47.), (x + 73., y - 53.)],
            2.,
            INK,
            255,
        );
    }
    c.text(
        &f.sans,
        theme.name(),
        x,
        y + 49.,
        16.,
        if selected { mint } else { WHITE },
        0.,
    );
}
