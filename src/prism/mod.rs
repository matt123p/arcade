mod game;
mod shield;
mod visuals;
use crate::{
    audio::Audio,
    canvas::{Canvas, Fonts, rounded},
    launcher::{HomeButton, hit},
    leaderboard::Board,
    render::{Gpu, Scene},
};
use game::{COURTS, FLOOR, Game, LEFT, MID, Phase, Power, RIGHT, STEP, TOP};
use glam::Vec2;
pub use visuals::attract;
use visuals::{DIM, ICE, INK, PINK, WHITE, power_color};
use winit::keyboard::KeyCode;

const MUTE_FILE: &str = "prism-mute.txt";
const TABLE: &str = "prism-scores.txt";
const PANEL: f32 = 1055.;
// Keep the paddle's pointer area clear.
const HOME: HomeButton = HomeButton(Vec2::new(PANEL, 719.));

#[derive(Clone, Copy, PartialEq)]
enum Button {
    Home,
    Scores,
    Pause,
    Sound,
    Action,
    Quit,
}
#[derive(PartialEq)]
struct Hud {
    pub prompts: crate::prompts::Prompts,
    credit: bool,
    phase: Phase,
    clear_bonus: u32,
    stage: u32,
    score: u32,
    lives: u8,
    chain: u32,
    count: usize,
    wide: u8,
    shield: bool,
    balls: usize,
    muted: bool,
    hover: Option<Button>,
}

pub struct Prism {
    credit: crate::music::IntroCredit,
    game: Game,
    pub board: Board,
    hud: Option<Hud>,
    upload: bool,
    lights: crate::neon::Lights,
    elapsed: f32,
    muted: bool,
    mouse: Vec2,
}
impl Prism {
    fn new(board: Board) -> Self {
        Self {
            credit: Default::default(),
            game: Game::new(),
            board,
            hud: None,
            upload: true,
            lights: Default::default(),
            elapsed: 0.,
            muted: false,
            mouse: Vec2::splat(-1.),
        }
    }
    pub(crate) fn demo() -> Self {
        let mut game = Self::load();
        game.game.stage = 3;
        game.game.layout();
        game.game.action();
        game
    }
    pub(crate) fn demo_step(&mut self) {
        if self.game.phase == Phase::Ready {
            self.game.action();
        }
        self.game.target = self.game.balls.first().map(|ball| ball.pos.x + 30.);
        self.tick(1. / 120., None);
    }
    pub fn load() -> Self {
        let mut game = Self::new(Board::load(TABLE));
        game.muted = crate::storage::load_mute(MUTE_FILE);
        game
    }
    pub fn persist(&mut self) {
        self.board.persist(TABLE);
    }
    pub fn show(&mut self, p: Vec2) {
        self.credit.enter();
        self.mouse = p;
        self.hud = None;
        self.upload = true;
    }
    pub(crate) fn quit(&mut self) {
        self.game = Game::new();
        self.elapsed = 0.;
        self.lights.shuffle();
    }
    pub fn music(&self) -> crate::music::Theme {
        if self.game.fast_music() {
            crate::music::Theme::PrismClimax
        } else {
            crate::music::Theme::Prism
        }
    }
    pub fn paused(&self) -> bool {
        self.game.phase == Phase::Paused
    }
    pub fn focus_lost(&mut self) {
        self.game.pause();
    }
    pub fn pointer(&mut self, p: Vec2) {
        self.mouse = p;
        if !self.board.visible()
            && matches!(self.game.phase, Phase::Ready | Phase::Playing)
            && p.x <= RIGHT + 20.
        {
            self.game.target = Some(p.x);
        }
    }
    fn button(&self) -> Option<Button> {
        use Button::*;
        let p = self.mouse;
        if HOME.hit(p) {
            Some(Home)
        } else if hit(p, PANEL, 264., 192., 46.) {
            Some(Scores)
        } else if hit(p, 1106., 659., 90., 42.) {
            Some(Sound)
        } else if hit(p, 1004., 659., 90., 42.)
            && matches!(self.game.phase, Phase::Playing | Phase::Paused)
        {
            Some(Pause)
        } else if self.paused() {
            crate::pause::button(p, Pause, Quit)
        } else if self.game.phase != Phase::Playing
            && hit(p, MID, (TOP + FLOOR) * 0.5, RIGHT - LEFT, FLOOR - TOP)
        {
            Some(Action)
        } else {
            None
        }
    }
    pub fn interactive(&self) -> bool {
        if self.board.visible() {
            self.board.interactive(self.mouse)
        } else {
            self.button().is_some()
        }
    }
    fn scores(&mut self) {
        self.game.pause();
        self.board.open();
    }
    fn toggle_pause(&mut self) {
        if self.paused() {
            self.game.action()
        } else {
            self.game.pause()
        }
    }
    fn action(&mut self) {
        if self.game.phase == Phase::Over {
            self.lights.shuffle();
        }
        self.game.action();
    }
    pub fn click(&mut self) -> bool {
        if self.board.visible() {
            self.board.click(self.mouse);
            return false;
        }
        match self.button() {
            Some(Button::Home) => {
                self.game.pause();
                return true;
            }
            Some(Button::Sound) => crate::storage::toggle_mute(MUTE_FILE, &mut self.muted),
            Some(Button::Scores) => self.scores(),
            Some(Button::Quit) => {
                self.quit();
                return true;
            }
            Some(Button::Pause) => self.toggle_pause(),
            Some(Button::Action) => self.action(),
            None => {}
        }
        false
    }
    pub fn key(&mut self, code: KeyCode, down: bool) -> bool {
        use KeyCode::*;
        match code {
            Escape if down && self.game.phase == Phase::Playing => self.game.pause(),
            Escape | F1 if down => {
                self.game.pause();
                return true;
            }
            KeyB if down => self.lights.next(),
            KeyM if down => crate::storage::toggle_mute(MUTE_FILE, &mut self.muted),
            KeyP if down => self.toggle_pause(),
            KeyR if down && self.paused() => {
                self.game = Game::new();
                self.lights.shuffle();
            }
            KeyL if down => self.scores(),
            Space | Enter | NumpadEnter if down => self.action(),
            ArrowLeft | ArrowRight | KeyA | KeyD
                if matches!(self.game.phase, Phase::Playing | Phase::Ready) =>
            {
                if down {
                    self.game.target = None;
                }
                if matches!(code, ArrowLeft | KeyA) {
                    self.game.left = down;
                } else {
                    self.game.right = down;
                }
            }
            _ => {}
        }
        false
    }
    pub fn tick(&mut self, dt: f32, audio: Option<&Audio>) -> bool {
        let animate = !self.paused() && !self.board.visible();
        if animate {
            self.lights.advance(dt);
        }
        let g = &mut self.game;
        let playing = g.phase == Phase::Playing;
        let stage = g.stage;
        self.elapsed += dt;
        while self.elapsed >= STEP {
            self.elapsed -= STEP;
            g.step();
        }
        if g.stage != stage {
            self.lights.shuffle();
        }
        if playing && g.phase == Phase::Over {
            self.board.finish_with_time(
                g.score,
                g.stage,
                Some(g.played_ticks / game::TICKS_PER_SECOND),
            );
        }
        for (start, end, length) in g.tones.drain(..) {
            if !self.muted
                && let Some(a) = audio
            {
                a.sweep(start, end, length);
            }
        }
        self.credit.tick(dt) || animate || playing
    }
    pub fn render(&mut self, gpu: &Gpu, w: u32, h: u32) -> Scene {
        let g = &self.game;
        if std::mem::take(&mut self.upload) {
            gpu.circuit(&visuals::backdrop());
        }
        let hud = Hud {
            prompts: gpu.prompts,
            credit: self.credit.visible(),
            phase: g.phase,
            clear_bonus: g.clear_bonus,
            stage: g.stage,
            score: g.score,
            lives: g.lives,
            chain: g.chain,
            count: g.bricks.len(),
            wide: g.wide.ceil() as u8,
            shield: g.shield == game::Shield::Armed,
            balls: g.balls.len(),
            muted: self.muted,
            hover: self.button(),
        };
        if std::mem::take(&mut self.board.dirty) || self.hud.as_ref() != Some(&hud) {
            gpu.overlay(&overlay(&gpu.fonts, &hud, &self.board));
            self.hud = Some(hud);
        }
        let mut s = self
            .lights
            .prism(w, h, Vec2::new(LEFT, TOP), Vec2::new(RIGHT, FLOOR));
        visuals::field(&mut s, g);
        s.mask_sides();
        s.layers.popup = if self.board.visible() || g.phase == Phase::Paused {
            Some(crate::leaderboard::PANEL)
        } else if g.phase != Phase::Playing {
            Some(if g.phase == Phase::Ready {
                [305., 490., 334., 96.]
            } else {
                [249., 315., 446., 183.]
            })
        } else {
            None
        };
        s.controls(true);
        s
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn shield_preview(stage: u32, seconds: Option<f32>) -> Self {
        let mut p = Self::preview(false, stage, Some(0.));
        let g = &mut p.game;
        g.action();
        g.x = MID - 118.;
        g.shield = game::Shield::Armed;
        g.wide = game::WIDE_WARNING + 0.16;
        let ball = &mut g.balls[0];
        ball.pos = Vec2::new(MID + 54., 432.);
        ball.trail.fill(ball.pos);
        ball.dir = Vec2::new(0.35, 1.).normalize();
        let t = seconds.unwrap_or(0.54).clamp(0., 5.);
        for _ in 0..(t / STEP).round() as usize {
            p.tick(STEP, None);
        }
        p.lights.preview(p.game.stage, t);
        p
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview(active: bool, stage: u32, seconds: Option<f32>) -> Self {
        let mut p = Self::new(Board::default());
        p.game.stage = stage.clamp(1, 100);
        p.game.layout();
        let t = seconds
            .unwrap_or(if active { 1950. * STEP } else { 2.5 })
            .clamp(0., 30.);
        if active {
            p.game.action();
            for _ in 0..(t / STEP).round() as usize {
                p.game.target = p.game.balls.first().map(|ball| ball.pos.x + 30.);
                p.tick(STEP, None);
            }
        }
        p.lights.preview(p.game.stage, t);
        p
    }
}

fn overlay(f: &Fonts, h: &Hud, board: &Board) -> tiny_skia::Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    let font = &f.sans;
    let x = PANEL;
    let level = (h.stage as usize - 1) % COURTS.len();
    let t = c.t;
    c.t = t
        .pre_translate(x, 101.)
        .pre_concat(tiny_skia::Transform::from_row(1., 0., -0.21, 1., 0., 0.));
    for (y, label, col) in [(-17., "PRISM", WHITE), (21., "BREAK", ICE)] {
        c.text(font, label, 0., y + 3., 43., 0x7444e2, 1.);
        c.text(font, label, 0., y, 43., col, 1.);
    }
    c.t = t;
    for (i, &col) in visuals::COLORS.iter().enumerate() {
        let u = x - 92. + i as f32 * 27.;
        c.poly(
            &[(u, 155.), (u + 5., 148.), (u + 28., 148.), (u + 23., 155.)],
            col,
        );
    }
    c.text(font, "SCORE", x, 184., 13., DIM, 3.);
    c.text(font, &format!("{:06}", h.score), x, 218., 37., WHITE, 1.);
    let button = |c: &mut Canvas, b: Button, u: f32, v: f32, w: f32, height: f32, label: &str| {
        let hot = h.hover == Some(b);
        let rect = rounded(u - w / 2., v - height / 2., w, height, 11.);
        c.fill(&rect, if hot { 0x305076 } else { 0x1d2b50 }, 255);
        c.stroke(&rect, 1.4, if hot { ICE } else { 0x435985 }, 255);
        c.text(
            font,
            label,
            u,
            v,
            15.,
            if b == Button::Scores { ICE } else { WHITE },
            0.2,
        );
    };
    button(
        &mut c,
        Button::Scores,
        x,
        264.,
        192.,
        46.,
        &format!(
            "Best  {:06}{}",
            board.best(),
            h.prompts.choose("   ·   L", "", "")
        ),
    );
    for (label, y) in [("LIVES", 324.), ("CHAIN", 367.), ("BRICKS", 410.)] {
        c.label(font, label, x - 92., y, 14., DIM);
    }
    for i in 0..3 {
        let u = x + 36. + i as f32 * 23.;
        c.dot(u, 324., 8., if i < h.lives { ICE } else { 0x3c4e74 }, 255);
        if i < h.lives {
            c.dot(u - 2., 321., 3., WHITE, 255);
        }
    }
    c.text(
        font,
        &format!("×{}", h.chain.max(1)),
        x + 61.,
        367.,
        24.,
        PINK,
        0.,
    );
    c.text(font, &h.count.to_string(), x + 61., 410., 22., WHITE, 0.);
    c.line(&[(x - 93., 438.), (x + 93., 438.)], 1.4, 0x354974, 255);
    c.text(font, "POWER-UPS", x, 468., 13., DIM, 2.);
    for (i, (power, label, active)) in [
        (Power::Split, "Multiball", h.balls > 1),
        (Power::Wide, "Wide paddle", h.wide > 0),
        (Power::Shield, "Shield", h.shield),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 505. + i as f32 * 41.;
        let col = power_color(power);
        if active {
            c.fill(&rounded(x - 98., y - 16., 196., 32., 9.), col, 30);
        }
        c.poly(
            &[
                (x - 80., y - 8.),
                (x - 72., y),
                (x - 80., y + 8.),
                (x - 88., y),
            ],
            col,
        );
        c.label(
            font,
            label,
            x - 57.,
            y,
            16.,
            if active { col } else { WHITE },
        );
        if active {
            let text = match power {
                Power::Split => format!("×{}", h.balls),
                Power::Wide => format!("{}s", h.wide),
                Power::Shield => "1 hit".into(),
            };
            c.text(font, &text, x + 74., y, 14., col, 0.);
        }
    }
    if matches!(h.phase, Phase::Playing | Phase::Paused) {
        button(
            &mut c,
            Button::Pause,
            1004.,
            659.,
            90.,
            42.,
            if h.phase == Phase::Paused {
                "Resume"
            } else {
                "Pause"
            },
        );
    } else {
        c.text(font, "1 PLAYER", 1004., 659., 12., DIM, 1.);
    }
    button(
        &mut c,
        Button::Sound,
        1106.,
        659.,
        90.,
        42.,
        if h.muted { "FX off" } else { "FX on" },
    );
    HOME.draw(&mut c, h.hover == Some(Button::Home));
    c.text(
        font,
        &format!(
            "COURT  {:02}    /    {}",
            h.stage,
            COURTS[level].to_uppercase()
        ),
        MID,
        76.,
        15.,
        WHITE,
        2.,
    );
    if h.credit {
        let music = crate::music::Theme::Prism;
        c.fill(&rounded(PANEL - 108., 749., 216., 46., 13.), INK, 255);
        c.text(
            font,
            &format!("Music  ·  {}", music.title()),
            PANEL,
            762.,
            15.,
            ICE,
            0.,
        );
        c.text(font, music.artist(), PANEL, 782., 14., WHITE, 0.);
    }
    // Keep the gutter clear while the last ball falls past the rim.
    if h.phase != Phase::Playing || h.balls > 0 {
        let controls = h.prompts.choose(
            "Mouse or ← → to move    ·    Space to serve    ·    \
             B for lights    ·    Esc / P to pause    ·    L for scores",
            "Stick to move    ·    A to serve    ·    Start to pause    ·    Select for scores",
            "Drag to move the paddle or use the joystick",
        );
        c.text(font, controls, MID, 783., 14., DIM, 0.3);
    }
    if !board.visible() {
        match h.phase {
            Phase::Ready => {
                let notice = if h.clear_bonus > 0 {
                    Some(format!("Court clear   +{}", h.clear_bonus))
                } else if h.lives < 3 {
                    Some(if h.lives == 1 {
                        "Last ball".into()
                    } else {
                        "Two balls left".into()
                    })
                } else {
                    None
                };
                let extra = if notice.is_some() { 38. } else { 0. };
                let box_rect = rounded(MID - 161., 534. - extra, 322., 46. + extra, 23.);
                c.fill(&box_rect, INK, 243);
                c.stroke(&box_rect, 1.5, ICE, 230);
                if let Some(text) = notice {
                    c.text(font, &text, MID, 522., 22., ICE, 0.3);
                }
                c.text(
                    font,
                    h.prompts
                        .choose("Click or press Space to serve", "Serve   ·   A", "Serve"),
                    MID,
                    557.,
                    18.,
                    WHITE,
                    0.1,
                );
            }
            Phase::Over => {
                c.fill(&rounded(LEFT, TOP, RIGHT - LEFT, FLOOR - TOP, 0.), INK, 152);
                let panel = rounded(MID - 217., 321., 434., 171., 20.);
                c.fill(&panel, INK, 251);
                c.stroke(&panel, 2., ICE, 255);
                c.text(font, "GAME OVER", MID, 370., 34., WHITE, 2.);
                if h.prompts == crate::prompts::Prompts::Touch {
                    let retry = rounded(MID - 110., 413., 220., 50., 16.);
                    c.fill(&retry, INK, 255);
                    c.stroke(&retry, 2., ICE, 255);
                }
                c.text(
                    font,
                    h.prompts.choose(
                        "Click or press Space to play again",
                        "Play again   ·   A",
                        "Play again",
                    ),
                    MID,
                    438.,
                    19.,
                    ICE,
                    0.,
                );
            }
            Phase::Playing | Phase::Paused => {}
        }
    }
    board.draw(
        &mut c,
        f,
        "PRISM BREAK",
        "COURT",
        h.phase == Phase::Paused,
        h.prompts,
    );
    c.img
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;
    use winit::keyboard::{Key, KeyCode::*, NamedKey};

    #[test]
    fn clear_and_restart_change_lights_but_serve_and_resume_keep_them() {
        let mut p = Prism::new(Board::default());
        p.key(KeyB, true);
        let first = p.lights.selection();
        p.key(Space, true);
        p.key(KeyP, true);
        p.show(Vec2::ZERO);
        p.key(KeyP, true);
        p.tick(0.1, None);
        assert_eq!(p.lights.selection(), first);
        p.game.bricks.clear();
        p.tick(0.25, None);
        assert_eq!(p.game.stage, 2);
        let second = p.lights.selection();
        assert_ne!(first.0, second.0);
        assert_ne!(first.1, second.1);
        p.key(Space, true);
        p.tick(0.25, None);
        assert_eq!(p.lights.selection(), second);
        p.key(KeyP, true);
        p.key(KeyR, true);
        assert_ne!(p.lights.selection(), second);
        let restart = p.lights.selection();
        p.game.phase = Phase::Over;
        p.pointer(vec2(MID, 400.));
        p.click();
        assert_ne!(p.lights.selection(), restart);
    }

    #[test]
    fn pointer_keyboard_and_focus_switch_cleanly() {
        let mut p = Prism::new(Board::default());
        p.pointer(vec2(730., 600.));
        p.tick(0.25, None);
        assert_eq!(p.game.x, 730.);
        p.key(ArrowLeft, true);
        p.tick(0.1, None);
        assert!(p.game.x < 660.);
        p.click();
        p.tick(0.2, None);
        p.focus_lost();
        assert!(p.paused());
        let pos = p.game.balls[0].pos;
        p.tick(2., None);
        assert_eq!(p.game.balls[0].pos, pos);
        p.key(KeyP, true);
        p.key(KeyL, true);
        assert!(p.board.visible() && p.paused());
        p.board.key(Escape, &Key::Named(NamedKey::Escape));
        p.key(KeyR, true);
        assert_eq!(p.game.phase, Phase::Ready);
    }

    #[test]
    fn final_miss_offers_initials_once_and_keeps_best_on_restart() {
        let mut p = Prism::new(Board::default());
        p.key(Space, true);
        p.tick(1.1, None);
        p.game.score = 950;
        p.game.lives = 1;
        p.game.balls[0].pos = vec2(LEFT + 30., FLOOR);
        p.game.balls[0].dir = Vec2::Y;
        p.game.x = MID + 115.;
        p.tick(0.2, None);
        assert!(!p.board.visible());
        let miss = p.game.miss.unwrap();
        assert!(miss.cause.pos.y > FLOOR && miss.cause.dir.y > 0.);
        assert_eq!(p.game.x, MID + 115.);
        p.key(KeyP, true);
        p.tick(2., None);
        assert_eq!(p.game.miss.unwrap().progress, miss.progress);
        p.key(KeyP, true);
        p.tick(1.1, None);
        assert!(p.board.visible());
        assert_eq!(p.game.phase, Phase::Over);
        for letter in ["A", "C", "E"] {
            p.board.key(KeyA, &Key::Character(letter.into()));
        }
        p.board.key(Enter, &Key::Named(NamedKey::Enter));
        p.board.key(Enter, &Key::Named(NamedKey::Enter));
        p.tick(0.5, None);
        assert!(!p.board.visible());
        p.key(Space, true);
        assert_eq!(p.board.best_seconds(), Some(1));
        assert_eq!(p.board.best(), 950);
        assert_eq!(p.game.lives, 3);
        assert_eq!(p.game.score, 0);
    }
}
