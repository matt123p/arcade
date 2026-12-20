mod race;
mod ui;
mod world;
use crate::{
    audio::Audio,
    launcher::hit,
    leaderboard::Board,
    render::{Gpu, Scene},
};
use glam::Vec2;
use race::*;
pub use ui::marquee;
use winit::keyboard::KeyCode;
pub use world::attract;

const FILES: [&str; 3] = ["gt-coral.txt", "gt-alpine.txt", "gt-quay.txt"];
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Arcade,
    Play,
    Menu,
    Prev,
    Next,
    Paint,
    Scores,
    Mute,
    Pause,
}
#[derive(PartialEq)]
struct Hud {
    phase: Phase,
    grid: u8,
    place: usize,
    lap: usize,
    muted: bool,
    hover: Option<Action>,
    paint: usize,
    advice: Option<Advice>,
}

pub struct Tour {
    race: Race,
    mouse: Vec2,
    muted: bool,
    elapsed: f32,
    boards: [Board; 3],
    sky: Option<usize>,
    hud: Option<Hud>,
}
impl Tour {
    pub fn music(&self) -> crate::music::Theme {
        use crate::music::Theme;
        match self.race.phase {
            Phase::Race | Phase::Paused if self.race.grid <= 0. => {
                if self.race.lap() == 2 {
                    Theme::SunsetFinal
                } else {
                    Theme::Sunset
                }
            }
            _ => Theme::Silent,
        }
    }
    pub fn paused(&self) -> bool {
        self.race.phase == Phase::Paused
    }
    fn new(boards: [Board; 3]) -> Self {
        Self {
            race: Race::new(0, 0),
            mouse: Vec2::splat(-1.),
            muted: false,
            elapsed: 0.,
            boards,
            sky: None,
            hud: None,
        }
    }
    pub fn load() -> Self {
        Self::new(FILES.map(Board::load))
    }
    pub fn board(&mut self) -> &mut Board {
        &mut self.boards[self.race.track.id]
    }
    pub fn persist(&mut self) {
        for (board, file) in self.boards.iter_mut().zip(FILES) {
            board.persist(file);
        }
    }
    pub fn show(&mut self, p: Vec2) {
        self.sky = None;
        self.hud = None;
        self.mouse = p;
    }
    pub fn focus_lost(&mut self) {
        self.race.pause();
    }
    pub fn pointer(&mut self, p: Vec2) {
        self.mouse = p;
    }
    fn button(&self) -> Option<Action> {
        use Action::*;
        let p = self.mouse;
        let phase = self.race.phase;
        let racing = matches!(phase, Phase::Race | Phase::Grid);
        if racing && hit(p, 1118., 47., 116., 44.) {
            return Some(Pause);
        }
        if !racing && crate::launcher::HOME.hit(p) {
            return Some(Arcade);
        }
        if hit(p, ui::mute_x(racing), 47., 132., 44.) {
            return Some(Mute);
        }
        if phase == Phase::Menu {
            for (x, y, w, a) in [
                (92., 283., 54., Prev),
                (433., 283., 54., Next),
                (265., 377., 360., Paint),
                (265., 474., 360., Play),
                (265., 544., 360., Scores),
            ] {
                if hit(p, x, y, w, 54.) {
                    return Some(a);
                }
            }
        } else if matches!(phase, Phase::Paused | Phase::Result) {
            for (y, a) in [(453., Play), (518., Menu), (583., Scores)] {
                if hit(p, 600., y, 342., 52.) {
                    return Some(a);
                }
            }
        }
        None
    }
    pub fn interactive(&self) -> bool {
        let b = &self.boards[self.race.track.id];
        if b.visible() {
            b.interactive(self.mouse)
        } else {
            self.button().is_some()
        }
    }
    fn act(&mut self, a: Action) -> bool {
        use Action::*;
        let r = &mut self.race;
        match a {
            Arcade => {
                r.pause();
                return true;
            }
            Pause => r.pause(),
            Play if r.phase == Phase::Paused => r.resume(),
            Play => r.start(),
            Menu => *r = Race::new(r.track.id, r.cars[0].paint),
            Prev | Next => {
                let id = (r.track.id + if a == Next { 1 } else { NAMES.len() - 1 }) % NAMES.len();
                *r = Race::new(id, r.cars[0].paint);
                self.hud = None;
            }
            Paint => {
                for c in &mut r.cars {
                    c.paint = (c.paint + 1) % PAINT.len();
                }
            }
            Scores => {
                r.pause();
                self.boards[r.track.id].open();
            }
            Mute => self.muted = !self.muted,
        }
        false
    }
    pub fn click(&mut self) -> bool {
        let p = self.mouse;
        if self.board().visible() {
            self.board().click(p);
            return false;
        }
        self.button().is_some_and(|a| self.act(a))
    }
    pub fn key(&mut self, key: KeyCode, down: bool) -> bool {
        use KeyCode::*;
        let phase = self.race.phase;
        if down {
            let action = match key {
                Escape | F1 => Some(Action::Arcade),
                KeyM => Some(Action::Mute),
                KeyL => Some(Action::Scores),
                KeyP if phase == Phase::Paused => Some(Action::Play),
                KeyP if matches!(phase, Phase::Grid | Phase::Race) => Some(Action::Pause),
                KeyG if matches!(phase, Phase::Paused | Phase::Result) => Some(Action::Menu),
                ArrowLeft | KeyA if phase == Phase::Menu => Some(Action::Prev),
                ArrowRight | KeyD if phase == Phase::Menu => Some(Action::Next),
                KeyC if phase == Phase::Menu => Some(Action::Paint),
                Enter | Space if matches!(phase, Phase::Menu | Phase::Result | Phase::Paused) => {
                    Some(Action::Play)
                }
                _ => None,
            };
            if let Some(a) = action {
                return self.act(a);
            }
        }
        if matches!(phase, Phase::Race | Phase::Grid) {
            let input = &mut self.race.input;
            match key {
                ArrowLeft | KeyA => input.left = down,
                ArrowRight | KeyD => input.right = down,
                ArrowUp | KeyW => input.gas = down,
                ArrowDown | KeyS => input.brake = down,
                Space => input.drift = down,
                ShiftLeft | ShiftRight => input.boost = down,
                _ => {}
            }
        }
        false
    }
    pub fn tick(&mut self, dt: f32, audio: Option<&Audio>) -> bool {
        let r = &mut self.race;
        let before = r.phase;
        self.elapsed += dt;
        while self.elapsed >= STEP {
            r.step();
            self.elapsed -= STEP;
        }
        if before != Phase::Result && r.phase == Phase::Result {
            self.boards[r.track.id].finish(r.points(), r.place() as u32);
        }
        if let Some(a) = audio {
            a.crowd(if self.muted {
                0.
            } else {
                world::crowd::volume(r)
            });
            a.engine(if self.muted || r.phase != Phase::Race {
                0.
            } else {
                r.cars[0].speed * 3.6
            });
            if !self.muted {
                for sound in &r.sounds {
                    match sound {
                        Sound::Beep => a.sweep(440., 440., 0.13),
                        Sound::Go => a.sweep(890., 1040., 0.36),
                        Sound::Slide => a.sweep(328., 166., 0.22),
                        Sound::Boost => a.sweep(145., 1170., 0.52),
                        Sound::Impact => a.sweep(137., 36., 0.25),
                        Sound::Finish => a.play(crate::solitaire::play::Sound::Win),
                        Sound::Lap => a.sweep(554., 891., 0.28),
                    }
                }
            }
        }
        r.sounds.clear();
        matches!(before, Phase::Grid | Phase::Race)
    }
    pub fn render(&mut self, gpu: &Gpu, w: u32, h: u32) -> Scene {
        let r = &self.race;
        let id = r.track.id;
        if self.sky != Some(id) {
            gpu.circuit(&world::sky(id));
            self.sky = Some(id);
        }
        let hud = Hud {
            phase: r.phase,
            grid: r.grid.ceil() as u8,
            lap: r.lap(),
            place: r.place(),
            muted: self.muted,
            hover: self.button(),
            paint: r.cars[0].paint,
            advice: r.advice,
        };
        let board = &mut self.boards[id];
        if std::mem::take(&mut board.dirty) || self.hud.as_ref() != Some(&hud) {
            gpu.overlay(&ui::overlay(&gpu.fonts, r, &hud, board));
            self.hud = Some(hud);
        }
        let mut s = Scene::drive(w, h);
        world::draw(&mut s, r);
        s.mask_drive();
        s.controls(true);
        if !board.visible() && matches!(r.phase, Phase::Race | Phase::Grid) {
            ui::instruments(&mut s, r);
        }
        s
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview(mode: &str, id: usize, seconds: f32) -> Self {
        let mut p = Self::new(std::array::from_fn(|_| Board::default()));
        p.race = Race::new(id, 0);
        if matches!(mode, "drive" | "skid") {
            let r = &mut p.race;
            r.phase = Phase::Race;
            r.grid = 0.;
            r.input.gas = true;
            for _ in 0..(seconds.clamp(0., 180.) / STEP) as usize {
                r.guide();
                if mode == "skid" {
                    r.input.gas = true;
                    r.input.brake = false;
                    r.input.drift = false;
                }
                r.step();
                if r.phase == Phase::Result {
                    break;
                }
            }
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::Theme;
    use glam::vec2;

    #[test]
    fn music_tracks_green_light_and_final_lap() {
        let mut p = game();
        assert_eq!(p.music(), Theme::Silent);
        p.key(KeyCode::Enter, true);
        assert_eq!(p.music(), Theme::Silent);
        p.race.phase = Phase::Race;
        p.race.grid = 0.;
        assert_eq!(p.music(), Theme::Sunset);
        p.race.lap_one = 54.;
        assert_eq!(p.music(), Theme::SunsetFinal);
        p.race.pause();
        assert_eq!(p.music(), Theme::SunsetFinal);
        p.race.phase = Phase::Result;
        assert_eq!(p.music(), Theme::Silent);
    }

    fn game() -> Tour {
        Tour::new(std::array::from_fn(|_| Board::default()))
    }

    #[test]
    fn track_paint_grid_pause_and_return() {
        let mut p = game();
        p.key(KeyCode::ArrowLeft, true);
        assert_eq!(p.race.track.id, 2);
        p.pointer(vec2(433., 283.));
        p.click();
        assert_eq!(p.race.track.id, 0);
        p.key(KeyCode::KeyC, true);
        p.key(KeyCode::Enter, true);
        p.key(KeyCode::KeyW, true);
        p.tick(1., None);
        assert_eq!(p.race.phase, Phase::Grid);
        assert_eq!(p.race.cars[0].distance, 0.);
        p.focus_lost();
        let countdown = p.race.grid;
        p.tick(3., None);
        assert_eq!(p.race.grid, countdown);
        p.key(KeyCode::KeyP, true);
        p.key(KeyCode::ArrowUp, true);
        p.tick(3., None);
        assert_eq!(p.race.phase, Phase::Race);
        assert_eq!(p.race.cars[0].paint, 1);
        assert!(p.race.cars[0].speed > 0.);
        assert!(p.key(KeyCode::Escape, true));
        assert_eq!(p.race.phase, Phase::Paused);
        assert!(!p.race.input.gas);
        p.key(KeyCode::KeyG, true);
        assert_eq!(p.race.phase, Phase::Menu);
    }
    #[test]
    fn finished_run_only_enters_its_own_table_once() {
        let mut p = game();
        p.race.start();
        p.tick(3.25, None);
        p.race.cars[0].distance = p.race.track.length * 2. - 0.05;
        p.race.cars[0].speed = 45.;
        p.tick(0.1, None);
        assert_eq!(p.race.phase, Phase::Result);
        assert!(p.board().visible());
        p.board().click(vec2(600., 555.));
        p.board().click(vec2(600., 669.));
        p.tick(1., None);
        assert!(!p.board().visible());
        let score = p.race.points();
        assert_eq!(p.board().best(), score);
        p.key(KeyCode::KeyG, true);
        p.key(KeyCode::ArrowRight, true);
        assert_eq!(p.board().best(), 0);
    }
}
