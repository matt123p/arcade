mod controls;
mod hazards;
mod views;
pub(crate) use controls::Devices;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use controls::Pad;
use controls::{Device, Setup};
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
#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Garage,
    Driving,
    Pause,
    Finish,
    Results,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Action {
    Home,
    Count(usize),
    Devices,
    Ready(usize),
    Back(usize),
    Vehicle(usize, usize),
    Track(usize),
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
    cpu_models: [usize; RACERS],
    devices: Devices,
    setup: Setup,
    seats: [Device; 4],
    ready: [bool; 4],
    keyboard_input: [Input; 2],
    course: usize,
    difficulty: Difficulty,
    race: Race,
    cameras: [views::Camera; 4],
    inputs: [Input; 4],
    remainder: f32,
    hover: Option<Action>,
    pause_focus: Action,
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
        // Wait for the first hardware sample before limiting a saved four-player grid.
        if rally.players <= 2 {
            rally.assign(false);
        }
        rally
    }
    fn restore_settings(&mut self, data: &str) -> Option<()> {
        let mut fields = data.split_whitespace();
        let players = fields.next()?.parse::<usize>().ok()?;
        let course = fields.next()?.parse::<usize>().ok()?;
        // Older saves included a throttle toggle before the difficulty.
        let difficulty = match fields.next()? {
            "true" | "false" => fields.next()?,
            value => value,
        };
        let difficulty = match difficulty {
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
        self.difficulty = difficulty;
        self.muted = muted;
        self.models = models;
        Some(())
    }
    fn save_settings(&self) {
        let [a, b, c, d] = self.models;
        let data = format!(
            "{} {} {:?} {} {a} {b} {c} {d}",
            self.players, self.course, self.difficulty, self.muted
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
            cpu_models: std::array::from_fn(|_| fastrand::usize(..NAMES.len())),
            devices: Devices::default(),
            setup: Setup::Keys(1),
            seats: [Device::Wasd, Device::Cpu, Device::Cpu, Device::Cpu],
            ready: [false; 4],
            keyboard_input: Default::default(),
            course: 0,
            difficulty: Difficulty::default(),
            cameras: Default::default(),
            race: Race::new(0, 1, [0, 1, 2, 3, 1, 0], 0),
            inputs: Default::default(),
            remainder: 0.,
            hover: None,
            pause_focus: Action::Pause,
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
        r.cpu_models = [0, 1, 2, 3, 1, 0];
        if mode == "garage" {
            r.devices(Devices {
                pads: [Some(Pad::default()), None, None, None],
                ..Default::default()
            });
            r.players = 3;
            r.assign(false);
            r.ready[0] = true;
            r.ready[2] = true;
        } else {
            // Use a reproducible CPU grid for screenshots.
            r.players = 0;
            r.start_race(0);
            if mode != "grid" {
                let steps = if mode == "results" {
                    360 * 120
                } else {
                    seconds.map_or(1030, |s| {
                        ((s.clamp(0., 357.) - r.race.time) / STEP).round() as usize
                    })
                };
                for _ in 0..steps {
                    r.step_race();
                    if r.race.drivers.iter().all(|d| d.finish.is_some()) {
                        break;
                    }
                }
            }
            r.players = match mode {
                "solo" => 1,
                "duo" => 2,
                "trio" => 3,
                _ => 4,
            };
            r.seats = [Device::Wasd, Device::Arrows, Device::Pad(0), Device::Pad(1)];
            r.race.players = r.players;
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
    fn grid_models(&self) -> [usize; RACERS] {
        std::array::from_fn(|i| {
            if i < self.players {
                self.models[i]
            } else {
                self.cpu_models[i]
            }
        })
    }
    pub fn show(&mut self) {
        self.dirty = true;
        if self.garage() {
            self.cpu_models = std::array::from_fn(|_| fastrand::usize(..NAMES.len()));
            // A button held to launch Rally must be released before confirming a car.
            for pad in self.devices.pads.iter_mut().flatten() {
                pad.buttons = u32::MAX;
            }
        }
    }
    pub fn focus_lost(&mut self) {
        self.keyboard_input = Default::default();
        self.inputs = Default::default();
        self.pressed = None;
        if self.stage == Stage::Driving {
            self.act(Action::Pause);
        }
    }
    pub fn key(&mut self, key: KeyCode, down: bool) -> bool {
        if self.driving() || self.garage() {
            self.keyboard(key, down);
        }
        if !down {
            return false;
        }
        if self.paused()
            && let Some(direction) = crate::pause::direction(key)
        {
            self.pause_focus = ui::pause_step(self, direction);
            self.dirty = true;
            return false;
        }
        use Action::*;
        let action = match (self.stage, key) {
            (_, KeyM) => Sound,
            (Stage::Finish, Enter | Space | Escape) => Skip,
            (Stage::Garage, Escape) => Home,
            (Stage::Garage, BracketLeft) => Track(TRACKS.len() - 1),
            (Stage::Garage, BracketRight) => Track(1),
            (Stage::Garage, Digit1) => Count(1),
            (Stage::Garage, Digit2) => Count(2),
            (Stage::Garage, Digit3) => Count(3),
            (Stage::Garage, Digit4) => Count(4),
            (Stage::Garage, Tab) => Devices,
            (Stage::Garage, KeyR) => Rivals,
            (Stage::Pause | Stage::Driving, Escape | KeyP) => Pause,
            (Stage::Pause, Enter | Space | NumpadEnter) => self.pause_focus,
            (Stage::Pause | Stage::Results, KeyR) => Start,
            (Stage::Pause, KeyG) | (Stage::Results, Escape) => Garage,
            (Stage::Results, Enter | Space) => NextRace,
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
        self.race = Race::new(self.course, self.players, self.grid_models(), seed);
        self.cameras = std::array::from_fn(|i| views::Camera::at(self.race.drivers[i].pos));
        self.race.difficulty = self.difficulty;
        self.keyboard_input = Default::default();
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
        if self.paused() && self.missing_pad().is_some() && matches!(act, Pause | Start) {
            return false;
        }
        match act {
            Home => {
                self.stage = Stage::Garage;
                self.assign(false);
                return true;
            }
            Skip => {
                self.stage = Stage::Results;
                self.time = finish::READY;
            }
            Count(n) => {
                if n > self.capacity() || n == self.players {
                    return false;
                }
                self.players = n;
                self.assign(false);
            }
            Devices => {
                if self.setups().len() > 1 {
                    self.assign(true);
                }
            }
            Ready(i) => {
                if i >= self.players {
                    return false;
                }
                self.ready[i] = true;
                if self.ready[..self.players].iter().all(|r| *r) {
                    self.start_race(fastrand::u64(..));
                }
            }
            Back(i) => self.ready[i] = false,
            Vehicle(i, change) => {
                if i >= self.players || self.ready[i] {
                    return false;
                }
                self.models[i] = (self.models[i] + change) % NAMES.len();
            }
            Track(change) => self.course = (self.course + change) % TRACKS.len(),
            Rivals => self.difficulty = self.difficulty.next(),
            Sound => self.muted = !self.muted,
            Start | NextRace => {
                if act == NextRace {
                    self.course = self.next_course();
                }
                self.start_race(fastrand::u64(..));
            }
            Pause => {
                self.pause_focus = Pause;
                self.keyboard_input = Default::default();
                self.inputs = Default::default();
                self.stage = if self.stage == Stage::Pause {
                    Stage::Driving
                } else {
                    Stage::Pause
                };
            }
            Garage => {
                self.stage = Stage::Garage;
                self.cpu_models = std::array::from_fn(|_| fastrand::usize(..NAMES.len()));
                self.assign(false);
            }
        }
        if matches!(
            act,
            Count(_) | Vehicle(..) | Track(_) | Rivals | Sound | NextRace
        ) {
            self.save_settings();
        }
        false
    }

    fn step_race(&mut self) {
        let mut inputs = self.inputs;
        // A solo driver can also use a keyboard after starting on a pad or touch.
        if self.players == 1 && self.seats[0] != Device::Wasd {
            for keys in self.keyboard_input {
                inputs[0] = inputs[0].with_keys(keys);
            }
        }
        self.race.step(&inputs);
        for keys in &mut self.keyboard_input {
            keys.jump = false;
        }
        for (camera, driver) in self.cameras.iter_mut().zip(&self.race.drivers) {
            camera.follow(driver);
        }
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
            // Discard excess time after a stall instead of fast-forwarding
            // both the car and its camera by as much as a quarter second.
            self.remainder += dt.min(5. * STEP);
            while self.remainder >= STEP {
                self.step_race();
                for (seat, input) in self.seats.iter().zip(&mut self.inputs) {
                    if !matches!(seat, Device::Pad(_)) {
                        input.jump = false;
                    }
                }
                self.remainder -= STEP;
                if self.race.complete() {
                    self.stage = Stage::Finish;
                    self.keyboard_input = Default::default();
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
            for (i, model) in self.grid_models().into_iter().enumerate() {
                models::vehicle(
                    &mut s,
                    model,
                    i,
                    glam::vec2(ui::car_x(i), 360.),
                    0.56 + 0.23 * (self.time * 1.4 + i as f32).sin(),
                    2.3,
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
            s.scale_table(SCALE, desk::BOARD_HEIGHT / 800.);
            desk::markings(&mut s, &self.race.track);
            models::trackside(&mut s, &self.race);
            for (i, d) in self.race.drivers.iter().enumerate() {
                if ending || d.finish.is_some() {
                    finish::coast(&mut s, &self.race, i, elapsed);
                    continue;
                }
                if let Some(crash) = d.crash {
                    models::wreck(&mut s, d, i, crash);
                    continue;
                }
                models::effect(&mut s, d);
                let pos = d.pos - Vec2::Y * d.height * 0.64;
                if d.power() == Some(race::Power::Turbo) || d.boost > 0. {
                    let f = Vec2::from_angle(d.angle);
                    for v in [-1., 1.] {
                        let tip = pos + f.perp() * v * 9. - f * 17.;
                        let length = 24. + 9. * (self.time * 41.).sin();
                        s.triangle(
                            [tip - f.perp() * 4., tip + f.perp() * 4., tip - f * length]
                                .map(|p| p.extend((d.pos.y - 1600.) * 0.045 + d.height)),
                            [0.31, 1., 0.92, 1.],
                        );
                    }
                }
                models::racing_toy(&mut s, d, i, 1.);
                if i < self.players {
                    let above = pos - glam::vec2(0., 36.);
                    let below = self
                        .race
                        .drivers
                        .iter()
                        .any(|other| other.finish.is_none() && other.pos.distance(above) < 31.);
                    models::pointer(&mut s, pos, i, below);
                    models::bonus(&mut s, d, !below);
                }
            }
            views::draw(&mut s, self, ending);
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
        for action in [Count(2), Vehicle(0, 1), Track(1), Rivals, Sound] {
            r.act(action);
        }
        let saved = Rally::load();
        assert_eq!(saved.players, 2);
        assert_eq!(saved.models, r.models);
        assert_eq!(saved.course, 1);
        assert_eq!(saved.difficulty, Difficulty::Expert);
        assert!(saved.muted);
        for old_setting in ["true", "false"] {
            let data = format!("2 1 {old_setting} Expert true 0 1 2 3");
            let mut restored = Rally::new();
            restored.restore_settings(&data).unwrap();
            assert_eq!((restored.players, restored.course), (2, 1));
            assert_eq!(restored.difficulty, Difficulty::Expert);
            assert!(restored.muted);
        }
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
        r.key(BracketRight, true);
        assert_eq!(r.course, 0);
        r.key(BracketLeft, true);
        for expected in 0..TRACKS.len() {
            click(&mut r, 414., 602.);
            assert_eq!(r.course, expected);
        }
    }

    #[test]
    fn rivals_selector_applies_to_restart_and_four_players() {
        let mut r = Rally::new();
        assert_eq!(r.difficulty, Difficulty::Sport);
        click(&mut r, 969., 169.);
        assert_eq!(r.difficulty, Difficulty::Expert);
        r.key(KeyR, true);
        r.key(Enter, true);
        assert_eq!(r.race.difficulty, Difficulty::Relaxed);
        r.key(KeyP, true);
        r.key(KeyR, true);
        assert_eq!(r.race.difficulty, Difficulty::Relaxed);
        r.key(KeyP, true);
        r.key(KeyG, true);
        r.devices(pads(2, true));
        r.key(Digit4, true);
        click(&mut r, 969., 169.);
        assert_eq!(r.difficulty, Difficulty::Sport);
    }

    fn pads(count: usize, keyboard: bool) -> Devices {
        Devices {
            touch: !keyboard && count == 0,
            stick: Vec2::ZERO,
            keyboard,
            pads: std::array::from_fn(|id| {
                (id < count).then_some(Pad {
                    id,
                    ..Pad::default()
                })
            }),
        }
    }

    #[test]
    fn touch_is_solo_and_only_the_human_car_has_arrows() {
        let mut r = Rally::new();
        r.devices(pads(0, false));
        r.key(Digit2, true);
        assert_eq!(r.players, 1);
        assert!(r.touch_driver());
        r.key(KeyD, true);
        r.key(Enter, true);
        assert!(r.garage());
        assert_eq!(r.models[0], 0);
        click(&mut r, ui::car_x(0) + 65., 425.);
        click(&mut r, ui::car_x(1) + 65., 425.);
        assert_eq!(r.models, [1, 1, 2, 3]);
        click(&mut r, 940., 602.);
        assert!(r.driving());
        let mut touch = pads(0, false);
        touch.stick = Vec2::new(-0.8, 0.45);
        r.devices(touch);
        assert_eq!(r.inputs[0].direction, Some(touch.stick));
        touch.stick = Vec2::new(0.1, 0.1);
        r.devices(touch);
        assert_eq!(r.inputs[0].direction, None);
        for i in 1..RACERS {
            assert_eq!(r.race.drivers[i].model, r.cpu_models[i]);
        }
    }

    #[test]
    fn screen_directions_and_pedals_are_independent_for_four_drivers() {
        let mut r = Rally::new();
        let mut devices = pads(2, true);
        r.devices(devices);
        r.act(Action::Count(4));
        r.act(Action::Start);
        for key in [KeyS, KeyD, ArrowUp, ArrowLeft] {
            r.key(key, true);
        }
        let stick = Vec2::new(-0.23, 0.85);
        devices.pads[0].as_mut().unwrap().stick = stick;
        devices.pads[1].as_mut().unwrap().buttons = 1 << 13;
        r.devices(devices);
        let diagonal = Vec2::ONE.normalize();
        assert_eq!(
            r.inputs.map(Input::heading),
            [Some(diagonal), Some(-diagonal), Some(stick), Some(Vec2::Y)]
        );
        assert!(r.inputs.iter().all(|i| !i.brake && !i.gas));
        for key in [KeyQ, Slash] {
            r.key(key, true);
        }
        devices.pads[0].as_mut().unwrap().buttons = 1 << 6;
        devices.pads[1].as_mut().unwrap().buttons = 1 << 7;
        r.devices(devices);
        assert_eq!(r.inputs.map(|i| i.brake), [true, false, true, false]);
        assert_eq!(r.inputs.map(|i| i.gas), [false, true, false, true]);
        devices.pads[0].as_mut().unwrap().stick = Vec2::splat(0.1);
        r.devices(devices);
        assert!(r.inputs[2].heading().is_none());
    }

    #[test]
    fn independent_jump_taps_survive_until_the_next_step() {
        let mut r = Rally::new();
        r.key(Digit2, true);
        r.key(KeyW, true);
        r.key(ArrowUp, true);
        r.race.time = 0.;
        r.key(Space, true);
        r.key(Space, false);
        r.key(KeyW, true);
        r.tick(0.05, None);
        assert!(r.race.drivers[0].height > 0.);
        assert_eq!(r.race.drivers[1].height, 0.);
        r.key(Enter, true);
        r.key(Enter, false);
        r.tick(0.05, None);
        assert!(r.race.drivers[1].height > 0.);
        assert!(!r.inputs[0].jump && !r.inputs[1].jump);

        let mut r = Rally::new();
        let mut devices = pads(4, false);
        r.devices(devices);
        r.act(Action::Count(4));
        r.act(Action::Start);
        r.race.time = 0.;
        devices.pads[3].as_mut().unwrap().buttons = 1 << 2;
        r.devices(devices);
        r.tick(0.05, None);
        assert!(r.race.drivers[3].height > 0.);
        assert!(r.race.drivers[..3].iter().all(|d| d.height == 0.));
    }

    #[test]
    fn keyboard_ready_lock_back_and_solo_keys() {
        let mut r = Rally::new();
        r.key(Digit3, true);
        assert_eq!(r.players, 1);
        r.key(ArrowRight, true);
        r.key(KeyW, true);
        assert!(r.driving());
        for key in [ArrowUp, KeyW, KeyA] {
            r.key(key, true);
        }
        r.key(ArrowUp, false);
        assert!(r.inputs[0].up && r.inputs[0].left && !r.inputs[1].up);
        r.act(Action::Garage);
        for key in [Digit2, KeyW, KeyD, ArrowLeft] {
            r.key(key, true);
        }
        assert_eq!(r.models[..2], [1, 0]);
        assert!(r.ready[0] && !r.ready[1]);
        for key in [KeyS, KeyD, Enter] {
            r.key(key, true);
        }
        assert_eq!(r.models[..2], [2, 0]);
        assert!(r.garage() && !r.ready[0] && r.ready[1]);
        r.key(Space, true);
        assert!(r.driving());
    }

    #[test]
    fn a_single_keyboard_driver_can_mix_both_key_sets_with_a_pad_connected() {
        for count in [1, 2] {
            let mut r = Rally::new();
            let mut d = pads(1, true);
            r.devices(d);
            r.act(Action::Count(count));
            r.key(ArrowRight, true);
            assert_eq!(r.seats[0], Device::Wasd);
            assert_eq!(r.models[0], 1);
            r.key(KeyA, true);
            assert_eq!(r.models[0], 0);
            r.key(Enter, true);
            if count == 2 {
                d.pads[0].as_mut().unwrap().buttons = 1;
                r.devices(d);
            }
            assert!(r.driving());
            for (a, b) in [
                (KeyW, ArrowUp),
                (KeyS, ArrowDown),
                (KeyA, ArrowLeft),
                (KeyD, ArrowRight),
            ] {
                for (first, second) in [(a, b), (b, a)] {
                    r.key(first, true);
                    r.key(second, true);
                    r.key(first, false);
                    r.devices(d);
                    let input = r.inputs[0];
                    assert_eq!(
                        [input.up, input.down, input.left, input.right],
                        [a == KeyW, a == KeyS, a == KeyA, a == KeyD]
                    );
                    r.key(second, false);
                    let input = r.inputs[0];
                    assert!(!input.up && !input.down && !input.left && !input.right);
                }
            }
        }
    }

    #[test]
    fn pause_cycles_visible_actions_and_accepts_an_unassigned_controller() {
        use Action::*;
        let mut r = Rally::new();
        r.key(Enter, true);
        r.key(Escape, true);
        for (key, expected) in [
            (KeyS, Start),
            (ArrowRight, Garage),
            (KeyD, Sound),
            (ArrowDown, Home),
            (KeyS, Pause),
            (KeyA, Home),
            (ArrowUp, Sound),
            (KeyW, Garage),
            (ArrowLeft, Start),
        ] {
            r.key(key, true);
            assert_eq!(r.pause_focus, expected);
        }
        let mut d = pads(1, true);
        r.devices(d);
        d.pads[0].as_mut().unwrap().buttons = 1 << 13;
        r.devices(d);
        r.devices(d);
        assert_eq!(r.pause_focus, Garage);
        d.pads[0].as_mut().unwrap().buttons = 1;
        r.devices(d);
        assert!(r.garage());
        r.act(Start);
        r.devices(pads(0, true));
        assert!(r.paused());
        r.key(ArrowDown, true);
        assert_eq!(r.pause_focus, Garage);
        r.key(ArrowUp, true);
        assert_eq!(r.pause_focus, Home);
        assert!(r.key(Space, true));
    }

    #[test]
    fn simultaneous_joysticks_and_mixed_seats_are_independent() {
        for n in 1..=4 {
            let mut r = Rally::new();
            let mut d = pads(n, false);
            r.devices(d);
            assert_eq!(r.capacity(), n);
            r.act(Action::Count(n));
            for i in 0..n {
                assert_eq!(r.seats[i], Device::Pad(i));
            }
            r.key(KeyD, true);
            d.pads[n - 1].as_mut().unwrap().buttons = 1 << 15;
            r.devices(d);
            assert_eq!(r.models[n - 1], n % 4);
            for pad in d.pads.iter_mut().flatten() {
                pad.buttons = 1;
            }
            r.devices(d);
            assert!(r.driving());
            for pad in d.pads.iter_mut().flatten() {
                pad.buttons = if pad.id % 2 == 0 {
                    1 << 14 | 1 << 7
                } else {
                    1 << 15 | 1 << 6
                };
            }
            r.devices(d);
            for i in 0..n {
                assert_eq!(r.inputs[i].gas && r.inputs[i].left, i % 2 == 0);
                assert_eq!(r.inputs[i].brake && r.inputs[i].right, i % 2 == 1);
            }
        }
        let mut r = Rally::new();
        let mut d = pads(2, true);
        r.devices(d);
        r.key(Digit4, true);
        assert_eq!(
            r.seats,
            [Device::Wasd, Device::Arrows, Device::Pad(0), Device::Pad(1)]
        );
        r.key(KeyW, true);
        r.key(ArrowUp, true);
        d.pads[1].as_mut().unwrap().buttons = 1;
        r.devices(d);
        assert_eq!(r.ready, [true, true, false, true]);
        d.pads[1].as_mut().unwrap().buttons = 2;
        r.devices(d);
        assert!(!r.ready[3]);
        d.pads[0] = None;
        r.devices(d);
        assert_eq!(r.players, 3);
        assert_eq!(r.seats[2], Device::Pad(1));
        assert_eq!(r.ready, [false; 4]);
    }

    #[test]
    fn switch_devices_and_reconnect_preserve_driver_ownership() {
        let mut r = Rally::new();
        let mut d = pads(1, true);
        r.devices(d);
        r.key(Digit2, true);
        assert_eq!(r.seats[..2], [Device::Wasd, Device::Pad(0)]);
        r.key(Tab, true);
        assert_eq!(r.seats[..2], [Device::Wasd, Device::Arrows]);
        r.key(Tab, true);
        r.show();
        d.pads[0].as_mut().unwrap().buttons = 1;
        r.devices(d);
        assert!(!r.ready[1]);
        r.devices(pads(1, true));
        r.key(KeyW, true);
        r.devices(d);
        assert!(r.driving());
        r.devices(pads(0, true));
        assert!(r.paused());
        r.key(Enter, true);
        assert!(r.paused());
        r.devices(pads(1, true));
        r.key(Enter, true);
        assert!(r.driving());
        assert_eq!(r.seats[..2], [Device::Wasd, Device::Pad(0)]);
    }

    #[test]
    fn local_player_counts_and_bindings() {
        for n in 1..=2 {
            let mut r = Rally::new();
            click(&mut r, 502. + 65. * (n - 1) as f32, 169.);
            click(&mut r, ui::car_x(0) + 65., 425.);
            assert_eq!(r.models[0], 0);
            r.key(KeyD, true);
            click(&mut r, 414., 602.);
            r.key(KeyW, true);
            if n == 2 {
                assert_eq!(r.stage, Stage::Garage);
                r.key(ArrowUp, true);
            }
            assert_eq!(r.stage, Stage::Driving);
            assert_eq!(r.race.players, n);
            assert_eq!(r.race.drivers[0].model, 1);
            assert_eq!(r.course, 1);
            for (i, keys) in [[KeyW, KeyA], [ArrowUp, ArrowLeft]]
                .iter()
                .enumerate()
                .take(n)
            {
                r.key(keys[0], true);
                r.key(keys[1], true);
                assert!(r.inputs[i].up && r.inputs[i].left);
                r.key(keys[1], false);
                assert!(!r.inputs[i].left);
            }
            for i in 0..n {
                r.key([KeyW, ArrowUp][i], false);
                r.key([KeyE, Slash][i], true);
            }
            // Allow even the slowest starter in the back row to cross the line.
            for _ in 0..300 {
                r.tick(1. / 60., None);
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
        rally.key(KeyW, true);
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
        for key in [BracketLeft, Digit2, KeyD, KeyR, KeyW, Enter] {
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
