use super::*;
use crate::{
    canvas::{Canvas, Fonts, rounded},
    launcher::{GOLD, INK, MINT, MUTED, PAPER},
    model::{color, ring},
};
use std::f32::consts::TAU;

const CORAL: u32 = 0xff795f;
const SEA: u32 = 0x09273e;

fn mine(c: &mut Canvas, x: f32, y: f32, r: f32) {
    for i in 0..8 {
        let (a, b) = (i as f32 * TAU / 8.).sin_cos();
        let p = (x + r * a, y + r * b);
        c.line(&[(x, y), p], r * 0.14, INK, 255);
        c.dot(p.0, p.1, r * 0.11, 0x10263b, 255);
    }
    c.dot(x, y, r * 0.75, 0x091733, 255);
    c.dot(x - r * 0.08, y - r * 0.1, r * 0.59, 0x324169, 255);
    c.dot(x - r * 0.26, y - r * 0.32, r * 0.15, 0xb4d0fa, 255);
    c.dot(x + r * 0.19, y + r * 0.16, r * 0.26, CORAL, 255);
    c.dot(x + r * 0.16, y + r * 0.11, r * 0.12, GOLD, 255);
}

fn flag(c: &mut Canvas, x: f32, y: f32, k: f32) {
    c.line(
        &[(x - 8. * k, y - 19. * k), (x - 8. * k, y + 18. * k)],
        4. * k,
        PAPER,
        255,
    );
    c.line(
        &[(x - 17. * k, y + 18. * k), (x + 5. * k, y + 18. * k)],
        4. * k,
        INK,
        255,
    );
    c.poly(
        &[
            (x - 7. * k, y - 19. * k),
            (x + 20. * k, y - 10. * k),
            (x - 7. * k, y + 2. * k),
        ],
        0xff553f,
    );
    c.dot(x - 8. * k, y - 20. * k, 3. * k, GOLD, 255);
}

pub fn marquee(c: &mut Canvas, f: &Fonts, x: f32) {
    for i in 0..18 {
        let a = x - 215. + (i * 87 % 423) as f32;
        let y = 170. + (i * 109 % 310) as f32;
        c.stroke(&rounded(a, y, 11., 11., 5.), 2., PAPER, 136);
    }
    for (n, dx, y) in [(1, -138., 275.), (2, -115., 405.), (0, 119., 369.)] {
        c.fill(
            &rounded(x + dx - 52., y - 54., 104., 111., 14.),
            0x104e66,
            255,
        );
        c.fill(
            &rounded(x + dx - 52., y - 59., 104., 106., 14.),
            0x80eedf,
            255,
        );
        if n == 0 {
            flag(c, x + dx, y, 2.);
        } else {
            c.text(
                &f.sans,
                &n.to_string(),
                x + dx,
                y - 5.,
                74.,
                if n == 1 { 0x2167ae } else { 0x087762 },
                0.,
            );
        }
    }
    mine(c, x, 316., 82.);
}

fn ocean(c: &mut Canvas) {
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        0.,
        800.,
        &[(0., 0x147789), (0.45, 0x094560), (1., 0x08172e)],
    );
    for i in 0..11 {
        let x = i as f32 * 150.;
        c.poly(&[(x, 0.), (x + 50., 0.), (x - 250., 570.)], 0x11536b);
    }
    for dir in [-1., 1.] {
        let at = |u: f32, v| (600. + dir * (600. - u), v);
        for i in 0..12 {
            let x = 10. + i as f32 * 24.;
            let y = 724. - (i * 71 % 135) as f32;
            let ink = if i % 3 == 0 { 0xcf5d69 } else { 0x178082 };
            c.line(&[at(x, 760.), at(x - 10., y + 40.), at(x, y)], 8., ink, 218);
            c.line(
                &[
                    at(x - 8., y + 50.),
                    at(x + 14., y + 27.),
                    at(x + 14., y + 9.),
                ],
                6.,
                ink,
                218,
            );
            c.dot(at(x, y).0, y, 5., ink, 255);
            c.dot(
                at(x, 746.).0,
                746.,
                24. + (i * 41 % 34) as f32,
                0x0a2940,
                255,
            );
        }
        for i in 0..6 {
            let x = 66. + (i * 67 % 168) as f32;
            let y = 258. + (i * 119 % 241) as f32;
            let k = if i % 2 == 0 { 1. } else { 0.66 };
            let at = |u: f32, v: f32| at(x + k * u, y + k * v);
            c.poly(
                &[at(-20., 0.), at(0., -12.), at(21., 0.), at(0., 11.)],
                0x248799,
            );
            c.poly(&[at(-18., 0.), at(-32., -10.), at(-32., 10.)], 0x258596);
            c.dot(at(9., -2.).0, at(9., -2.).1, 2., SEA, 255);
        }
    }
    c.fill(&rounded(0., 747., 1200., 53., 0.), SEA, 255);
}

const COVER: usize = 9;
const FLAG: usize = 10;
const MINE: usize = 11;
const HIT: usize = 12;
const WRONG: usize = 13;
const FOCUS: usize = 14;

fn sprite(c: &mut Canvas, f: &Fonts, n: usize) {
    let x = 40. + 80. * n as f32;
    let y = 204.;
    let face = rounded(x - 30., y - 30., 60., 60., 8.);
    if n == FOCUS {
        c.stroke(&face, 4., GOLD, 255);
        return;
    }
    if matches!(n, COVER | FLAG | WRONG) {
        c.fill(&face, 0x12617a, 255);
        c.gradient(
            &rounded(x - 30., y - 31., 60., 55., 8.),
            y - 31.,
            y + 24.,
            &[(0., 0x68dfd4), (1., 0x29a6b0)],
        );
        c.line(&[(x - 20., y - 28.), (x + 20., y - 28.)], 2., PAPER, 134);
    } else {
        c.fill(&face, if n == HIT { CORAL } else { 0x103550 }, 255);
    }
    match n {
        1..=8 => {
            let tint = [
                0, 0x7edcff, 0x80edb3, 0xff9578, 0xcaa8ff, 0xff83b3, 0x60fff3, GOLD, PAPER,
            ][n];
            c.text(&f.sans, &n.to_string(), x, y, 42., tint, 0.);
        }
        FLAG | WRONG => {
            flag(c, x, y, 1.);
            if n == WRONG {
                for side in [-1., 1.] {
                    c.line(
                        &[(x - side * 22., y - 22.), (x + side * 22., y + 22.)],
                        5.,
                        INK,
                        255,
                    );
                }
            }
        }
        MINE | HIT => mine(c, x, y, 24.),
        _ => {}
    }
}

fn clock(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

impl Reef {
    pub(super) fn upload_art(&self, gpu: &Gpu) {
        let mut c = Canvas::new(1200, 800, 2);
        ocean(&mut c);
        c.text(&gpu.fonts.sans,"Click / Space   Reveal      ·      Right-click / F   Flag      ·      Click a number   Clear neighbors      ·      Esc   Arcade",600.,773.,17.,PAPER,0.);
        gpu.circuit(&c.img);
        let mut atlas = Canvas::new(1200, 800, 2);
        for n in 0..=FOCUS {
            sprite(&mut atlas, &gpu.fonts, n);
        }
        atlas.fill(&rounded(420., 391., 360., 110., 20.), SEA, 249);
        atlas.stroke(&rounded(420., 391., 360., 110., 20.), 2., MINT, 255);
        atlas.text(&gpu.fonts.serif, "Paused", 600., 429., 34., PAPER, 0.);
        atlas.text(
            &gpu.fonts.sans,
            "Click or press P to resume",
            600.,
            471.,
            17.,
            MINT,
            0.,
        );
        gpu.overlay(&atlas.img);
    }

    pub(super) fn header(&self, gpu: &Gpu) {
        let mut c = Canvas::new(1200, 148, 2);
        let f = &gpu.fonts;
        c.fill(&rounded(0., 0., 1200., 148., 0.), SEA, 255);
        HOME.draw(&mut c, false);
        c.text(&f.serif, "Reef Sweep", 179., 48., 30., PAPER, -1.);
        for (action, x, w) in BUTTONS {
            let (title, selected) = match action {
                Action::Level(i) => (LEVELS[i], i == self.level),
                Action::Mode => (
                    if self.flag_mode {
                        "Flag mode"
                    } else {
                        "Reveal mode"
                    },
                    self.flag_mode,
                ),
                Action::Pause => (
                    if self.paused() { "Resume" } else { "Pause" },
                    self.paused(),
                ),
                Action::Sound => (if self.muted { "FX off" } else { "FX on" }, false),
                Action::Restart => ("New board", false),
                _ => unreachable!(),
            };
            let face = rounded(x - w * 0.5, 25., w, 46., 13.);
            c.fill(&face, if selected { MINT } else { 0x16445b }, 255);
            c.stroke(&face, 1., MINT, if self.enabled(action) { 145 } else { 30 });
            c.text(
                &f.sans,
                title,
                x,
                48.,
                17.,
                if !self.enabled(action) {
                    0x7997a4
                } else if selected {
                    INK
                } else {
                    PAPER
                },
                0.,
            );
        }
        let best = if self.best[self.level] == 0 {
            "–".into()
        } else {
            clock(self.best[self.level])
        };
        let (message, tint) = match self.board.phase {
            Phase::Ready if self.flag_mode => ("Flag mode  ·  Click to mark mines", GOLD),
            Phase::Ready => ("Pick a tile for a safe start", PAPER),
            Phase::Playing if self.flag_mode => ("Flag mode  ·  Click to mark mines", GOLD),
            Phase::Playing => ("Numbers count neighboring mines", MUTED),
            Phase::Paused => ("Paused", GOLD),
            Phase::Won => ("Reef cleared!   ·   R to play again", MINT),
            Phase::Lost(_) => ("Mine hit!   ·   R to try again", CORAL),
        };
        c.line(&[(26., 87.), (1174., 87.)], 1., MINT, 80);
        flag(&mut c, 47., 117., 0.66);
        c.label(
            &f.sans,
            &format!("{} left", self.board.mines as i32 - self.board.flags as i32),
            68.,
            118.,
            20.,
            GOLD,
        );
        c.label(
            &f.sans,
            &format!("Time   {}", clock(self.shown)),
            210.,
            118.,
            20.,
            PAPER,
        );
        c.text(&f.sans, message, 600., 118., 20., tint, 0.);
        c.label(&f.sans, &format!("Best   {best}"), 854., 118., 20., MINT);
        c.text(
            &f.sans,
            &format!(
                "{} × {}  ·  {} mines",
                self.board.cols, self.board.rows, self.board.mines
            ),
            1092.,
            118.,
            16.,
            MUTED,
            0.,
        );
        // Only replace the header. The cached tile sprites start below it.
        gpu.overlay(&c.img);
    }

    pub(super) fn scene(&self, w: u32, h: u32) -> Scene {
        let mut s = Scene::arcade(w, h, true);
        for i in 0..34 {
            let y =
                730. - (self.time * (15. + (i % 5) as f32 * 6.) + i as f32 * 113.).rem_euclid(570.);
            let x = 34. + (i * 173 % 242) as f32 + 8. * (self.time + y * 0.04).sin();
            ring(
                &mut s,
                vec2(if i % 2 == 0 { x } else { 1200. - x }, y),
                Vec2::splat(3. + (i % 7) as f32),
                80.,
                color(0x96ffff, 0.38),
            );
        }
        s.overlay_piece([0., 0., 1200., 148.], Vec2::ZERO, 1., 1.);
        if self.paused() {
            s.overlay_piece([420., 391., 360., 110.], Vec2::ZERO, 1., 1.);
        } else {
            let (origin, size) = self.grid();
            for (i, cell) in self.board.cells.iter().enumerate() {
                let p = origin
                    + vec2(
                        (i % self.board.cols) as f32 + 0.5,
                        (i / self.board.cols) as f32 + 0.5,
                    ) * size;
                let mut draw = |n| {
                    let x = 40. + 80. * n as f32;
                    s.overlay_piece([x - 32., 172., 64., 64.], p - vec2(x, 204.), size / 64., 1.);
                };
                draw(match self.board.phase {
                    Phase::Lost(n) if n == i => HIT,
                    Phase::Lost(_) if cell.flagged && !cell.mine => WRONG,
                    Phase::Lost(_) if cell.mine && !cell.flagged => MINE,
                    _ if cell.flagged => FLAG,
                    _ if cell.open => cell.clue as usize,
                    _ => COVER,
                });
                if self.cursor == Some(i) && self.board.active() {
                    draw(FOCUS);
                }
            }
        }
        s
    }
}
