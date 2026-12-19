mod game;
mod visuals;
use crate::{
    audio::Audio,
    launcher::hit,
    leaderboard::Board,
    render::{Gpu, Scene},
};
use game::{Cue, Game, Phase};
use glam::Vec2;
pub use visuals::{attract, marquee};
use winit::keyboard::KeyCode;

const TABLE: &str = "acorn-scores.txt";
const STEP: f32 = 1. / 120.;

#[derive(Clone, Copy, PartialEq)]
enum Button {
    Arcade,
    Scores,
    Sound,
    Pause,
    Start,
}

#[derive(PartialEq)]
struct Hud {
    phase: Phase,
    stage: u32,
    score: u32,
    lives: u8,
    clear: bool,
    muted: bool,
    hover: Option<Button>,
}

pub struct Climb {
    game: Game,
    pub board: Board,
    hud: Option<Hud>,
    landscape: Option<u32>,
    muted: bool,
    mouse: Vec2,
    elapsed: f32,
}
impl Climb {
    fn new(board: Board) -> Self {
        Self {
            game: Game::new(),
            board,
            hud: None,
            landscape: None,
            muted: false,
            mouse: Vec2::splat(-1.),
            elapsed: 0.,
        }
    }
    pub fn load() -> Self {
        Self::new(Board::load(TABLE))
    }
    pub fn show(&mut self, p: Vec2) {
        self.mouse = p;
        self.hud = None;
        self.landscape = None;
    }
    pub fn persist(&mut self) {
        self.board.persist(TABLE);
    }
    pub fn focus_lost(&mut self) {
        self.game.pause();
    }
    pub fn pointer(&mut self, p: Vec2) {
        self.mouse = p;
    }
    fn button(&self) -> Option<Button> {
        let p = self.mouse;
        if hit(p, 87., 42., 126., 42.) {
            Some(Button::Arcade)
        } else if hit(p, 442., 42., 158., 66.) {
            Some(Button::Scores)
        } else if hit(p, 1005., 42., 110., 42.) {
            Some(Button::Sound)
        } else if self.game.phase == Phase::Playing && hit(p, 1126., 42., 100., 42.) {
            Some(Button::Pause)
        } else if self.game.phase != Phase::Playing && hit(p, 600., 462., 232., 50.) {
            Some(Button::Start)
        } else {
            None
        }
    }
    pub fn interactive(&self) -> bool {
        if self.board.visible() {
            return self.board.interactive(self.mouse);
        }
        self.button().is_some()
    }
    fn scores(&mut self) {
        self.game.pause();
        self.board.open();
    }
    pub fn click(&mut self) -> bool {
        if self.board.visible() {
            self.board.click(self.mouse);
            return false;
        }
        match self.button() {
            Some(Button::Arcade) => {
                self.game.pause();
                return true;
            }
            Some(Button::Scores) => self.scores(),
            Some(Button::Sound) => self.muted = !self.muted,
            Some(Button::Pause) => self.game.pause(),
            Some(Button::Start) => self.game.start(),
            None => {}
        }
        false
    }
    pub fn key(&mut self, key: KeyCode, down: bool) -> bool {
        use KeyCode::*;
        let g = &mut self.game;
        match key {
            Escape | F1 if down => {
                g.pause();
                return true;
            }
            KeyL if down => self.scores(),
            KeyM if down => self.muted = !self.muted,
            KeyR if down && g.phase == Phase::Paused => {
                *g = Game::new();
                g.start();
            }
            KeyP if down => match g.phase {
                Phase::Playing => g.pause(),
                Phase::Paused => g.start(),
                _ => {}
            },
            Space | Enter if down && g.phase != Phase::Playing => g.start(),
            Space if down => g.input.jump = true,
            ArrowLeft | KeyA => g.input.left = down,
            ArrowRight | KeyD => g.input.right = down,
            ArrowUp | KeyW => g.input.up = down,
            ArrowDown | KeyS => g.input.down = down,
            _ => {}
        }
        false
    }
    pub fn tick(&mut self, dt: f32, audio: Option<&Audio>) -> bool {
        let g = &mut self.game;
        let playing = g.phase == Phase::Playing;
        self.elapsed += dt;
        while self.elapsed >= STEP {
            g.step(STEP);
            self.elapsed -= STEP;
        }
        if playing && g.phase == Phase::Over {
            self.board.finish(g.score, g.stage);
        }
        for cue in g.sounds.drain(..) {
            if !self.muted
                && let Some(a) = audio
            {
                match cue {
                    Cue::Jump => a.sweep(285., 698., 0.145),
                    Cue::Collect => a.sweep(840., 1250., 0.15),
                    Cue::Hurt => a.sweep(289., 50., 0.36),
                    Cue::Dodge => a.sweep(584., 944., 0.1),
                    Cue::Clear => a.play(crate::solitaire::play::Sound::Win),
                }
            }
        }
        g.phase != Phase::Paused
    }
    pub fn render(&mut self, gpu: &Gpu, w: u32, h: u32) -> Scene {
        let g = &self.game;
        if self.landscape != Some(g.stage) {
            gpu.circuit(&visuals::landscape(g.stage));
            self.landscape = Some(g.stage);
        }
        let hud = Hud {
            phase: g.phase,
            stage: g.stage,
            score: g.score,
            lives: g.lives,
            clear: g.clear > 0.,
            muted: self.muted,
            hover: self.button(),
        };
        if std::mem::take(&mut self.board.dirty) || self.hud.as_ref() != Some(&hud) {
            gpu.overlay(&visuals::overlay(&gpu.fonts, &hud, &self.board));
            self.hud = Some(hud);
        }
        let mut s = Scene::arcade(w, h, true);
        visuals::field(&mut s, g);
        s.controls(true);
        s
    }
    pub fn preview(mode: &str) -> Self {
        let mut p = Self::new(Board::default());
        if mode == "ascent" {
            p.game.start();
            p.game.input.left = true;
            for i in 0..403 {
                p.game.input.up = i < 200;
                if i == 365 {
                    p.game.input.jump = true;
                }
                p.tick(STEP, None);
            }
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn last_hit_opens_initials_once_and_restart_keeps_the_table() {
        let mut p = Climb::new(Board::default());
        p.game.start();
        p.game.score = 500;
        for _ in 0..150 {
            p.tick(0.25, None);
            if p.game.phase == Phase::Over {
                break;
            }
        }
        assert_eq!(p.game.phase, Phase::Over);
        assert!(p.board.visible());
        p.board.click(glam::vec2(600., 555.));
        p.board.click(glam::vec2(600., 669.));
        p.tick(0.25, None);
        assert!(!p.board.visible());
        p.key(KeyCode::Space, true);
        assert_eq!(p.game.lives, 3);
        assert_eq!(p.game.score, 0);
        assert_eq!(p.board.best(), 500);
    }
}
