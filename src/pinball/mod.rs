mod art;
mod field;
mod game;
mod sound;
use crate::{
    audio::Audio,
    launcher::{HOME, hit},
    leaderboard::Board,
    prompts::Prompts,
    render::{Gpu, Scene},
};
pub use art::marquee;
use game::{DT, Game, Phase, TABLES};
use glam::{Vec2, vec2};
use winit::keyboard::KeyCode;
#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::KeyCode::*;
    #[test]
    fn play_from_selector_to_scores() {
        let mut p = Pinball::new(false);
        p.key(ArrowDown, true);
        p.key(ArrowRight, true);
        assert_eq!(p.g.id, 6);
        p.key(Enter, true);
        assert!(!p.menu);
        p.key(Space, true);
        assert_eq!(p.g.phase, Phase::Live);
        p.key(ShiftLeft, true);
        p.tick(0.09, None);
        assert_eq!(p.g.bats[0].lift, 1.);
        p.pause();
        let pos = p.g.balls[0].p;
        p.tick(0.1, None);
        assert_eq!(p.g.balls[0].p, pos);
        p.key(Enter, true);
        assert!(!p.paused);
        p.key(KeyL, true);
        assert!(p.paused && p.board.visible());
        p.board.key(
            Escape,
            &winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape),
        );
        p.key(Enter, true);
        p.board = Board::default();
        for _ in 0..2400 {
            if p.g.phase == Phase::Ready {
                p.key(Space, true);
            }
            p.tick(0.1, None);
            if p.board.visible() {
                break;
            }
        }
        assert_eq!(p.g.phase, Phase::Over);
        assert_eq!(p.g.ball, 3);
        assert!(p.board.visible());
        assert!(p.g.score > 0);
    }
    #[test]
    fn every_card_selects_its_own_table() {
        let mut p = Pinball::new(false);
        for id in 0..10 {
            p.mouse = tile(id);
            assert!(!p.click(false, true));
            p.click(false, false);
            assert!(!p.menu);
            assert_eq!(p.g.id, id);
            p.key(KeyT, true);
            assert!(p.menu);
        }
    }
}
const MUTE: &str = "pinball-mute.txt";
fn file(id: usize) -> String {
    format!("pinball-{}-scores.txt", id + 1)
}
fn tile(id: usize) -> Vec2 {
    vec2(148. + 226. * (id % 5) as f32, 270. + 255. * (id / 5) as f32)
}
#[derive(PartialEq)]
struct Hud {
    score: u32,
    ball: u32,
    chain: u32,
    bonus: u32,
    save: u32,
    jackpot: bool,
    live_balls: usize,
    hurry: u32,
    collected: bool,
    spins: u32,
    shield: u32,
    power: u32,
    progress: (u8, u8, bool),
    lit: usize,
    phase: Phase,
    visible: bool,
    paused: bool,
    muted: bool,
    prompts: Prompts,
    hot: bool,
}
pub struct Pinball {
    g: Game,
    persistent: bool,
    pub board: Board,
    pub menu: bool,
    pub paused: bool,
    pub mouse: Vec2,
    pointer: [Option<usize>; 2],
    keyboard: [bool; 2],
    muted: bool,
    elapsed: f32,
    hud: Option<Hud>,
    upload: bool,
}
impl Pinball {
    pub fn load() -> Self {
        let mut game = Self::new(true);
        game.muted = crate::storage::load_mute(MUTE);
        game
    }
    fn new(persistent: bool) -> Self {
        Self {
            persistent,
            g: Game::new(0),
            board: if persistent {
                Board::load(&file(0))
            } else {
                Board::default()
            },
            menu: true,
            paused: false,
            mouse: Vec2::NEG_ONE,
            pointer: [None; 2],
            keyboard: [false; 2],
            muted: false,
            elapsed: 0.,
            hud: None,
            upload: true,
        }
    }
    pub fn music(&self) -> crate::music::Theme {
        use crate::music::Theme::*;
        if self.menu {
            return Prism;
        }
        [
            Raceway,
            Bossa,
            Hitman,
            Acorn,
            Solitaire,
            Adrift,
            NeonUnderworld,
            Techno,
            ColdFunk,
            Prism,
        ][self.g.id]
    }
    pub fn title(&self) -> &'static str {
        TABLES[self.g.id].name
    }
    pub fn show(&mut self, mouse: Vec2) {
        self.mouse = mouse;
        self.upload = true;
        self.hud = None;
    }
    pub fn persist(&mut self) {
        if self.persistent {
            self.board.persist(&file(self.g.id));
        }
    }
    fn select(&mut self, id: usize) {
        if self.g.id != id {
            self.persist();
            self.board = if self.persistent {
                Board::load(&file(id))
            } else {
                Board::default()
            };
        }
        self.g = Game::new(id);
        self.elapsed = 0.;
        self.upload = true;
        self.hud = None;
    }
    pub fn pause(&mut self) {
        if !self.menu && self.g.phase != Phase::Over {
            self.paused = true;
        }
        self.pointer = [None; 2];
        self.keyboard = [false; 2];
        self.g.held = [false; 2];
    }
    pub fn quit(&mut self) {
        self.pause();
        self.paused = false;
        self.menu = true;
        self.select(self.g.id);
    }
    fn action(&mut self) {
        if self.menu {
            self.menu = false;
            self.upload = true;
            self.hud = None;
        } else if self.paused {
            self.paused = false;
        } else if self.g.phase == Phase::Over {
            self.quit();
        } else {
            self.g.launch();
        }
    }
    fn scores(&mut self) {
        self.pause();
        self.board.open();
    }
    fn hovered(&self) -> Option<usize> {
        (0..10).find(|&i| {
            let p = tile(i);
            hit(self.mouse, p.x, p.y, 208., 231.)
        })
    }
    pub fn interactive(&self) -> bool {
        if self.board.visible() {
            return self.board.interactive(self.mouse);
        }
        HOME.hit(self.mouse)
            || if self.menu {
                self.hovered().is_some()
            } else if self.paused {
                crate::pause::button(self.mouse, (), ()).is_some()
            } else {
                true
            }
    }
    pub fn click(&mut self, right: bool, down: bool) -> bool {
        let p = self.mouse;
        let button = right as usize;
        if !down {
            self.pointer[button] = None;
            return false;
        }
        if self.board.visible() {
            self.board.click(p);
        } else if HOME.hit(p) {
            self.pause();
            return true;
        } else if self.paused {
            match crate::pause::button(p, false, true) {
                Some(true) => {
                    self.quit();
                    return true;
                }
                Some(false) => self.action(),
                _ => {}
            }
        } else if self.menu {
            if let Some(i) = self.hovered() {
                self.select(i);
                self.action();
            }
        } else if hit(p, 184., 650., 220., 42.) && self.g.phase == Phase::Ready {
            self.quit();
        } else if hit(p, 1015., 624., 268., 48.) {
            self.scores();
        } else if hit(p, 1015., 684., 268., 48.) {
            crate::storage::toggle_mute(MUTE, &mut self.muted);
        } else if hit(p, 1015., 744., 268., 48.) {
            self.pause();
        } else if self.g.phase == Phase::Live {
            self.pointer[button] = Some((right || p.x >= 600.) as usize);
        } else {
            self.action();
        }
        false
    }
    pub fn key(&mut self, k: KeyCode, down: bool) -> bool {
        use KeyCode::*;
        let side = match k {
            ArrowLeft | KeyA | ShiftLeft => Some(0),
            ArrowRight | KeyD | ShiftRight => Some(1),
            _ => None,
        };
        if !down {
            if let Some(i) = side {
                self.keyboard[i] = false;
            }
            return false;
        }
        match k {
            Escape if !self.menu && !self.paused && self.g.phase != Phase::Over => self.pause(),
            Escape if self.g.phase == Phase::Over => self.quit(),
            Escape | F1 => {
                self.pause();
                return true;
            }
            KeyL => self.scores(),
            KeyM => crate::storage::toggle_mute(MUTE, &mut self.muted),
            KeyP if !self.menu => {
                if self.paused {
                    self.action()
                } else {
                    self.pause()
                }
            }
            KeyT if self.paused || self.g.phase == Phase::Ready || self.g.phase == Phase::Over => {
                self.quit()
            }
            ShiftLeft | ShiftRight
                if !self.menu
                    && !self.paused
                    && matches!(self.g.phase, Phase::Ready | Phase::Over) =>
            {
                self.action()
            }
            Space | Enter | NumpadEnter => self.action(),
            _ if self.menu => {
                let n = match k {
                    ArrowLeft | KeyA => 9,
                    ArrowRight | KeyD => 1,
                    ArrowUp | KeyW | ArrowDown | KeyS => 5,
                    _ => 0,
                };
                if n > 0 {
                    self.select((self.g.id + n) % 10);
                }
            }
            _ if !self.paused => {
                if let Some(i) = side {
                    self.keyboard[i] = true;
                }
            }
            _ => {}
        }
        false
    }
    pub fn tick(&mut self, dt: f32, audio: Option<&Audio>) -> bool {
        if self.paused || self.board.visible() {
            return self.board.dirty
                || self
                    .hud
                    .as_ref()
                    .is_none_or(|h| h.paused != self.paused || h.visible != self.board.visible());
        }
        if self.menu {
            self.g.time += dt;
            return true;
        }
        let g = &mut self.g;
        if g.phase == Phase::Over {
            return true;
        }
        g.held = std::array::from_fn(|i| self.keyboard[i] || self.pointer.contains(&Some(i)));
        self.elapsed += dt.min(0.1);
        while self.elapsed >= DT && g.phase != Phase::Over {
            self.elapsed -= DT;
            g.step();
            if g.phase == Phase::Over {
                self.board
                    .finish_with_time(g.score, 1 + g.rounds, Some(g.time as u32));
            }
        }
        for sound in g.sounds.drain(..) {
            if !self.muted
                && let Some(a) = audio
            {
                match sound {
                    game::Effect::Mechanical(kind, x, gain) => {
                        a.pinball_sample(kind.stereo(x, gain))
                    }
                    game::Effect::Strike(hz) => a.pinball_hit(hz, g.id),
                    game::Effect::Sweep(start, end, duration) => a.sweep(start, end, duration),
                }
            }
        }
        true
    }
    pub fn preview(table: usize, seconds: f32) -> Self {
        let mut s = Self::new(false);
        if table > 0 {
            s.select(table.min(10) - 1);
            s.action();
        }
        if seconds > 0. && table > 0 {
            for _ in 0..(seconds * 120.) as usize {
                s.demo_step();
            }
        }
        s
    }
    pub fn demo() -> Self {
        let mut game = Self::preview(6, 0.1);
        game.board = Board::load(&file(game.g.id));
        game
    }
    pub fn demo_step(&mut self) {
        self.g.pilot(0.);
        self.keyboard = self.g.held;
        self.tick(1. / 120., None);
    }
    pub fn render(&mut self, gpu: &Gpu, w: u32, h: u32) -> Scene {
        let g = &self.g;
        if std::mem::take(&mut self.upload) {
            gpu.circuit(&art::backdrop(&gpu.fonts, g, self.menu));
        }
        let hud = Hud {
            score: g.score,
            collected: g.switches.collected > 0.,
            hurry: g.switches.hurry.ceil() as u32,
            spins: g.switches.spins,
            ball: g.ball,
            chain: g.chain,
            bonus: g.bonus.ceil().max(0.) as u32,
            save: g.save.ceil().max(0.) as u32,
            jackpot: g.jackpot > 0.,
            live_balls: g.balls.len(),
            shield: g.toys.shield.ceil() as u32,
            power: g.toys.power.ceil() as u32,
            progress: (g.toys.mask, g.toys.charge, g.toys.released),
            lit: g.pops.iter().filter(|b| b.lit).count(),
            phase: g.phase,
            visible: self.board.visible(),
            paused: self.paused,
            muted: self.muted,
            prompts: gpu.prompts,
            hot: HOME.hit(self.mouse),
        };
        if std::mem::take(&mut self.board.dirty) || self.hud.as_ref() != Some(&hud) {
            gpu.overlay(&art::overlay(&gpu.fonts, self, &hud));
            self.hud = Some(hud);
        }
        let mut s = Scene::pinball(w, h);
        if self.menu {
            let p = tile(g.id);
            s.light(
                p - Vec2::Y * 49.,
                134.,
                5.,
                TABLES[g.id].gold,
                0.10 + 0.09 * (g.time * 4.).sin(),
            );
            if let Some(i) = self.hovered() {
                s.light(tile(i) - Vec2::Y * 38., 110., 6., TABLES[i].neon, 0.27);
            }
            for sign in [-1., 1.] {
                let q = p + vec2(sign * 69., 107.);
                s.beam(q - Vec2::X * 23., q + Vec2::X * 23., 4., 10., 0xffcf58);
            }
        } else {
            s.layers.pinball = !self.paused && !self.board.visible() && g.phase != Phase::Over;
            field::field(&mut s, g);
        }
        s.controls(true);
        s
    }
}
