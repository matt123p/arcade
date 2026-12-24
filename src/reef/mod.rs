//! Reef Sweep, a timed minefield puzzle.
mod art;
mod board;
mod ocean;
use crate::{
    Instant,
    audio::Audio,
    launcher::{HOME, hit},
    render::{Gpu, Scene},
    storage,
};
pub use art::marquee;
use board::{Board, Phase};
use glam::{Vec2, vec2};
use std::time::Duration;
use winit::keyboard::KeyCode;

const MUTE_FILE: &str = "reef-mute.txt";
const FILE: &str = "reef-times.txt";
const LEVELS: [&str; 3] = ["Shallows", "Lagoon", "Trench"];

#[derive(PartialEq, Clone, Copy)]
enum Action {
    Home,
    Scores,
    Level(usize),
    Restart,
    Mode,
    Sound,
    Pause,
    Quit,
    Tile(usize),
}

const TABLES: [&str; 3] = ["reef-shallows.txt", "reef-lagoon.txt", "reef-trench.txt"];
const BUTTONS: [(Action, f32, f32); 7] = [
    (Action::Level(0), 348., 120.),
    (Action::Level(1), 478., 120.),
    (Action::Level(2), 608., 120.),
    (Action::Mode, 753., 144.),
    (Action::Pause, 890., 104.),
    (Action::Restart, 1022., 140.),
    (Action::Sound, 1144., 84.),
];

const BURST: f32 = 0.52;
const FLIP: f32 = 0.24;

#[derive(Clone, Copy)]
struct Flip {
    from: usize,
    start: f32,
}

pub struct Reef {
    credit: crate::music::IntroCredit,
    flips: Vec<Option<Flip>>,
    bursts: Vec<(usize, f32)>,
    board: Board,
    level: usize,
    best: [u64; 3],
    scores: [crate::leaderboard::Board; 3],
    showing_scores: bool,
    elapsed: Duration,
    started: Option<Instant>,
    mouse: Vec2,
    cursor: Option<usize>,
    flag_mode: bool,
    muted: bool,
    tone: Option<(f32, f32, f32)>,
    prompts: crate::prompts::Prompts,
    upload: bool,
    dirty: bool,
    shown: u64,
    time: f32,
}

impl Reef {
    fn new(seed: u64) -> Self {
        let board = Board::new(0, seed);
        Self {
            credit: Default::default(),
            flips: vec![None; board.cells.len()],
            bursts: Vec::new(),
            board,
            level: 0,
            best: [0; 3],
            scores: TABLES.map(crate::leaderboard::Board::fastest_times),
            showing_scores: false,
            elapsed: Duration::ZERO,
            started: None,
            mouse: Vec2::splat(-1.),
            cursor: None,
            flag_mode: false,
            muted: false,
            tone: None,
            prompts: Default::default(),
            upload: true,
            dirty: true,
            shown: 0,
            time: 0.,
        }
    }

    pub fn load() -> Self {
        let mut r = Self::new(fastrand::u64(..));
        r.muted = storage::load_mute(MUTE_FILE);
        if let Some(level) = storage::load("reef-level.txt")
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|&level| level < r.best.len())
        {
            r.set_board(level, fastrand::u64(..));
        }
        if let Some(data) = storage::load(FILE) {
            for (slot, value) in r.best.iter_mut().zip(data.split_whitespace()) {
                *slot = value.parse().unwrap_or(0);
            }
        }
        // The personal best can be faster if the player skipped initials.
        for (best, table) in r.best.iter_mut().zip(&r.scores) {
            let saved = u64::from(table.best());
            if saved > 0 && (*best == 0 || saved < *best) {
                *best = saved;
            }
        }
        r
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    pub(crate) fn standings(&self) -> (&'static str, &crate::leaderboard::Board) {
        (LEVELS[self.level], &self.scores[self.level])
    }
    pub fn scores(&mut self) -> &mut crate::leaderboard::Board {
        &mut self.scores[self.level]
    }
    pub fn scores_visible(&self) -> bool {
        self.scores[self.level].visible()
    }
    pub fn persist(&mut self) {
        for (board, file) in self.scores.iter_mut().zip(TABLES) {
            board.persist(file);
        }
    }
    pub(crate) fn demo() -> Self {
        let mut r = Self::new(184);
        r.set_board(1, 184);
        r.play(136, false);
        r.started = None;
        r
    }
    pub(crate) fn demo_step(&mut self, tick: u32) {
        self.elapsed = Duration::from_secs(12 + u64::from(tick / 120));
        if tick.is_multiple_of(52) {
            // Pick an exposed frontier tile and keep the demo away from a real win.
            let b = &self.board;
            let flag = tick.is_multiple_of(156);
            if let Some(i) = (0..b.cells.len())
                .filter(|&i| {
                    let c = b.cells[i];
                    !c.open
                        && !c.flagged
                        && c.mine == flag
                        && (flag || c.clue > 0)
                        && b.neighbors(i).any(|j| b.cells[j].open)
                })
                .min_by_key(|&i| (i % b.cols).abs_diff(8) + (i / b.cols).abs_diff(8))
            {
                if flag || b.cells.iter().filter(|c| !c.open && !c.mine).count() > 1 {
                    self.play(i, flag);
                    self.started = None;
                }
            }
        }
        self.tick(1. / 120., None);
    }
    pub fn show(&mut self, p: Vec2) {
        self.credit.enter();
        self.upload = true;
        self.pointer(p);
    }

    fn set_board(&mut self, level: usize, seed: u64) {
        self.upload |= level != self.level;
        self.level = level;
        self.board = Board::new(level, seed);
        self.flips = vec![None; self.board.cells.len()];
        self.bursts.clear();
    }

    fn reset(&mut self, level: usize) {
        if level != self.level
            && let Err(e) = storage::save("reef-level.txt", &level.to_string())
        {
            eprintln!("Could not save reef level: {e}");
        }
        self.set_board(level, fastrand::u64(..));
        self.started = None;
        self.elapsed = Duration::ZERO;
        self.cursor = None;
        self.flag_mode = false;
        self.dirty = true;
    }

    fn seconds(&self) -> u64 {
        let current = self.started.map_or(Duration::ZERO, |t| t.elapsed());
        (self.elapsed + current).as_secs_f64().ceil() as u64
    }

    fn stop(&mut self) {
        if let Some(start) = self.started.take() {
            self.elapsed += start.elapsed();
        }
    }

    pub(crate) fn quit(&mut self) {
        self.reset(self.level);
    }
    pub fn paused(&self) -> bool {
        self.board.phase == Phase::Paused
    }
    pub fn pause(&mut self) {
        if self.board.phase == Phase::Playing {
            self.stop();
            self.board.phase = Phase::Paused;
            self.dirty = true;
        }
    }

    fn toggle_pause(&mut self) {
        if self.paused() {
            self.started = Some(Instant::now());
            self.board.phase = Phase::Playing;
            self.dirty = true;
        } else {
            self.pause()
        }
    }

    fn play(&mut self, i: usize, mark: bool) {
        // Don't chord a clue while it still looks like a covered tile.
        if self.board.cells[i].open
            && self.flips[i].is_some_and(|f| self.time < f.start + FLIP * 0.35)
        {
            return;
        }
        let previous = self.board.phase;
        let before: Vec<_> = (0..self.board.cells.len())
            .map(|n| self.sprite(n))
            .collect();
        let changed = if mark {
            self.board.mark(i)
        } else {
            self.board.reveal(i)
        };
        if !changed {
            return;
        }
        // Resolve the move immediately for scoring, then animate just the changed faces.
        // A second click elsewhere can start another wave before this one finishes.
        self.bursts.push((i, self.time));
        let cols = self.board.cols;
        let center = match self.board.phase {
            Phase::Lost(n) => n,
            _ => i,
        };
        for (n, from) in before.into_iter().enumerate() {
            if self.sprite(n) != from {
                let dx = (n % cols).abs_diff(center % cols) as f32;
                let dy = (n / cols).abs_diff(center / cols) as f32;
                let distance = dx.hypot(dy);
                let delay = 0.085 * distance / (1. + 0.08 * distance);
                self.flips[n] = Some(Flip {
                    from,
                    start: self.time + delay,
                });
            }
        }
        if self.started.is_none() && !mark {
            self.started = Some(Instant::now());
        }
        self.dirty |= mark || self.board.phase != previous;
        self.tone = Some(match self.board.phase {
            Phase::Lost(_) => {
                self.stop();
                (250., 32., 0.5)
            }
            Phase::Won => {
                self.stop();
                let seconds = self.seconds().max(1);
                self.scores[self.level]
                    .finish(seconds.min(u32::MAX as u64) as u32, self.level as u32 + 1);
                let record = &mut self.best[self.level];
                if *record == 0 || seconds < *record {
                    *record = seconds;
                    let [a, b, c] = self.best;
                    if let Err(e) = storage::save(FILE, &format!("{a} {b} {c}")) {
                        eprintln!("Could not save Reef Sweep times: {e}");
                    }
                }
                (490., 1680., 0.52)
            }
            _ if mark => (550., 890., 0.09),
            _ => (410., 620., 0.07),
        });
    }

    fn grid(&self) -> (Vec2, f32) {
        let size = if self.level == 0 { 57. } else { 32. };
        let dimensions = vec2(self.board.cols as f32, self.board.rows as f32);
        (vec2(600., 447.) - dimensions * size * 0.5, size)
    }

    fn enabled(&self, action: Action) -> bool {
        match action {
            Action::Pause => matches!(self.board.phase, Phase::Playing | Phase::Paused),
            Action::Mode => self.board.active(),
            _ => true,
        }
    }

    fn target(&self) -> Option<Action> {
        if HOME.hit(self.mouse) {
            return Some(Action::Home);
        }
        for (action, x, w) in BUTTONS {
            if self.enabled(action) && hit(self.mouse, x, 48., w, 46.) {
                return Some(action);
            }
        }
        if !self.paused() && hit(self.mouse, 901., 118., 170., 42.) {
            return Some(Action::Scores);
        }
        if self.paused() {
            return crate::pause::button(self.mouse, Action::Pause, Action::Quit);
        }
        if !self.board.active() {
            return None;
        }
        let (origin, size) = self.grid();
        let p = (self.mouse - origin) / size;
        if p.x >= 0. && p.y >= 0. && p.x < self.board.cols as f32 && p.y < self.board.rows as f32 {
            Some(Action::Tile(p.y as usize * self.board.cols + p.x as usize))
        } else {
            None
        }
    }

    pub fn pointer(&mut self, p: Vec2) {
        self.mouse = p;
        self.cursor = match self.target() {
            Some(Action::Tile(i)) => Some(i),
            _ => None,
        };
    }
    pub fn interactive(&self) -> bool {
        if self.scores_visible() {
            return self.scores[self.level].interactive(self.mouse);
        }
        self.target().is_some()
    }

    pub fn click(&mut self, right: bool) -> bool {
        if self.scores_visible() {
            if !right {
                self.scores[self.level].click(self.mouse);
            }
            return false;
        }
        match self.target() {
            Some(Action::Tile(i)) => self.play(i, right || self.flag_mode),
            _ if right => {}
            Some(Action::Home) => {
                self.pause();
                return true;
            }
            Some(Action::Scores) => {
                self.pause();
                self.scores().open();
            }
            Some(Action::Level(level)) => self.reset(level),
            Some(Action::Quit) => {
                self.quit();
                return true;
            }
            Some(Action::Restart) => self.reset(self.level),
            Some(Action::Mode) => {
                self.flag_mode = !self.flag_mode;
                self.dirty = true;
            }
            Some(Action::Sound) => {
                crate::storage::toggle_mute(MUTE_FILE, &mut self.muted);
                self.dirty = true;
            }
            Some(Action::Pause) => self.toggle_pause(),
            None => {}
        }
        false
    }

    pub fn key(&mut self, key: KeyCode) -> bool {
        use KeyCode::*;
        match key {
            Escape if self.board.phase == Phase::Playing => self.pause(),
            Escape | F1 => {
                self.pause();
                return true;
            }
            KeyL => {
                self.pause();
                self.scores().open();
            }
            KeyP => self.toggle_pause(),
            KeyR => self.reset(self.level),
            KeyM => {
                crate::storage::toggle_mute(MUTE_FILE, &mut self.muted);
                self.dirty = true;
            }
            Digit1 => self.reset(0),
            Digit2 => self.reset(1),
            Digit3 => self.reset(2),
            Space | Enter if self.paused() => self.toggle_pause(),
            Space | Enter if !self.board.active() => self.reset(self.level),
            _ if self.board.active() => {
                let w = self.board.cols;
                let i = self.cursor.unwrap_or(self.board.rows / 2 * w + w / 2);
                self.cursor = Some(match key {
                    ArrowLeft | KeyA if !i.is_multiple_of(w) => i - 1,
                    ArrowRight | KeyD if i % w + 1 < w => i + 1,
                    ArrowUp | KeyW if i >= w => i - w,
                    ArrowDown | KeyS if i + w < self.board.cells.len() => i + w,
                    KeyF | Space | Enter => {
                        self.play(i, key == KeyF);
                        i
                    }
                    _ => i,
                });
            }
            _ => {}
        }
        false
    }

    pub fn tick(&mut self, dt: f32, audio: Option<&Audio>) -> bool {
        self.dirty |= self.credit.tick(dt);
        if let Some((a, b, len)) = self.tone.take()
            && !self.muted
            && let Some(out) = audio
        {
            out.sweep(a, b, len);
        }
        if !self.paused() {
            self.time += dt;
            self.bursts.retain(|&(_, start)| self.time - start < BURST);
        }
        !self.paused() || self.dirty
    }

    pub fn render(&mut self, gpu: &Gpu, w: u32, h: u32) -> Scene {
        if self.prompts != gpu.prompts {
            self.prompts = gpu.prompts;
            self.upload = true;
        }
        let panel = self.paused() || self.scores_visible();
        let changed = std::mem::take(&mut self.scores().dirty);
        if panel {
            if !self.showing_scores || changed || self.upload || self.dirty {
                if self.upload {
                    self.upload_art(gpu);
                }
                self.shown = self.seconds();
                self.header(gpu);
                self.showing_scores = true;
                self.upload = false;
                self.dirty = false;
            }
            let mut scene = Scene::arcade(w, h, true);
            scene.layers.popup = Some(crate::leaderboard::PANEL);
            scene.controls(true);
            return scene;
        }
        self.upload |= std::mem::take(&mut self.showing_scores);
        let seconds = self.seconds();
        if std::mem::take(&mut self.upload) {
            self.upload_art(gpu);
            self.dirty = true;
        }
        if std::mem::take(&mut self.dirty) || self.shown != seconds {
            self.shown = seconds;
            self.header(gpu);
        }
        self.scene(w, h)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview(level: usize) -> Self {
        let mut r = Self::new(184);
        r.set_board(level, 184);
        r.board.reveal(r.board.cells.len() / 2);
        for i in 0..r.board.cells.len() {
            if r.board.cells[i].mine && r.board.flags < 3 {
                r.board.mark(i);
            }
        }
        r.elapsed = Duration::from_secs(24);
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wins_record_initials_on_the_right_difficulty_and_keep_legacy_bests() {
        use winit::keyboard::{Key, NamedKey};
        storage::save(FILE, "8 0 9").unwrap();
        storage::save("initials.txt", "ACE").unwrap();
        let mut r = Reef::load();
        r.reset(1);
        r.set_board(1, 184);
        r.play(136, false);
        r.elapsed = Duration::from_millis(42200);
        for i in 0..r.board.cells.len() {
            if !r.board.cells[i].mine && !r.board.cells[i].open {
                r.play(i, false);
            }
        }
        assert_eq!(r.board.phase, Phase::Won);
        assert!(r.scores_visible());
        r.scores().key(KeyCode::Enter, &Key::Named(NamedKey::Enter));
        r.persist();
        assert_eq!(storage::load(TABLES[1]).unwrap(), "ACE 43 2\n");
        let r = Reef::load();
        assert_eq!(r.best, [8, 43, 9]);
        assert_eq!(r.scores.each_ref().map(|b| b.best()), [0, 43, 0]);
    }

    #[test]
    fn demo_makes_progress_without_recording_a_win() {
        let mut r = Reef::demo();
        for tick in 0..720 {
            r.demo_step(tick);
        }
        let open = r.board.cells.iter().filter(|c| c.open).count();
        for tick in 720..1920 {
            r.demo_step(tick);
        }
        assert!(r.board.cells.iter().filter(|c| c.open).count() > open + 5);
        assert_eq!(r.board.phase, Phase::Playing);
        assert!(storage::load(FILE).is_none());
    }

    #[test]
    fn level_and_sound_survive_reload() {
        let mut reef = Reef::load();
        reef.key(KeyCode::Digit3);
        reef.key(KeyCode::KeyM);
        let restored = Reef::load();
        assert_eq!(restored.level, 2);
        assert!(restored.muted);
    }

    #[test]
    fn reveals_spread_from_click_and_freeze_on_pause() {
        let mut r = Reef::new(15);
        for level in 0..3 {
            r.set_board(level, 15);
            let i = r.board.cols * (r.board.rows / 2) + r.board.cols / 2;
            r.play(i, false);
            assert_eq!(r.flips[i].unwrap().start, r.time);
            assert!(r.flips[i + 1].unwrap().start > r.time);
            assert!(r.flips[i + 1 + r.board.cols].unwrap().start > r.flips[i + 1].unwrap().start);
            let now = r.time;
            r.pause();
            r.tick(1., None);
            assert_eq!(r.time, now);
            r.toggle_pause();
            for _ in 0..30 {
                r.tick(0.05, None);
                assert!(r.scene(1200, 800).fits_vertex_buffer());
            }
            assert!(r.flips.iter().flatten().all(|f| f.start + FLIP < r.time));
            r.reset(level);
            assert!(r.flips.iter().all(Option::is_none));
            assert!(r.bursts.is_empty());
        }
    }

    #[test]
    fn quit_resets_the_board_at_the_selected_level() {
        let mut r = Reef::preview(1);
        r.pause();
        r.pointer(vec2(720., 669.));
        assert!(r.click(false));
        assert_eq!(
            (r.level, r.board.phase, r.board.flags, r.seconds()),
            (1, Phase::Ready, 0, 0)
        );
    }

    #[test]
    fn pointer_flag_pause_and_return_preserve_play() {
        let mut r = Reef::new(15);
        let (origin, size) = r.grid();
        r.pointer(origin + Vec2::splat(size * 0.5));
        r.click(true);
        assert_eq!(r.board.flags, 1);
        assert!(r.started.is_none());
        r.pointer(vec2(600., 446.));
        r.click(false);
        assert!(r.board.cells[40].open);
        assert!(!r.key(KeyCode::Escape));
        assert!(r.key(KeyCode::Escape));
        assert!(r.paused() && r.started.is_none());
        let elapsed = r.elapsed;
        r.show(vec2(480., 669.));
        r.tick(5., None);
        assert_eq!(r.elapsed, elapsed);
        r.click(false);
        assert!(r.started.is_some());
        assert!(r.board.cells[0].flagged);
        r.key(KeyCode::KeyR);
        assert_eq!(r.board.phase, Phase::Ready);
        assert_eq!(r.seconds(), 0);
    }

    #[test]
    fn keyboard_navigation_and_grid_edges_match_each_difficulty() {
        let mut r = Reef::new(15);
        for level in 0..3 {
            r.reset(level);
            let (p, k) = r.grid();
            r.pointer(p);
            r.key(KeyCode::KeyD);
            r.key(KeyCode::KeyS);
            assert_eq!(r.cursor, Some(r.board.cols + 1));
            r.key(KeyCode::KeyW);
            r.key(KeyCode::KeyA);
            r.key(KeyCode::ArrowLeft);
            assert_eq!(r.cursor, Some(0));
            r.key(KeyCode::KeyF);
            r.key(KeyCode::ArrowRight);
            r.key(KeyCode::Space);
            assert!(r.board.cells[0].flagged && r.board.cells[1].open);
            let edge = p + vec2(r.board.cols as f32, r.board.rows as f32) * k;
            r.pointer(edge - Vec2::ONE);
            assert_eq!(r.cursor, Some(r.board.cells.len() - 1));
            r.pointer(edge);
            assert_eq!(r.cursor, None);
            assert!(r.scene(1200, 800).fits_vertex_buffer());
        }
    }
}
