use super::*;
use crate::{
    canvas::{Canvas, Fonts, rounded},
    launcher::{GOLD, INK, MINT, MUTED, PAPER},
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

const COVER: usize = 9;
const FLAG: usize = 10;
const MINE: usize = 11;
const HIT: usize = 12;
const WRONG: usize = 13;
const FLAGGED_MINE: usize = 14;
const FOCUS: usize = 15;

fn sprite_x(n: usize) -> f32 {
    // Fit all 16 tile sprites across the 1200-pixel atlas.
    38. + 75. * n as f32
}

fn sprite(c: &mut Canvas, f: &Fonts, n: usize) {
    let x = sprite_x(n);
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
        FLAGGED_MINE => {
            mine(c, x - 4., y + 4., 21.);
            flag(c, x + 16., y - 15., 0.55);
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
        ocean::paint(&mut c, self.grid(), &self.board);
        let controls = gpu.prompts.choose(
            "Click / Space   Reveal      ·      Right-click / F   Flag      ·      \
             Click a number   Clear neighbors      ·      Esc   Pause      ·      L   Scores",
            "D-pad to move    ·    A to reveal or clear neighbors    ·    X to flag    ·    Start to pause",
            "Tap a tile to reveal it    ·    Switch modes to flag mines    ·    Tap a number to clear neighbors",
        );
        c.text(&gpu.fonts.sans, controls, 600., 773., 17., PAPER, 0.);
        gpu.circuit(&c.img);
        let mut atlas = Canvas::new(1200, 800, 2);
        ocean::sprites(&mut atlas);
        crate::stage_ui::music_credit(
            &mut atlas,
            &gpu.fonts,
            crate::music::Theme::Bossa,
            600.,
            360.,
        );
        for n in 0..=FOCUS {
            sprite(&mut atlas, &gpu.fonts, n);
        }
        gpu.overlay(&atlas.img);
    }

    pub(super) fn header(&self, gpu: &Gpu) {
        let panel = self.paused() || self.scores_visible();
        let mut c = Canvas::new(1200, if panel { 800 } else { 148 }, 2);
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
            Phase::Ready | Phase::Playing if self.flag_mode => (
                gpu.prompts.choose(
                    "Flag mode  ·  Click to mark mines",
                    "X to mark mines",
                    "Flag mode  ·  Tap to mark mines",
                ),
                GOLD,
            ),
            Phase::Ready => ("Pick a tile for a safe start", PAPER),
            Phase::Playing => ("Numbers count neighboring mines", MUTED),
            Phase::Paused => ("Paused", GOLD),
            Phase::Won => (
                gpu.prompts.choose(
                    "Reef cleared!   ·   R to play again",
                    "Reef cleared!   ·   A to replay",
                    "Reef cleared!   ·   Tap New board",
                ),
                MINT,
            ),
            Phase::Lost(_) => (
                gpu.prompts.choose(
                    "Mine hit!   ·   R to try again",
                    "Mine hit!   ·   A to retry",
                    "Mine hit!   ·   Tap New board",
                ),
                CORAL,
            ),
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
        c.stroke(&rounded(816., 97., 170., 42., 12.), 1.5, MINT, 180);
        c.text(
            &f.sans,
            &format!("Best   {best}"),
            901.,
            118.,
            19.,
            MINT,
            0.,
        );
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
        // A modal temporarily replaces the sprite atlas. Restore it when play resumes.
        if panel {
            self.scores[self.level].draw(
                &mut c,
                f,
                &format!("REEF SWEEP   ·   {}", LEVELS[self.level].to_uppercase()),
                "",
                self.paused(),
                gpu.prompts,
            );
        }
        gpu.overlay(&c.img);
    }

    pub(super) fn scene(&self, w: u32, h: u32) -> Scene {
        let mut s = Scene::arcade(w, h, true);
        ocean::animate(&mut s, self.time, self.grid().0.x);
        s.overlay_piece([0., 0., 1200., 148.], Vec2::ZERO, 1., 1.);
        if self.credit.visible() {
            s.overlay_piece([360., 344., 480., 32.], vec2(0., 373.), 1., 1.);
        }
        s.begin_actors();
        if !self.paused() {
            let (origin, size) = self.grid();
            let center = |i: usize| {
                origin
                    + vec2(
                        (i % self.board.cols) as f32 + 0.5,
                        (i / self.board.cols) as f32 + 0.5,
                    ) * size
            };
            for i in 0..self.board.cells.len() {
                let p = center(i);
                let mut draw = |n: usize, scale: f32, alpha: f32| {
                    let x = sprite_x(n);
                    s.overlay_piece(
                        [x - 32., 172., 64., 64.],
                        p - vec2(x, 204.),
                        size / 64. * scale,
                        alpha,
                    );
                };
                let face = self.sprite(i);
                if let Some(flip) = self.flips[i].filter(|f| self.time < f.start + FLIP) {
                    let t = ((self.time - flip.start) / FLIP).max(0.);
                    if t == 0. {
                        draw(flip.from, 1., 1.);
                    } else {
                        let wave = (t * TAU * 0.5).sin();
                        draw(face, 1. - 0.18 * (1. - t).powi(3) + 0.06 * wave, 1.);
                        let cover = (1. - t * 1.65).max(0.);
                        draw(flip.from, cover.sqrt(), cover);
                        draw(FOCUS, 0.85 + 0.24 * t, wave * 0.8);
                    }
                } else {
                    draw(face, 1., 1.);
                }
                if self.cursor == Some(i) && self.board.active() {
                    draw(FOCUS, 1., 1.);
                }
            }
            for &(i, start) in &self.bursts {
                let t = (self.time - start) / BURST;
                let p = center(i);
                for j in 0..7 {
                    let angle = j as f32 * TAU / 7. + i as f32;
                    let spread = Vec2::from_angle(angle) * (0.15 + 0.72 * t.sqrt());
                    let rise = t * t * (0.55 + (j % 3) as f32 * 0.27);
                    let pos = p + (spread - Vec2::Y * rise) * size;
                    let radius = size * (0.055 + (j % 3) as f32 * 0.024);
                    if pos.y > 148. + radius {
                        ocean::bubble(&mut s, pos, radius, 1. - t * t);
                    }
                }
            }
        }
        s
    }

    pub(super) fn sprite(&self, i: usize) -> usize {
        let cell = self.board.cells[i];
        match self.board.phase {
            Phase::Lost(n) if n == i => HIT,
            Phase::Lost(_) if cell.flagged && !cell.mine => WRONG,
            Phase::Lost(_) | Phase::Won if cell.mine && cell.flagged => FLAGGED_MINE,
            Phase::Lost(_) if cell.mine => MINE,
            _ if cell.flagged => FLAG,
            _ if cell.open => cell.clue as usize,
            _ => COVER,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flagged_mines_stay_hidden_until_the_board_is_revealed() {
        let mut reef = Reef::new(184);
        reef.board.phase = Phase::Playing;
        reef.board.cells[0].mine = true;
        reef.board.mark(0);
        reef.board.mark(1);
        reef.board.cells[2].mine = true;
        reef.board.cells[3].mine = true;
        assert_eq!(reef.sprite(0), FLAG);
        assert_eq!(reef.sprite(1), FLAG);

        reef.board.phase = Phase::Lost(2);
        assert_eq!(reef.sprite(0), FLAGGED_MINE);
        assert_eq!(reef.sprite(1), WRONG);
        assert_eq!(reef.sprite(2), HIT);
        assert_eq!(reef.sprite(3), MINE);

        reef.board.phase = Phase::Won;
        assert_eq!(reef.sprite(0), FLAGGED_MINE);
    }
}
