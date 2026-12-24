mod frog;
mod game;
mod objects;
mod visuals;
mod weather;
use crate::{
    audio::Audio,
    launcher::hit,
    leaderboard::Board,
    render::{Gpu, Scene},
    stage_ui::{self, Button, Hud},
};
use game::{Cue, Direction, Effect, Game, Phase, STEP};
use glam::Vec2;
pub use visuals::{attract, marquee};
use winit::keyboard::KeyCode;

const MUTE_FILE: &str = "puddle-mute.txt";
const TABLE: &str = "puddle-scores.txt";

pub struct Crossing {
    game: Game,
    pub board: Board,
    hud: Option<Hud>,
    landscape: Option<u32>,
    muted: bool,
    mouse: Vec2,
    elapsed: f32,
}
impl Crossing {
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
        game.game.set_stage(2);
        game.game.start();
        game
    }
    pub(crate) fn demo_step(&mut self, i: u32) {
        // Check a little beyond landing so the frog can safely wait for its next hop.
        if i.is_multiple_of(42) && self.game.effect.is_none() {
            let (near, far) = if self.game.pos.x < 600. {
                (Direction::Right, Direction::Left)
            } else {
                (Direction::Left, Direction::Right)
            };
            for d in [Direction::Up, near, far, Direction::Down] {
                let mut trial = self.game.clone();
                trial.input(d, true);
                trial.input(d, false);
                for _ in 0..60 {
                    trial.step();
                }
                if trial.lives == self.game.lives && trial.pos != self.game.pos {
                    self.game.input(d, true);
                    self.game.input(d, false);
                    break;
                }
            }
        }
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
            None if self.game.phase == Phase::Playing
                && hit(self.mouse, 600., 417., 1200., 660.) =>
            {
                let delta = self.mouse - self.game.pos;
                let d = if delta.x.abs() > delta.y.abs() {
                    if delta.x < 0. {
                        Direction::Left
                    } else {
                        Direction::Right
                    }
                } else if delta.y < 0. {
                    Direction::Up
                } else {
                    Direction::Down
                };
                self.game.input(d, true);
                self.game.input(d, false);
            }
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
            ArrowLeft | KeyA => g.input(Direction::Left, down),
            ArrowRight | KeyD => g.input(Direction::Right, down),
            ArrowUp | KeyW => g.input(Direction::Up, down),
            ArrowDown | KeyS => g.input(Direction::Down, down),
            _ => {}
        }
        false
    }
    pub fn tick(&mut self, dt: f32, audio: Option<&Audio>) -> bool {
        let g = &mut self.game;
        let playing = g.phase == Phase::Playing;
        self.elapsed += dt;
        while self.elapsed >= STEP {
            g.step();
            self.elapsed -= STEP;
        }
        if playing && g.phase == Phase::Over {
            self.board.finish_with_time(
                g.score,
                g.stage,
                Some(g.played_ticks / game::TICKS_PER_SECOND),
            );
        }
        for cue in g.sounds.drain(..) {
            if !self.muted
                && let Some(a) = audio
            {
                match cue {
                    Cue::Hop => a.sweep(310., 608., 0.095),
                    Cue::Thunder => a.sweep(146., 39., 0.43),
                    Cue::Bell => a.sweep(998., 994., 0.5),
                    Cue::Home => a.sweep(510., 1320., 0.38),
                    Cue::Crash => a.sweep(289., 50., 0.36),
                    Cue::Splash => a.sweep(607., 97., 0.29),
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
            notice: match g.effect {
                Some(Effect::Home) => Some("Safe at home!"),
                Some(Effect::Clear) => Some("All three home!"),
                _ => None,
            },
            muted: self.muted,
            hover: self.button(),
        };
        if std::mem::take(&mut self.board.dirty) || self.hud.as_ref() != Some(&hud) {
            gpu.overlay(&stage_ui::overlay(
                &gpu.fonts,
                &hud,
                &self.board,
                stage_ui::Style::Crossing(g.weather().name(), g.weather().hint()),
            ));
            self.hud = Some(hud);
        }
        let mut s = Scene::arcade(w, h, true);
        visuals::field(&mut s, g);
        s.mask_sides();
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
    pub fn preview(mode: &str, stage: u32, seconds: f32) -> Self {
        let mut p = Self::new(Board::default());
        p.game.set_stage(stage.clamp(1, 100));
        if mode == "crossing" {
            p.game.start();
            p.tick(seconds.clamp(0., 60.), None);
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;
    #[test]
    fn traffic_ends_last_life_and_offers_one_score_entry() {
        let mut p = Crossing::new(Board::default());
        p.key(KeyCode::Space, true);
        p.game.lives = 1;
        p.tick(1.1, None);
        p.game.pause();
        p.tick(3., None);
        p.game.start();
        p.game.score = 125;
        let car = p.game.lanes[0]
            .objects(p.game.clock)
            .find(|car| (100. ..1100.).contains(&car.x))
            .unwrap();
        p.game.pos = vec2(car.x, game::y(1));
        p.tick(0.4, None);
        assert!(!p.board.visible());
        assert_eq!(p.game.effect, Some(Effect::Crash));
        let clock = p.game.clock;
        p.tick(0.6, None);
        assert_eq!(p.game.clock, clock);
        p.tick(0.3, None);
        assert_eq!(p.game.phase, Phase::Over);
        assert!(p.board.visible());
        for pos in [vec2(600., 555.), vec2(600., 669.)] {
            p.pointer(pos);
            p.click();
        }
        p.tick(1., None);
        assert!(!p.board.visible());
        p.key(KeyCode::Space, true);
        assert_eq!(p.board.best_seconds(), Some(1));
        assert_eq!(p.board.best(), 125);
        assert_eq!(p.game.lives, 3);
    }
    #[test]
    fn click_hops_once_and_high_scores_pause_the_game() {
        let mut p = Crossing::new(Board::default());
        p.pointer(vec2(600., 462.));
        p.click();
        p.pointer(vec2(940., 717.));
        p.click();
        p.tick(1., None);
        assert_eq!(p.game.pos.x, 660.);
        p.key(KeyCode::KeyL, true);
        assert!(p.board.visible());
        assert_eq!(p.game.phase, Phase::Paused);
    }
}
