mod game;
mod visuals;

pub use visuals::{attract, marquee};

use crate::{
    audio::Audio,
    launcher::hit,
    leaderboard::Board,
    render::{Gpu, Scene},
    storage,
};
use game::{Game, Phase, Sound};
use glam::Vec2;
use winit::keyboard::KeyCode;

const RECORD: &str = "nova-best.txt";
const MUTE_FILE: &str = "nova-mute.txt";
const TABLE: &str = "nova-scores.txt";
const TICKS_PER_SECOND: u32 = 120;
const STEP: f32 = 1. / TICKS_PER_SECOND as f32;

#[derive(Clone, Copy, PartialEq)]
enum Button {
    Arcade,
    Scores,
    Mute,
    Pause,
    Quit,
    Start,
}

#[derive(PartialEq)]
struct Hud {
    pub prompts: crate::prompts::Prompts,
    phase: Phase,
    score: u32,
    wave: u32,
    lives: u8,
    triple: bool,
    clear: bool,
    muted: bool,
    hover: Option<Button>,
}

pub struct Patrol {
    game: Game,
    pub board: Board,
    mouse: Vec2,
    best: u32,
    new_record: bool,
    pending_save: bool,
    muted: bool,
    upload: bool,
    hud: Option<Hud>,
    lights: crate::neon::Lights,
    elapsed: f32,
}

impl Patrol {
    pub fn music(&self) -> crate::music::Theme {
        use crate::music::Theme;
        match self.game.phase {
            Phase::Ready => Theme::Nova,
            Phase::Over if self.new_record => Theme::Victory,
            Phase::Over => Theme::Defeated,
            _ => match self.game.wave {
                0..=3 => Theme::Heroes,
                4..=6 => Theme::Stars,
                7..=9 => Theme::Fear,
                10..=12 => Theme::Lasers,
                _ => Theme::Epic,
            },
        }
    }
    pub(crate) fn quit(&mut self) {
        self.game = Game::new();
        self.elapsed = 0.;
        self.lights.shuffle();
    }
    pub fn paused(&self) -> bool {
        self.game.phase == Phase::Paused
    }
    fn new(best: u32) -> Self {
        Self {
            game: Game::new(),
            board: Board::default(),
            mouse: Vec2::splat(-1.),
            best,
            new_record: false,
            pending_save: false,
            muted: false,
            upload: true,
            hud: None,
            lights: Default::default(),
            elapsed: 0.,
        }
    }
    pub(crate) fn demo() -> Self {
        let mut game = Self::load();
        game.game.wave = 3;
        game.game.bots.clear();
        game.game.deploy();
        game.game.start();
        game
    }
    pub(crate) fn demo_step(&mut self, i: u32) {
        self.game.controls.fire = true;
        self.game.controls.left = (i + 100) % 400 < 200;
        self.game.controls.right = !self.game.controls.left;
        self.tick(STEP, None);
    }
    pub fn load() -> Self {
        let best = storage::load(RECORD)
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or_default();
        let board = Board::load(TABLE);
        let mut game = Self::new(u32::max(best, board.best()));
        game.muted = storage::load_mute(MUTE_FILE);
        game.board = board;
        game
    }
    pub fn persist(&mut self, exiting: bool) {
        self.board.persist(TABLE);
        if !exiting && self.game.phase == Phase::Playing {
            return;
        }
        if std::mem::take(&mut self.pending_save)
            && let Err(e) = storage::save(RECORD, &self.best.to_string())
        {
            eprintln!("Could not save Nova Patrol record: {e}");
        }
    }
    pub fn show(&mut self, p: Vec2) {
        self.upload = true;
        self.hud = None;
        self.mouse = p;
    }
    pub fn focus_lost(&mut self) {
        self.game.pause();
    }
    pub fn pointer(&mut self, p: Vec2) {
        self.mouse = p;
        if let Some(x) = &mut self.game.controls.target {
            *x = p.x;
        }
    }
    fn button(&self) -> Option<Button> {
        let p = self.mouse;
        if crate::launcher::HOME.hit(p) {
            Some(Button::Arcade)
        } else if hit(p, 446., 43., 158., 70.) {
            Some(Button::Scores)
        } else if hit(p, 1010., 45., 110., 42.) {
            Some(Button::Mute)
        } else if self.game.phase == Phase::Playing && hit(p, 1129., 45., 92., 42.) {
            Some(Button::Pause)
        } else if self.paused() {
            crate::pause::button(p, Button::Start, Button::Quit)
        } else if self.game.phase != Phase::Playing && hit(p, 600., 505., 252., 50.) {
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
    fn start(&mut self) {
        if self.game.phase == Phase::Over {
            self.lights.shuffle();
        }
        self.game.start();
    }
    pub fn mouse(&mut self, down: bool) -> bool {
        if !down {
            self.game.controls.target = None;
            return false;
        }
        if self.board.visible() {
            self.board.click(self.mouse);
            return false;
        }
        match self.button() {
            Some(Button::Scores) => {
                self.game.pause();
                self.board.open();
            }
            Some(Button::Arcade) => {
                self.game.pause();
                return true;
            }
            Some(Button::Mute) => crate::storage::toggle_mute(MUTE_FILE, &mut self.muted),
            Some(Button::Quit) => {
                self.quit();
                return true;
            }
            Some(Button::Pause) => self.game.pause(),
            Some(Button::Start) => self.start(),
            None if self.game.phase == Phase::Playing
                && hit(self.mouse, 600., 440., 1200., 712.) =>
            {
                self.game.controls.target = Some(self.mouse.x);
            }
            _ => {}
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
            KeyR if down && g.phase == Phase::Paused => {
                *g = Game::new();
                self.lights.shuffle();
                g.start();
            }
            KeyL if down => {
                g.pause();
                self.board.open();
            }
            KeyB if down => self.lights.next(),
            KeyM if down => crate::storage::toggle_mute(MUTE_FILE, &mut self.muted),
            KeyP if down => match g.phase {
                Phase::Playing => g.pause(),
                Phase::Paused => g.start(),
                _ => {}
            },
            Space | Enter if down && g.phase != Phase::Playing => {
                self.start();
                self.game.controls.fire = key == Space;
            }
            ArrowLeft | KeyA => g.controls.left = down,
            ArrowRight | KeyD => g.controls.right = down,
            Space => g.controls.fire = down,
            _ => {}
        }
        false
    }
    pub fn tick(&mut self, dt: f32, audio: Option<&Audio>) -> bool {
        let animate = !self.paused() && !self.board.visible();
        if animate {
            self.lights.advance(dt);
        }
        let playing = self.game.phase == Phase::Playing;
        let wave = self.game.wave;
        if playing && self.game.score == 0 {
            self.new_record = false;
        }
        self.elapsed += dt;
        while self.elapsed >= STEP {
            self.game.step(STEP);
            self.elapsed -= STEP;
        }
        if self.game.wave != wave {
            self.lights.shuffle();
        }
        for sound in self.game.sounds.drain(..) {
            if let Some(a) = audio
                && !self.muted
            {
                match sound {
                    Sound::Fire => a.sweep(840., 235., 0.078),
                    Sound::Crack => a.sweep(199., 65., 0.055),
                    Sound::Kill => a.sweep(300., 42., 0.17),
                    Sound::Hit => a.sweep(158., 20., 0.56),
                    Sound::Power => a.sweep(460., 1510., 0.32),
                    Sound::Clear => a.play(crate::solitaire::play::Sound::Win),
                }
            }
        }
        if playing && self.game.phase == Phase::Over {
            self.board.finish_with_time(
                self.game.score,
                self.game.wave,
                Some(self.game.played_ticks / TICKS_PER_SECOND),
            );
        }
        if self.game.score > self.best {
            self.new_record = true;
            self.best = self.game.score;
            self.pending_save = true;
        }
        animate || playing
    }
    pub fn render(&mut self, gpu: &Gpu, w: u32, h: u32) -> Scene {
        if std::mem::take(&mut self.upload) {
            gpu.circuit(&visuals::sky());
        }
        let g = &self.game;
        let hud = Hud {
            prompts: gpu.prompts,
            phase: g.phase,
            score: g.score,
            wave: g.wave,
            lives: g.lives,
            triple: g.triple > 0.,
            clear: g.cleared > 0.,
            muted: self.muted,
            hover: self.button(),
        };
        if std::mem::take(&mut self.board.dirty) || self.hud.as_ref() != Some(&hud) {
            gpu.overlay(&visuals::overlay(&gpu.fonts, &hud, self.best, &self.board));
            self.hud = Some(hud);
        }
        let mut s = self.lights.nova(w, h);
        visuals::field(&mut s, g);
        s.layers.popup = if self.board.visible() || g.phase == Phase::Paused {
            Some(crate::leaderboard::PANEL)
        } else if g.phase != Phase::Playing {
            Some([302., 378., 596., 178.])
        } else {
            None
        };
        s.controls(true);
        s
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview(mode: &str, stage: u32, seconds: Option<f32>) -> Self {
        let mut p = Self::new(0);
        let t = seconds
            .unwrap_or(if mode == "battle" { 455. * STEP } else { 1. })
            .clamp(0., 30.);
        p.game.wave = stage.clamp(1, 100);
        p.game.bots.clear();
        p.game.deploy();
        if matches!(mode, "initials" | "patrol-scores") {
            p.game.phase = Phase::Over;
            p.game.score = 3725;
            p.game.wave = 2;
            p.best = p.game.score;
            p.board.finish_with_time(p.best, 2, Some(87));
            if mode == "patrol-scores" {
                for letter in ["A", "C", "E"] {
                    p.board.key(
                        KeyCode::KeyA,
                        &winit::keyboard::Key::Character(letter.into()),
                    );
                }
                p.board.key(
                    KeyCode::Enter,
                    &winit::keyboard::Key::Named(winit::keyboard::NamedKey::Enter),
                );
            }
        } else if mode == "battle" {
            p.game.start();
            p.game.controls.fire = true;
            for i in 0..(t / STEP).round() as usize {
                p.game.controls.left = i < 78;
                p.game.controls.right = (106..248).contains(&i);
                p.tick(STEP, None);
            }
        } else {
            p.tick(t, None);
        }
        p.lights.preview(p.game.wave, t);
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::Theme;
    use glam::vec2;

    #[test]
    fn lights_change_on_deployment_and_restart_but_not_pause_or_launch() {
        use KeyCode::*;
        let mut p = Patrol::new(0);
        let first = p.lights.selection();
        p.key(Enter, true);
        p.game.bots.clear();
        p.game.cleared = 0.3;
        p.tick(0.2, None);
        p.key(KeyP, true);
        p.show(Vec2::ZERO);
        p.tick(0.25, None);
        p.key(KeyP, true);
        assert_eq!(p.lights.selection(), first);
        p.tick(0.25, None);
        assert_eq!(p.game.wave, 2);
        let second = p.lights.selection();
        assert_ne!(first.0, second.0);
        assert_ne!(first.1, second.1);
        p.tick(0.25, None);
        assert_eq!(p.lights.selection(), second);
        p.key(KeyP, true);
        p.key(KeyR, true);
        assert_ne!(p.lights.selection(), second);
        let restart = p.lights.selection();
        p.game.phase = Phase::Over;
        p.pointer(vec2(600., 505.));
        p.mouse(true);
        assert_ne!(p.lights.selection(), restart);
    }

    #[test]
    fn music_moves_with_waves_and_personal_best() {
        let mut p = Patrol::new(500);
        assert_eq!(p.music(), Theme::Nova);
        p.game.start();
        for (wave, theme) in [
            (1, Theme::Heroes),
            (4, Theme::Stars),
            (7, Theme::Fear),
            (10, Theme::Lasers),
            (13, Theme::Epic),
        ] {
            p.game.wave = wave;
            assert_eq!(p.music(), theme);
        }
        p.game.phase = Phase::Over;
        assert_eq!(p.music(), Theme::Defeated);
        p.game.score = 600;
        p.tick(0., None);
        assert_eq!(p.music(), Theme::Victory);
        p.game.start();
        p.tick(0., None);
        p.game.phase = Phase::Over;
        assert_eq!(p.music(), Theme::Defeated);
    }

    #[test]
    fn focus_loss_and_exit_pause_and_release_controls() {
        let mut p = Patrol::new(0);
        p.key(KeyCode::Space, true);
        p.key(KeyCode::KeyD, true);
        p.tick(0.2, None);
        assert!(p.game.x > 600.);
        assert!(!p.game.bolts.is_empty());
        p.focus_lost();
        let pos = p.game.bots[0].pos;
        p.tick(0.25, None);
        assert_eq!(pos, p.game.bots[0].pos);
        assert!(!p.game.controls.right && !p.game.controls.fire);
        p.key(KeyCode::KeyP, true);
        p.pointer(vec2(84., 300.));
        p.mouse(true);
        p.tick(0.25, None);
        assert!(p.game.x < 600.);
        assert!(!p.key(KeyCode::Escape, true));
        assert!(p.key(KeyCode::Escape, true));
        assert_eq!(p.game.phase, Phase::Paused);
        assert!(p.game.controls.target.is_none());
    }

    #[test]
    fn restart_keeps_record_and_clears_score() {
        let mut p = Patrol::preview("battle", 1, None);
        let best = p.best;
        assert!(best > 0 && p.pending_save);
        p.key(KeyCode::KeyP, true);
        p.key(KeyCode::KeyR, true);
        assert_eq!(p.best, best);
        assert_eq!(p.game.score, 0);
    }
}

#[cfg(test)]
mod score_tests {
    use super::*;
    use glam::vec2;
    #[test]
    fn breach_offers_initials_once_and_clicking_best_pauses() {
        let mut p = Patrol::new(0);
        p.game.start();
        p.tick(1.1, None);
        p.game.pause();
        p.tick(3., None);
        p.game.start();
        p.game.score = 500;
        p.game.bots[0].pos.y = game::LIMIT;
        p.tick(STEP, None);
        assert!(!p.board.visible());
        p.tick(1.2, None);
        assert!(p.board.visible());
        p.board.click(vec2(600., 555.));
        p.board.click(vec2(600., 669.));
        p.tick(0.6, None);
        assert!(!p.board.visible());
        assert_eq!(p.board.best_seconds(), Some(1));
        assert_eq!(p.board.best(), 500);
        p.key(KeyCode::Space, true);
        p.pointer(vec2(446., 43.));
        p.mouse(true);
        assert_eq!(p.game.phase, Phase::Paused);
        assert!(p.board.visible());
    }
}
