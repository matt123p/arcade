mod game;
mod levels;
mod visuals;
use crate::{
    audio::Audio,
    leaderboard::Board,
    render::{Gpu, Scene},
    stage_ui::{self, Button, Hud},
};
use game::{Cue, Game, Phase};
use glam::Vec2;
#[cfg(any(target_os = "windows", target_os = "linux"))]
pub(crate) use visuals::PALETTES;
pub use visuals::{attract, marquee};
use winit::keyboard::KeyCode;

const MUTE_FILE: &str = "acorn-mute.txt";
const TABLE: &str = "acorn-scores.txt";
const TICKS_PER_SECOND: u32 = 120;
const STEP: f32 = 1. / TICKS_PER_SECOND as f32;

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
    pub(crate) fn quit(&mut self) {
        self.game = Game::new();
        self.elapsed = 0.;
    }
    pub fn paused(&self) -> bool {
        self.game.phase == Phase::Paused
    }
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
    pub(crate) fn demo() -> Self {
        let mut game = Self::load();
        game.game.start();
        game
    }
    pub(crate) fn demo_step(&mut self) {
        self.game.demo_input();
        self.tick(STEP, None);
    }
    pub fn load() -> Self {
        let mut game = Self::new(Board::load(TABLE));
        game.muted = crate::storage::load_mute(MUTE_FILE);
        game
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
        stage_ui::button(self.mouse, self.game.phase)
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
            Some(Button::Sound) => crate::storage::toggle_mute(MUTE_FILE, &mut self.muted),
            Some(Button::Quit) => {
                self.quit();
                return true;
            }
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
            Escape if down && g.phase == Phase::Playing => g.pause(),
            Escape | F1 if down => {
                g.pause();
                return true;
            }
            KeyL if down => self.scores(),
            KeyM if down => crate::storage::toggle_mute(MUTE_FILE, &mut self.muted),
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
            self.board
                .finish_with_time(g.score, g.stage, Some(g.played_ticks / TICKS_PER_SECOND));
        }
        for cue in g.sounds.drain(..) {
            if !self.muted
                && let Some(a) = audio
            {
                match cue {
                    Cue::Bounce => a.sweep(244., 1120., 0.29),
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
            prompts: gpu.prompts,
            phase: g.phase,
            stage: g.stage,
            score: g.score,
            lives: g.lives,
            notice: (g.clear > 0.).then_some("Chick rescued!"),
            muted: self.muted,
            hover: self.button(),
        };
        if std::mem::take(&mut self.board.dirty) || self.hud.as_ref() != Some(&hud) {
            gpu.overlay(&stage_ui::overlay(
                &gpu.fonts,
                &hud,
                &self.board,
                stage_ui::Style::Climb(g.level.name),
            ));
            self.hud = Some(hud);
        }
        let mut s = Scene::arcade(w, h, true);
        visuals::field(&mut s, g);
        s.layers.ascent = Some(levels::stage_index(g.stage));
        s.layers.popup = if self.board.visible() || g.phase == Phase::Paused {
            Some(crate::leaderboard::PANEL)
        } else if g.phase != Phase::Playing {
            Some([306., 299., 588., 215.])
        } else {
            None
        };
        s.controls(true);
        s
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview(mode: &str, stage: u32, seconds: Option<f32>) -> Self {
        let mut p = Self::new(Board::default());
        p.game.stage = stage.clamp(1, levels::LEVELS.len() as u32);
        p.game.setup();
        if mode == "ascent" {
            p.game.start();
            if let Some(t) = seconds {
                p.tick(t.clamp(0., 60.), None);
                return p;
            }
            if p.game.stage != 1 {
                p.tick(0.58, None);
                return p;
            }
            p.game.input.left = true;
            for i in 0..267 {
                p.game.input.up = i < 200;
                if i == 230 {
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
        p.tick(1.1, None);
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
        assert!(p.board.best_seconds().unwrap() > 1);
        assert_eq!(p.board.best(), 500);
    }
}
