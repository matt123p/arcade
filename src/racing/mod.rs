mod desk;
mod finish;
pub mod models;
mod pinball;
mod race;
mod scenery;
mod tracks;
mod trails;
mod ui;
pub use tracks::TRACKS;

use crate::render::{Gpu, Scene};
use glam::Vec2;
use race::*;
use winit::keyboard::KeyCode::{self, *};

const SETTINGS: &str = "rally-settings.txt";
const BINDINGS: [[KeyCode; 4]; 4] = [
    [ArrowUp, ArrowLeft, ArrowDown, ArrowRight],
    [KeyW, KeyA, KeyS, KeyD],
    [KeyI, KeyJ, KeyK, KeyL],
    [KeyT, KeyF, KeyG, KeyH],
];
#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Garage,
    Driving,
    Pause,
    Finish,
    Results,
}
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Home,
    Count(usize),
    Vehicle(usize, usize),
    Track(usize),
    Auto,
    Rivals,
    Start,
    NextRace,
    Skip,
    Pause,
    Garage,
    Sound,
}

pub struct Rally {
    stage: Stage,
    players: usize,
    models: [usize; 4],
    course: usize,
    auto: bool,
    difficulty: Difficulty,
    race: Race,
    inputs: [Input; 4],
    remainder: f32,
    hover: Option<Action>,
    pressed: Option<Action>,
    dirty: bool,
    upload_track: bool,
    time: f32,
    pub muted: bool,
}
impl Rally {
    pub fn music(&self) -> crate::music::Theme {
        use crate::music::Theme;
        match self.stage {
            Stage::Garage => Theme::Garage,
            Stage::Finish | Stage::Results => {
                match self.race.order().iter().position(|&id| id < self.players) {
                    Some(0) => Theme::Best,
                    Some(1 | 2) => Theme::Good,
                    _ => Theme::Bad,
                }
            }
            _ if self.race.time < 0. => Theme::Grid,
            _ if self.race.drivers[..self.players]
                .iter()
                .any(|d| d.lap(&self.race.track) == LAPS) =>
            {
                Theme::FinalLap
            }
            _ => Theme::Pocket,
        }
    }
    pub fn driving(&self) -> bool {
        self.stage == Stage::Driving
    }
    pub fn paused(&self) -> bool {
        self.stage == Stage::Pause
    }
    fn next_course(&self) -> usize {
        (self.course + 1) % TRACKS.len()
    }
    pub fn load() -> Self {
        let mut rally = Self::new();
        if let Some(data) = crate::storage::load(SETTINGS) {
            rally.restore_settings(&data);
        }
        rally
    }
    fn restore_settings(&mut self, data: &str) -> Option<()> {
        let mut fields = data.split_whitespace();
        let players = fields.next()?.parse::<usize>().ok()?;
        let course = fields.next()?.parse::<usize>().ok()?;
        let auto = fields.next()?.parse().ok()?;
        let difficulty = match fields.next()? {
            "Relaxed" => Difficulty::Relaxed,
            "Sport" => Difficulty::Sport,
            "Expert" => Difficulty::Expert,
            _ => return None,
        };
        let muted = fields.next()?.parse().ok()?;
        let mut models = [0; 4];
        for model in &mut models {
            *model = fields.next()?.parse().ok()?;
        }
        if !(1..=4).contains(&players)
            || course >= TRACKS.len()
            || models.iter().any(|&m| m >= NAMES.len())
            || fields.next().is_some()
        {
            return None;
        }
        self.players = players;
        self.course = course;
        self.auto = auto;
        self.difficulty = difficulty;
        self.muted = muted;
        self.models = models;
        Some(())
    }
    fn save_settings(&self) {
        let [a, b, c, d] = self.models;
        let data = format!(
            "{} {} {} {:?} {} {a} {b} {c} {d}",
            self.players, self.course, self.auto, self.difficulty, self.muted
        );
        if let Err(e) = crate::storage::save(SETTINGS, &data) {
            eprintln!("Could not save rally settings: {e}");
        }
    }
    pub fn new() -> Self {
        let models = [0, 1, 2, 3];
        Self {
            stage: Stage::Garage,
            players: 1,
            models,
            course: 0,
            auto: true,
            difficulty: Difficulty::default(),
            race: Race::new(0, 1, models, true, 0),
            inputs: Default::default(),
            remainder: 0.,
            hover: None,
            pressed: None,
            dirty: true,
            upload_track: true,
            time: 0.,
            muted: false,
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview(mode: &str, course: usize, seconds: Option<f32>) -> Self {
        let mut r = Self::new();
        r.course = course;
        if mode != "garage" {
            // Use a reproducible CPU grid for screenshots.
            r.players = 0;
            r.start_race(0);
            if mode != "grid" {
                let steps = if mode == "results" {
                    90 * 120
                } else {
                    seconds.map_or(1030, |s| {
                        ((s.clamp(0., 87.) - r.race.time) / STEP).round() as usize
                    })
                };
                for _ in 0..steps {
                    r.race.step(&[Input::default(); 4]);
                    if r.race.drivers.iter().all(|d| d.finish.is_some()) {
                        break;
                    }
                }
            }
            r.players = 4;
            r.race.players = 4;
            if mode == "results" {
                r.time = seconds.unwrap_or(6.).clamp(0., 10.);
                r.stage = if r.time < finish::READY {
                    Stage::Finish
                } else {
                    Stage::Results
                };
            }
            if mode == "pause" {
                r.stage = Stage::Pause;
            }
        }
        r
    }
    pub fn show(&mut self) {
        self.dirty = true;
    }
    pub fn focus_lost(&mut self) {
        self.inputs = Default::default();
        self.pressed = None;
        if self.stage == Stage::Driving {
            self.act(Action::Pause);
        }
    }
    pub fn key(&mut self, key: KeyCode, down: bool) -> bool {
        if self.stage == Stage::Driving {
            for (keys, i) in BINDINGS.iter().zip(&mut self.inputs) {
                if key == keys[0] {
                    i.gas = down
                }
                if key == keys[1] {
                    i.left = down
                }
                if key == keys[2] {
                    i.brake = down
                }
                if key == keys[3] {
                    i.right = down
                }
            }
        }
        if !down {
            return false;
        }
        use Action::*;
        let action = match (self.stage, key) {
            (_, KeyM) => Sound,
            (Stage::Finish, Enter | Space | Escape) => Skip,
            (Stage::Garage, Escape) => Home,
            (Stage::Garage, ArrowLeft) => Track(TRACKS.len() - 1),
            (Stage::Garage, ArrowRight) => Track(1),
            (Stage::Garage, Digit1) => Count(1),
            (Stage::Garage, Digit2) => Count(2),
            (Stage::Garage, Digit3) => Count(3),
            (Stage::Garage, Digit4) => Count(4),
            (Stage::Garage, KeyA) => Auto,
            (Stage::Garage, KeyD) if self.players < 4 => Rivals,
            (Stage::Pause | Stage::Driving, Escape | KeyP) => Pause,
            (Stage::Pause, Enter | Space) => Pause,
            (Stage::Pause | Stage::Results, KeyR) => Start,
            (Stage::Pause, KeyG) | (Stage::Results, Escape) => Garage,
            (Stage::Garage, Enter | Space) => Start,
            (Stage::Results, Enter | Space) => NextRace,
            (Stage::Garage, _) => {
                let Some(i) = [KeyQ, KeyW, KeyE, KeyR].iter().position(|&k| k == key) else {
                    return false;
                };
                Vehicle(i, 1)
            }
            _ => return false,
        };
        self.act(action)
    }
    pub fn pointer(&mut self, p: Vec2) {
        let hover = ui::at(self, p);
        self.dirty |= self.hover != hover;
        self.hover = hover;
    }
    pub fn interactive(&self) -> bool {
        self.hover.is_some()
    }
    pub fn mouse(&mut self, down: bool) -> bool {
        if down {
            self.pressed = self.hover
        } else if let Some(a) = self.pressed.take()
            && self.hover == Some(a)
        {
            return self.act(a);
        }
        false
    }
    fn start_race(&mut self, seed: u64) {
        self.race = Race::new(self.course, self.players, self.models, self.auto, seed);
        self.race.difficulty = self.difficulty;
        self.inputs = Default::default();
        self.stage = Stage::Driving;
        self.remainder = 0.;
        self.upload_track = true;
    }
    fn act(&mut self, act: Action) -> bool {
        use Action::*;
        self.dirty = true;
        self.hover = None;
        self.pressed = None;
        match act {
            Home => {
                self.stage = Stage::Garage;
                return true;
            }
            Skip => {
                self.stage = Stage::Results;
                self.time = finish::READY;
            }
            Count(n) => self.players = n,
            Vehicle(i, change) => self.models[i] = (self.models[i] + change) % NAMES.len(),
            Track(change) => self.course = (self.course + change) % TRACKS.len(),
            Auto => self.auto = !self.auto,
            Rivals => self.difficulty = self.difficulty.next(),
            Sound => self.muted = !self.muted,
            Start | NextRace => {
                if act == NextRace {
                    self.course = self.next_course();
                }
                self.start_race(fastrand::u64(..));
            }
            Pause => {
                self.inputs = Default::default();
                self.stage = if self.stage == Stage::Pause {
                    Stage::Driving
                } else {
                    Stage::Pause
                };
            }
            Garage => self.stage = Stage::Garage,
        }
        if matches!(
            act,
            Count(_) | Vehicle(..) | Track(_) | Auto | Rivals | Sound | NextRace
        ) {
            self.save_settings();
        }
        false
    }

    pub fn tick(&mut self, dt: f32, audio: Option<&crate::audio::Audio>) -> bool {
        let last = self.time;
        self.time += dt;
        if self.stage == Stage::Finish {
            if last < finish::PODIUM && self.time >= finish::PODIUM {
                self.dirty = true;
                self.hover = None;
                self.pressed = None;
            }
            if self.time >= finish::READY {
                self.stage = Stage::Results;
                self.dirty = true;
                self.hover = None;
                self.pressed = None;
            }
        }
        if self.stage == Stage::Driving {
            let before = ui::hud(&self.race);
            self.remainder += dt;
            while self.remainder >= STEP {
                self.race.step(&self.inputs);
                self.remainder -= STEP;
                if self.race.complete() {
                    self.stage = Stage::Finish;
                    self.inputs = Default::default();
                    self.pressed = None;
                    self.hover = None;
                    self.dirty = true;
                    self.time = 0.;
                    break;
                }
            }
            self.dirty |= before != ui::hud(&self.race);
            for cue in self.race.cues.drain(..) {
                if !self.muted
                    && let Some(out) = audio
                {
                    out.race(cue);
                }
            }
        }
        if let Some(out) = audio {
            let speed = if self.stage == Stage::Driving && !self.muted {
                self.race.drivers[..self.players]
                    .iter()
                    .filter(|d| d.finish.is_none())
                    .map(|d| d.velocity.length())
                    .fold(0., f32::max)
            } else {
                0.
            };
            out.engine(speed);
            out.crowd(if self.stage == Stage::Finish && !self.muted {
                finish::cheers(self.time)
            } else {
                0.
            });
        }
        self.dirty
            || matches!(self.stage, Stage::Driving | Stage::Garage | Stage::Finish)
            || self.stage == Stage::Results && self.time < 6.
    }
    pub fn render(&mut self, gpu: &Gpu, w: u32, h: u32) -> Scene {
        let track = self.stage != Stage::Garage;
        if self.upload_track && track {
            gpu.circuit(&desk::draw(&self.race.track, self.course, &gpu.fonts));
            self.upload_track = false;
        }
        if self.dirty {
            gpu.overlay(&ui::draw(self, &gpu.fonts));
            self.dirty = false;
        }
        let mut s = Scene::arcade(w, h, track);
        if !track {
            crate::launcher::starlight(&mut s, self.time, true);
            for i in 0..4 {
                models::vehicle(
                    &mut s,
                    self.models[i],
                    i,
                    glam::vec2(204. + 264. * i as f32, 363.),
                    0.56 + 0.23 * (self.time * 1.4 + i as f32).sin(),
                    2.95,
                    self.time,
                );
            }
        } else {
            let ending = matches!(self.stage, Stage::Finish | Stage::Results);
            let elapsed = if ending {
                self.time.min(finish::PODIUM)
            } else {
                0.
            };
            scenery::animate(
                &mut s,
                TRACKS[self.course].location,
                self.race.time + elapsed,
            );
            models::trackside(&mut s, &self.race);
            for (i, d) in self.race.drivers.iter().enumerate() {
                if ending || d.finish.is_some() {
                    finish::coast(&mut s, &self.race, i, elapsed);
                    continue;
                }
                models::effect(&mut s, d);
                let pos = d.pos - Vec2::Y * d.height * 0.64;
                if d.power() == Some(race::Power::Turbo) {
                    let f = Vec2::from_angle(d.angle);
                    for v in [-1., 1.] {
                        let tip = pos + f.perp() * v * 9. - f * 17.;
                        let length = 24. + 9. * (self.time * 41.).sin();
                        s.triangle(
                            [tip - f.perp() * 4., tip + f.perp() * 4., tip - f * length]
                                .map(|p| p.extend((d.pos.y - 400.) * 0.43 + d.height)),
                            [0.31, 1., 0.92, 1.],
                        );
                    }
                }
                models::racing_toy(&mut s, d, i, 1.);
                if i < self.players {
                    let above = pos - glam::vec2(0., 36.);
                    let below = pos.y < 132.
                        || (d.pos.y < 690.
                            && self.race.drivers.iter().any(|other| {
                                other.finish.is_none() && other.pos.distance(above) < 31.
                            }));
                    models::pointer(&mut s, pos, i, below);
                    models::bonus(&mut s, d, d.pos.y < 161. || (d.pos.y < 673. && !below));
                }
            }
            if ending {
                finish::scene(&mut s, self);
            } else {
                s.controls(true);
            }
        }
        s
    }
}
pub use race::Cue;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn garage_settings_round_trip_and_reject_invalid_indices() {
        use Action::*;
        let mut r = Rally::new();
        for action in [Count(2), Vehicle(0, 1), Track(1), Auto, Rivals, Sound] {
            r.act(action);
        }
        let saved = Rally::load();
        assert_eq!(saved.players, 2);
        assert_eq!(saved.models, r.models);
        assert_eq!(saved.course, 1);
        assert_eq!(saved.difficulty, Difficulty::Expert);
        assert!(!saved.auto && saved.muted);
        crate::storage::save(SETTINGS, "2 1 false Expert true 0 1 2 999").unwrap();
        assert_eq!(Rally::load().players, 1);
    }

    use crate::music::Theme;
    #[test]
    fn music_follows_humans_and_finish_order() {
        let mut r = Rally::new();
        assert_eq!(r.music(), Theme::Garage);
        r.act(Action::Start);
        assert_eq!(r.music(), Theme::Grid);
        r.race.time = 1.;
        r.race.drivers[1].progress = 2.1 * r.race.track.length;
        assert_eq!(r.music(), Theme::Pocket);
        r.race.drivers[0].progress = 2.2 * r.race.track.length;
        assert_eq!(r.music(), Theme::FinalLap);
        r.stage = Stage::Finish;
        assert_eq!(r.music(), Theme::Best);
        r.stage = Stage::Results;
        assert_eq!(r.music(), Theme::Best);
        r.race.drivers[1].finish = Some(4.);
        assert_eq!(r.music(), Theme::Good);
        r.race.drivers[2].finish = Some(5.);
        r.race.drivers[3].finish = Some(6.);
        assert_eq!(r.music(), Theme::Bad);
    }
    fn click(r: &mut Rally, x: f32, y: f32) -> bool {
        r.pointer(Vec2::new(x, y));
        r.mouse(true);
        r.mouse(false)
    }

    #[test]
    fn quit_returns_to_the_launcher_and_reopens_in_the_garage() {
        let mut r = Rally::new();
        r.key(Space, true);
        r.key(Escape, true);
        assert!(click(&mut r, 600., 577.));
        assert_eq!(r.stage, Stage::Garage);
    }

    #[test]
    fn course_selector_wraps_in_both_directions() {
        let mut r = Rally::new();
        assert!(TRACKS.len() >= 10);
        click(&mut r, 120., 602.);
        assert_eq!(r.course, TRACKS.len() - 1);
        r.key(ArrowRight, true);
        assert_eq!(r.course, 0);
        r.key(ArrowLeft, true);
        for expected in 0..TRACKS.len() {
            click(&mut r, 414., 602.);
            assert_eq!(r.course, expected);
        }
    }

    #[test]
    fn rivals_selector_applies_to_restart_and_skips_all_human_games() {
        let mut r = Rally::new();
        assert_eq!(r.difficulty, Difficulty::Sport);
        click(&mut r, 969., 169.);
        assert_eq!(r.difficulty, Difficulty::Expert);
        r.key(KeyD, true);
        r.key(Enter, true);
        assert_eq!(r.race.difficulty, Difficulty::Relaxed);
        r.key(KeyP, true);
        r.key(KeyR, true);
        assert_eq!(r.race.difficulty, Difficulty::Relaxed);
        r.key(KeyP, true);
        r.key(KeyG, true);
        r.key(Digit4, true);
        click(&mut r, 969., 169.);
        assert_eq!(r.difficulty, Difficulty::Relaxed);
    }

    #[test]
    fn local_player_counts_and_bindings() {
        for n in 1..=4 {
            let mut r = Rally::new();
            click(&mut r, 502. + 65. * (n - 1) as f32, 169.);
            click(&mut r, 292., 425.);
            click(&mut r, 414., 602.);
            click(&mut r, 602., 602.);
            click(&mut r, 940., 602.);
            assert_eq!(r.stage, Stage::Driving);
            assert_eq!(r.race.players, n);
            assert_eq!(r.race.drivers[0].model, 1);
            assert_eq!(r.course, 1);
            assert!(!r.race.auto);
            for (i, keys) in BINDINGS.iter().enumerate().take(n) {
                r.key(keys[0], true);
                r.key(keys[1], true);
                assert!(r.inputs[i].gas && r.inputs[i].left);
                r.key(keys[1], false);
                assert!(!r.inputs[i].left);
            }
            // Allow even the slowest starter in the back row to cross the line.
            for _ in 0..20 {
                r.tick(0.25, None);
            }
            assert!(r.race.drivers.iter().all(|d| d.progress > 0.));
            r.focus_lost();
            let time = r.race.time;
            r.tick(0.25, None);
            assert_eq!(r.stage, Stage::Pause);
            assert_eq!(r.race.time, time);
            assert!(r.inputs.iter().all(|i| !i.gas));
            r.key(Escape, true);
            assert_eq!(r.stage, Stage::Driving);
            click(&mut r, 1120., 39.);
            click(&mut r, 600., 455.);
            assert_eq!(r.stage, Stage::Garage);
            assert!(!click(&mut r, 140., 68.));
            assert!(click(&mut r, 36., 48.));
        }
    }

    #[test]
    fn finish_waits_for_humans_and_restart_clears_results() {
        let mut rally = Rally::new();
        rally.key(Digit2, true);
        rally.key(Enter, true);
        rally.race.time = 50.;
        rally.race.drivers[0].finish = Some(49.);
        rally.tick(0.1, None);
        assert_eq!(rally.stage, Stage::Driving);
        let last = rally.race.track.length * LAPS as f32;
        let (pos, dir) = rally.race.track.sample(last - 1.);
        let d = &mut rally.race.drivers[1];
        d.pos = pos;
        d.velocity = dir * 180.;
        d.angle = dir.to_angle();
        d.progress = last - 1.;
        rally.tick(0.1, None);
        assert_eq!(rally.stage, Stage::Finish);
        assert_eq!(rally.race.order()[..2], [0, 1]);
        let time = rally.race.time;
        let locked = rally.race.drivers.map(|d| (d.progress, d.score, d.finish));
        for _ in 0..16 {
            rally.tick(0.25, None);
        }
        assert_eq!(rally.stage, Stage::Results);
        assert_eq!(time, rally.race.time);
        assert_eq!(
            locked,
            rally.race.drivers.map(|d| (d.progress, d.score, d.finish))
        );
        rally.key(Enter, true);
        assert_eq!(rally.stage, Stage::Driving);
        assert_eq!(rally.course, 1);
        assert_eq!(rally.race.players, 2);
        assert!(rally.race.drivers.iter().all(|d| d.finish.is_none()));
        assert_eq!(rally.race.time, -3.);
        assert!(rally.race.drivers.iter().all(|d| d.score == 0));
    }

    #[test]
    fn skipping_the_presentation_cannot_trigger_a_rematch() {
        let mut r = Rally::preview("results", 6, Some(0.75));
        assert_eq!(r.stage, Stage::Finish);
        r.key(KeyR, true);
        assert_eq!(r.stage, Stage::Finish);
        click(&mut r, 1120., 39.);
        assert_eq!(r.stage, Stage::Results);
        click(&mut r, 344., 716.);
        assert_eq!(r.stage, Stage::Garage);
        assert_eq!(r.course, 6);

        for key in [Space, Enter, Escape] {
            let mut r = Rally::preview("results", 0, Some(finish::PODIUM + 0.3));
            r.key(key, true);
            r.key(key, false);
            assert_eq!(r.stage, Stage::Results);
            assert!(r.race.complete());
            click(&mut r, 574., 716.);
            assert_eq!(r.stage, Stage::Driving);
            assert_eq!(r.course, 0);
            assert_eq!(r.race.time, -3.);
        }
    }

    #[test]
    fn podium_keeps_the_setup_across_wrap_replay_and_exit() {
        let mut r = Rally::new();
        for key in [ArrowLeft, Digit2, KeyQ, KeyA, KeyD, Enter] {
            r.key(key, true);
        }
        r.stage = Stage::Results;
        r.upload_track = false;
        click(&mut r, 832., 742.);
        assert_eq!(r.course, 0);
        assert_eq!(r.stage, Stage::Driving);
        assert!(r.upload_track);
        assert_eq!(r.music(), Theme::Grid);
        assert_eq!(r.race.players, 2);
        assert_eq!(r.race.drivers[0].model, 1);
        assert!(!r.race.auto);
        assert_eq!(r.race.difficulty, Difficulty::Expert);
        r.stage = Stage::Results;
        r.race.time = 40.;
        r.key(KeyR, true);
        assert_eq!(r.stage, Stage::Driving);
        assert_eq!(r.race.time, -3.);
        assert_eq!(r.course, 0);
        r.stage = Stage::Results;
        r.key(Escape, true);
        assert_eq!(r.stage, Stage::Garage);
    }
}
