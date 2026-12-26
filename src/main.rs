#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "trailers")),
    windows_subsystem = "windows"
)]

mod about;
mod audio;
mod brand;
mod cabinets;
mod canvas;
mod climb;
#[cfg(not(target_arch = "wasm32"))]
mod controller;
mod crossing;
mod demo;
mod fps;
mod golf;
mod impact;
mod launcher;
mod leaderboard;
mod model;
mod music;
mod neon;
mod pause;
mod pinball;
mod prism;
mod prompts;
mod reef;
mod render;
mod shooter;
mod solitaire;
mod stage_ui;
mod storage;
#[cfg(all(feature = "trailers", any(windows, target_os = "linux")))]
mod trailers;
mod transition;
#[cfg(any(target_os = "windows", target_os = "linux"))]
mod vr;

#[cfg(not(target_arch = "wasm32"))]
use futures_lite::future::block_on;
use glam::{Vec2, vec2};
use render::Gpu;
use solitaire::play::Play;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
use std::{sync::Arc, time::Duration};
use transition::Transition;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;
use winit::{
    application::ApplicationHandler,
    event::{MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, KeyCode, PhysicalKey},
    window::{CursorIcon, Window, WindowId},
};

#[derive(Default, Clone, Copy, PartialEq)]
enum Screen {
    #[default]
    Launcher,
    Solitaire,
    Shooter,
    Climb,
    Crossing,
    Pinball,
    Prism,
    Golf,
    Reef,
    Cabinet(cabinets::Kind),
}

struct Arcade {
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    vr: Option<vr::Vr>,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    vr_detection: vr::Detection,
    vr_change: bool,
    vr_pressed: bool,
    window: Arc<Window>,
    gpu: Gpu,
    fps: Option<fps::Counter>,
    surface: wgpu::Surface<'static>,
    screen: Screen,
    transition: Option<Transition>,
    last_scene: Option<render::Scene>,
    cards: Option<Play>,
    patrol: shooter::Patrol,
    climb: climb::Climb,
    crossing: crossing::Crossing,
    golf: golf::Golf,
    reef: reef::Reef,
    pinball: pinball::Pinball,
    prism: prism::Prism,
    cabinets: [cabinets::Cabinet; cabinets::Kind::ALL.len()],
    about: about::About,
    attract: demo::Attract,
    choice: usize,
    pause_quit: bool,
    clicked: Option<usize>,
    fullscreen_pressed: bool,
    fullscreen: Option<bool>,
    mouse: Vec2,
    #[cfg(target_arch = "wasm32")]
    touch_id: Option<u64>,
    #[cfg(target_arch = "wasm32")]
    control_mode: &'static str,
    #[cfg(not(target_arch = "wasm32"))]
    controller: controller::Controller,
    dirty: bool,
    time: f32,
    last: Instant,
    audio: Option<audio::Audio>,
    focus: bool,
    music: music::Settings,
    music_dirty: bool,
    music_click: Option<music::Change>,
    title: &'static str,
    title_timer: f32,
}
impl Arcade {
    async fn start(window: Arc<Window>, screen: Screen) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let instance = wgpu::Instance::default();
        #[cfg(target_arch = "wasm32")]
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::GL,
            ..Default::default()
        });
        let surface = instance.create_surface(window.clone()).unwrap();
        let size = window.inner_size();
        let gpu = Gpu::new(
            &instance,
            Some(&surface),
            size.width.max(1),
            size.height.max(1),
        )
        .await;
        let mut app = Self::assemble(window, screen, gpu, surface);
        app.configure();
        app
    }
    fn assemble(
        window: Arc<Window>,
        screen: Screen,
        gpu: Gpu,
        surface: wgpu::Surface<'static>,
    ) -> Self {
        let mut app = Self {
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            vr: None,
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            vr_detection: vr::Detection::default(),
            vr_change: false,
            vr_pressed: false,
            window,
            gpu,
            fps: None,
            surface,
            screen: Screen::Launcher,
            transition: None,
            last_scene: None,
            cards: None,
            patrol: shooter::Patrol::load(),
            climb: climb::Climb::load(),
            crossing: crossing::Crossing::load(),
            golf: golf::Golf::new(),
            reef: reef::Reef::load(),
            pinball: pinball::Pinball::load(),
            prism: prism::Prism::load(),
            cabinets: cabinets::Kind::ALL.map(cabinets::Cabinet::load),
            about: Default::default(),
            attract: Default::default(),
            choice: 0,
            pause_quit: false,
            clicked: None,
            fullscreen_pressed: false,
            fullscreen: None,
            mouse: Vec2::splat(-500.),
            #[cfg(target_arch = "wasm32")]
            touch_id: None,
            #[cfg(target_arch = "wasm32")]
            control_mode: "",
            #[cfg(not(target_arch = "wasm32"))]
            controller: controller::Controller::new(),
            dirty: true,
            time: 0.,
            last: Instant::now(),
            audio: if cfg!(target_arch = "wasm32") {
                None
            } else {
                audio::Audio::open()
            },
            focus: true,
            music: music::Settings::load(),
            music_dirty: false,
            music_click: None,
            title: "Tiny Arcade",
            title_timer: 0.,
        };
        app.activate(screen);
        app
    }

    fn in_vr(&self) -> bool {
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        {
            self.vr.is_some()
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            false
        }
    }
    fn vr_button_state(&self) -> Option<bool> {
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        if self.in_vr() || self.vr_detection.available {
            return Some(self.in_vr());
        }
        None
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    fn update_vr(&mut self, now: Instant) {
        if !self.in_vr()
            && (!self.vr_detection.ready()
                || (!self.vr_change
                    && self.screen == Screen::Launcher
                    && self.focus
                    && !self.attract.active()))
        {
            self.dirty |= self.vr_detection.poll(now);
        }
        if !self.vr_change || !self.vr_detection.ready() {
            return;
        }
        self.vr_change = false;
        if self.vr.take().is_some() {
            // The mirror device can keep presenting after the XR session closes.
            if let Some(audio) = &self.audio {
                audio.music.stereo();
            }
            self.vr_detection = vr::Detection::default();
        } else {
            if self.screen != Screen::Launcher || !self.vr_detection.available {
                return;
            }
            match vr::start(self.window.clone()) {
                Ok((gpu, surface, vr)) => {
                    // Release the old window swapchain before configuring the mirror.
                    self.gpu.device.poll(wgpu::Maintain::Wait);
                    self.surface = surface;
                    self.gpu = gpu;
                    self.vr = Some(vr);
                }
                Err(e) => {
                    eprintln!("Could not enter VR: {e}");
                    self.vr_detection.available = false;
                    self.window.set_title("Tiny Arcade — VR unavailable");
                    self.title_timer = 4.;
                    self.dirty = true;
                    return;
                }
            }
        }
        self.configure();
        self.activate(self.screen);
        self.last = Instant::now();
    }

    fn configure(&mut self) {
        let size = self.window.inner_size();
        self.gpu.configure(
            &self.surface,
            size.width.max(1),
            size.height.max(1),
            self.in_vr(),
        );
    }
    fn paused(&self) -> bool {
        match self.screen {
            Screen::Solitaire => self.cards.as_ref().is_some_and(|g| g.paused()),
            Screen::Climb => self.climb.paused(),
            Screen::Crossing => self.crossing.paused(),
            Screen::Shooter => self.patrol.paused(),
            Screen::Golf => self.golf.paused(),
            Screen::Reef => self.reef.paused(),
            Screen::Pinball => self.pinball.paused,
            Screen::Prism => self.prism.paused(),
            Screen::Cabinet(k) => self.cabinets[k as usize].paused(),
            _ => false,
        }
    }

    fn sync_music(&self) {
        if let Some(audio) = &self.audio {
            if let Some(t) = &self.transition
                && self.screen != t.destination
                && let Some((theme, level)) = t.outgoing
            {
                let gain = if self.focus { t.volume() } else { 0. };
                audio.music.set(theme, (level as f32 * gain).round() as u8);
                return;
            }
            let quiet = self.paused();
            let mut level = self.music.volume();
            let finishing = self.screen == Screen::Solitaire
                && self.cards.as_ref().is_some_and(|cards| cards.auto);
            if !self.focus || finishing {
                level = 0;
            } else if quiet {
                level /= 3;
            }
            use music::Theme;
            let theme = match self.screen {
                Screen::Launcher => Theme::Launcher,
                Screen::Solitaire => Theme::Solitaire,
                Screen::Shooter => self.patrol.music(),
                Screen::Climb => Theme::Acorn,
                Screen::Crossing => Theme::Puddle,
                Screen::Golf | Screen::Reef => Theme::Bossa,
                Screen::Pinball => self.pinball.music(),
                Screen::Prism => self.prism.music(),
                Screen::Cabinet(k) => self.cabinets[k as usize].music(),
            };
            audio.music.set(theme, level);
        }
    }
    fn adjust_music(&mut self, change: music::Change) {
        self.music.adjust(change);
        self.music_dirty = true;
        self.sync_music();
        self.dirty = true;
        if self.screen != Screen::Launcher {
            self.window
                .set_title(&format!("{}  ·  Music {}", self.title, self.music.label()));
            self.title_timer = 1.8;
        }
    }
    fn switch(&mut self, screen: Screen) {
        if self.transition.is_none() && self.screen != screen {
            let mut transition = Transition::new(screen);
            transition.outgoing = self.audio.as_ref().map(|a| a.music.selection());
            self.transition = Some(transition);
            self.window.request_redraw();
        }
    }
    fn activate(&mut self, screen: Screen) {
        self.last_scene = None;
        self.attract.reset();
        self.pause_quit = false;
        self.vr_pressed = false;
        self.clicked = None;
        self.dirty = true;
        self.screen = screen;
        self.music_click = None;
        self.title_timer = 0.;
        self.title = match screen {
            Screen::Launcher => "Tiny Arcade",
            Screen::Cabinet(k) => {
                self.cabinets[k as usize].show(self.mouse);
                k.title()
            }
            Screen::Solitaire => {
                let cards = self.cards.get_or_insert_with(solitaire::load);
                cards.credit.enter();
                cards.dirty = true;
                cards.pointer(self.mouse);
                "Tiny Arcade Solitaire"
            }
            Screen::Golf => {
                self.golf.show(self.mouse);
                "Mini-Golf"
            }
            Screen::Reef => {
                self.reef.show(self.mouse);
                "Reef Sweep"
            }
            Screen::Pinball => {
                self.pinball.show(self.mouse);
                "Pinball"
            }
            Screen::Prism => {
                self.prism.show(self.mouse);
                "Prism Break"
            }
            Screen::Crossing => {
                self.crossing.show(self.mouse);
                "Puddle Dash"
            }
            Screen::Climb => {
                self.climb.show(self.mouse);
                "Acorn Ascent"
            }
            Screen::Shooter => {
                self.patrol.show(self.mouse);
                "Nova Patrol"
            }
        };
        self.window.set_title(self.title);
        self.sync_music();
        self.window.request_redraw();
    }
    const GAMES: [Screen; 12] = [
        Screen::Solitaire,
        Screen::Shooter,
        Screen::Climb,
        Screen::Crossing,
        Screen::Cabinet(cabinets::Kind::Volt),
        Screen::Prism,
        Screen::Cabinet(cabinets::Kind::Quarry),
        Screen::Cabinet(cabinets::Kind::Ferry),
        Screen::Cabinet(cabinets::Kind::Coil),
        Screen::Reef,
        Screen::Golf,
        Screen::Pinball,
    ];
    // Consume the waking input so a tap on the demo cannot launch a game.
    fn wake_launcher(&mut self) -> bool {
        if !self.attract.reset() {
            return false;
        }
        self.dirty = true;
        self.window.request_redraw();
        true
    }

    fn launch(&mut self) {
        self.switch(Self::GAMES[self.choice]);
    }
    fn move_pointer(&mut self, position: winit::dpi::PhysicalPosition<f64>) {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        let pos = vec2(
            position.x as f32 / size.width as f32,
            position.y as f32 / size.height as f32,
        );
        self.pointer(vec2(600., 400.) + (pos - 0.5) * render::extent(size.width, size.height));
    }
    fn pointer(&mut self, p: Vec2) {
        self.mouse = p;
        if self.about.open {
            return;
        }
        match self.screen {
            Screen::Launcher => {
                if let Some(i) = launcher::choice(p) {
                    self.choice = i;
                }
            }
            Screen::Solitaire => self.cards.as_mut().unwrap().pointer(p),
            Screen::Shooter => self.patrol.pointer(p),
            Screen::Climb => self.climb.pointer(p),
            Screen::Crossing => self.crossing.pointer(p),
            Screen::Golf => self.golf.pointer(p),
            Screen::Reef => self.reef.pointer(p),
            Screen::Pinball => self.pinball.mouse = p,
            Screen::Prism => self.prism.pointer(p),
            Screen::Cabinet(k) => self.cabinets[k as usize].pointer(p),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn fullscreen_state(&self) -> Option<bool> {
        Some(self.window.fullscreen().is_some())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn toggle_fullscreen(&self) {
        let mode = self
            .window
            .fullscreen()
            .is_none()
            .then_some(winit::window::Fullscreen::Borderless(None));
        self.window.set_fullscreen(mode);
    }

    #[cfg(target_arch = "wasm32")]
    fn fullscreen_state(&self) -> Option<bool> {
        let document = web_sys::window()?.document()?;
        document
            .fullscreen_enabled()
            .then(|| document.fullscreen_element().is_some())
    }

    #[cfg(target_arch = "wasm32")]
    fn toggle_fullscreen(&self) {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else {
            return;
        };
        if document.fullscreen_element().is_some() {
            document.exit_fullscreen();
        } else if let Some(root) = document.document_element() {
            // Keep the touch controls and settings dialog alongside the canvas.
            let _ = root.request_fullscreen();
        }
    }

    fn mouse(&mut self, down: bool, right: bool) {
        if self.transition.is_some() {
            return;
        }
        self.pause_quit = false;
        match self.screen {
            Screen::Launcher if !right => {
                if self.about.mouse(down, self.mouse, &self.gpu.fonts) {
                    self.dirty = true;
                    self.clicked = None;
                    self.music_click = None;
                    return;
                }
                if self.about.open {
                    return;
                }
                let vr = self.vr_button_state().is_some() && launcher::vr_button(self.mouse);
                if down {
                    self.vr_pressed = vr;
                } else if std::mem::take(&mut self.vr_pressed) && vr {
                    self.vr_change = true;
                    return;
                }
                let fullscreen =
                    self.fullscreen.is_some() && launcher::fullscreen_button(self.mouse);
                if down {
                    self.fullscreen_pressed = fullscreen;
                } else if std::mem::take(&mut self.fullscreen_pressed) && fullscreen {
                    self.toggle_fullscreen();
                    return;
                }
                let music = launcher::music_button(self.mouse);
                if down {
                    self.music_click = music;
                } else if let Some(change) = self.music_click.take()
                    && music == Some(change)
                {
                    self.adjust_music(change);
                }
                if let Some(i) = launcher::tile_click(&mut self.clicked, self.mouse, down) {
                    self.choice = i;
                    self.launch();
                }
            }
            Screen::Solitaire => {
                let game = self.cards.as_mut().unwrap();
                if down {
                    game.down(right)
                } else {
                    game.up()
                }
                if std::mem::take(&mut game.return_to_arcade) {
                    self.switch(Screen::Launcher);
                }
            }
            Screen::Cabinet(k) if !right && down && self.cabinets[k as usize].click() => {
                self.switch(Screen::Launcher)
            }
            Screen::Golf if !right && self.golf.click(down) => self.switch(Screen::Launcher),
            Screen::Reef if down && self.reef.click(right) => self.switch(Screen::Launcher),
            Screen::Pinball if self.pinball.click(right, down) => self.switch(Screen::Launcher),
            Screen::Prism if !right && down && self.prism.click() => self.switch(Screen::Launcher),
            Screen::Crossing if !right && down && self.crossing.click() => {
                self.switch(Screen::Launcher)
            }
            Screen::Climb if !right && down && self.climb.click() => self.switch(Screen::Launcher),
            Screen::Shooter if !right => {
                if self.patrol.mouse(down) {
                    self.switch(Screen::Launcher);
                }
            }
            _ => {}
        }
    }
    fn key(&mut self, mut code: KeyCode, mut logical: Key, down: bool) {
        if self.transition.is_some() {
            return;
        }
        use KeyCode::*;
        #[cfg(not(target_arch = "wasm32"))]
        if code == F11 {
            if down {
                self.toggle_fullscreen();
            }
            return;
        }
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        if code == F8
            && down
            && let Some(vr) = &mut self.vr
        {
            vr.recenter();
            return;
        }
        if code == F3 {
            if down {
                self.fps = self.fps.is_none().then(fps::Counter::default);
            }
            return;
        }
        if down {
            let change = match code {
                Digit0 | Numpad0 => Some(music::Change::Toggle),
                Minus | NumpadSubtract => Some(music::Change::Lower),
                Equal | NumpadAdd => Some(music::Change::Raise),
                _ => None,
            };
            if let Some(change) = change {
                self.adjust_music(change);
                return;
            }
        }
        if down && matches!(self.layout(), "paused" | "board-paused") {
            if pause::direction(code).is_some() {
                self.pause_quit = !self.pause_quit;
                self.window.request_redraw();
                return;
            }
            if matches!(code, Enter | Space | NumpadEnter | KeyP) {
                if code != KeyP && self.pause_quit {
                    self.quit_paused_game();
                    return;
                }
                code = Enter;
                logical = Key::Named(winit::keyboard::NamedKey::Enter);
            }
        }
        if down {
            self.pause_quit = false;
        }
        match self.screen {
            Screen::Launcher if down && self.about.open => {
                self.about.key(code, &self.gpu.fonts);
                self.dirty = true;
            }
            Screen::Launcher if down => match code {
                // Controller X sends a menu action without a logical keyboard key.
                ContextMenu if matches!(logical, Key::Unidentified(_)) => {
                    self.about.apply(about::Action::Open, &self.gpu.fonts);
                    self.clicked = None;
                    self.music_click = None;
                    self.dirty = true;
                }
                ArrowUp | ArrowDown => {
                    self.choice = launcher::other_row(self.choice);
                }
                ArrowRight | ArrowLeft => {
                    let count = Self::GAMES.len();
                    self.choice =
                        (self.choice + if code == ArrowLeft { count - 1 } else { 1 }) % count;
                }
                Enter | Space => self.launch(),
                _ => {}
            },
            Screen::Solitaire if down => {
                let cards = self.cards.as_mut().unwrap();
                if code == F1 {
                    cards.command(solitaire::play::Button::Arcade);
                    if std::mem::take(&mut cards.return_to_arcade) {
                        self.switch(Screen::Launcher);
                    }
                } else {
                    solitaire::key(cards, logical)
                }
            }
            Screen::Cabinet(k) if self.cabinets[k as usize].key(code, &logical, down) => {
                self.switch(Screen::Launcher)
            }
            Screen::Golf if self.golf.key(code, down) => self.switch(Screen::Launcher),
            Screen::Reef if self.reef.scores_visible() => {
                if down {
                    self.reef.scores().key(code, &logical);
                }
            }
            Screen::Reef if down && self.reef.key(code) => self.switch(Screen::Launcher),
            Screen::Pinball if self.pinball.board.visible() => {
                if down {
                    self.pinball.board.key(code, &logical);
                }
            }
            Screen::Pinball if self.pinball.key(code, down) => self.switch(Screen::Launcher),
            Screen::Prism if self.prism.board.visible() => {
                if down {
                    self.prism.board.key(code, &logical);
                }
            }
            Screen::Prism if self.prism.key(code, down) => self.switch(Screen::Launcher),
            Screen::Crossing if self.crossing.board.visible() => {
                if down {
                    self.crossing.board.key(code, &logical);
                }
            }
            Screen::Crossing if self.crossing.key(code, down) => self.switch(Screen::Launcher),
            Screen::Climb if self.climb.board.visible() => {
                if down {
                    self.climb.board.key(code, &logical);
                }
            }
            Screen::Climb if self.climb.key(code, down) => self.switch(Screen::Launcher),
            Screen::Shooter if self.patrol.board.visible() => {
                if down {
                    self.patrol.board.key(code, &logical);
                }
            }
            Screen::Shooter if self.patrol.key(code, down) => self.switch(Screen::Launcher),
            _ => {}
        }
    }
    // Native controllers and the browser overlay follow the same screen transitions.
    fn layout(&self) -> &'static str {
        use cabinets::Kind;
        match self.screen {
            Screen::Launcher if self.attract.active() => "demo",
            Screen::Launcher if self.about.open => "about",
            Screen::Launcher => "launcher",

            Screen::Shooter if self.patrol.board.visible() => "scores",
            Screen::Climb if self.climb.board.visible() => "scores",
            Screen::Crossing if self.crossing.board.visible() => "scores",
            Screen::Reef if self.reef.scores_visible() => "scores",
            Screen::Pinball if self.pinball.board.visible() => "scores",
            Screen::Prism if self.prism.board.visible() => "scores",
            Screen::Cabinet(k) if self.cabinets[k as usize].scores_visible() => "scores",
            Screen::Solitaire | Screen::Reef if self.paused() => "board-paused",
            _ if self.paused() => "paused",
            Screen::Solitaire => "cards",
            Screen::Golf => self.golf.layout(),
            Screen::Reef => "reef",
            Screen::Shooter => "shooter",
            Screen::Climb => "climb",
            Screen::Crossing => "crossing",
            Screen::Pinball if self.pinball.menu => "tables",
            Screen::Pinball => "pinball",
            Screen::Prism => "prism",
            Screen::Cabinet(Kind::Volt) => "volt",
            Screen::Cabinet(Kind::Quarry | Kind::Ferry) => "flight",
            Screen::Cabinet(Kind::Coil) => "coil",
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn sync_controls(&mut self) {
        let mode = self.layout();
        if mode != self.control_mode {
            self.control_mode = mode;
            let doc = web_sys::window().unwrap().document().unwrap();
            doc.get_element_by_id("arcade")
                .unwrap()
                .set_attribute("data-controls", mode)
                .unwrap();
        }
    }

    fn redraw(&mut self) {
        #[cfg(target_arch = "wasm32")]
        self.sync_controls();
        let size = self.window.inner_size();
        let (w, h) = (size.width, size.height);
        if w == 0 || h == 0 {
            return;
        }
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.configure();
                self.window.request_redraw();
                return;
            }
            Err(e) => {
                eprintln!("Could not present frame: {e}");
                return;
            }
        };
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        let (w, h) = if self.in_vr() {
            (vr::BOARD[0], vr::BOARD[1])
        } else {
            (w, h)
        };
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        self.refresh_vr_scores();
        // Quit actions may reset a run immediately. Keep its last visible
        // geometry and textures until the fade to black completes.
        if self.transition.is_none() || self.last_scene.is_none() {
            self.last_scene = Some(self.build_scene(w, h));
        }
        let effect = self
            .transition
            .as_ref()
            .map_or([0.; 2], |t| t.effect(self.in_vr()));
        let scene = self.last_scene.as_mut().unwrap();
        scene.layers.transition = effect;
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        if let Some(vr) = &mut self.vr {
            match vr.draw(
                &self.gpu,
                scene,
                &frame.texture,
                self.screen,
                self.audio.as_ref(),
                self.mouse,
            ) {
                Ok(active) => self.vr_change |= !active,
                Err(e) => {
                    eprintln!("OpenXR frame failed: {e}");
                    self.vr_change = true;
                }
            }
            self.window.pre_present_notify();
            frame.present();
            return;
        }
        self.gpu
            .render(scene, &frame.texture.create_view(&Default::default()));
        self.window.pre_present_notify();
        frame.present();
    }
    fn build_scene(&mut self, w: u32, h: u32) -> render::Scene {
        let (mut scene, interactive) = match self.screen {
            Screen::Launcher if self.attract.active() => {
                (self.attract.render(&mut self.gpu, w, h), false)
            }
            Screen::Launcher if self.about.open => {
                if std::mem::take(&mut self.dirty) {
                    self.gpu
                        .overlay(&self.about.draw(&self.gpu.fonts, self.gpu.prompts));
                }
                (
                    render::Scene::about(w, h),
                    self.about.target(self.mouse).is_some(),
                )
            }
            Screen::Launcher => {
                // Escape or the window manager can also leave fullscreen.
                let fullscreen = self.fullscreen_state();
                if std::mem::take(&mut self.dirty) || self.fullscreen != fullscreen {
                    self.fullscreen = fullscreen;
                    launcher::draw(&self.gpu, self.music, fullscreen, self.vr_button_state());
                }
                (
                    launcher::scene(w, h, self.time, self.choice),
                    launcher::choice(self.mouse).is_some()
                        || launcher::music_button(self.mouse).is_some()
                        || (self.vr_button_state().is_some() && launcher::vr_button(self.mouse))
                        || (fullscreen.is_some() && launcher::fullscreen_button(self.mouse))
                        || self.about.target(self.mouse).is_some(),
                )
            }
            Screen::Solitaire => {
                let game = self.cards.as_mut().unwrap();
                if std::mem::take(&mut game.dirty) {
                    self.gpu.ui(
                        &solitaire::ui::draw(game, &self.gpu.fonts, self.gpu.prompts),
                        game.look.theme,
                    );
                }
                (game.scene(w, h), game.interactive())
            }
            Screen::Cabinet(k) => {
                let c = &mut self.cabinets[k as usize];
                (c.render(&self.gpu, w, h), c.interactive())
            }
            Screen::Golf => (
                self.golf.render(&self.gpu, w, h, self.in_vr()),
                self.golf.interactive(),
            ),
            Screen::Reef => (self.reef.render(&self.gpu, w, h), self.reef.interactive()),
            Screen::Pinball => (
                self.pinball.render(&self.gpu, w, h),
                self.pinball.interactive(),
            ),
            Screen::Prism => (self.prism.render(&self.gpu, w, h), self.prism.interactive()),
            Screen::Crossing => (
                self.crossing.render(&self.gpu, w, h),
                self.crossing.interactive(),
            ),
            Screen::Climb => (self.climb.render(&self.gpu, w, h), self.climb.interactive()),
            Screen::Shooter => (
                self.patrol.render(&self.gpu, w, h),
                self.patrol.interactive(),
            ),
        };
        self.draw_pause_focus(&mut scene);
        #[cfg(not(target_arch = "wasm32"))]
        if !self.in_vr()
            && self.controller.cursor
            && (self.screen == Screen::Solitaire || self.layout() == "launcher")
        {
            for axis in [Vec2::X, Vec2::Y] {
                let (a, b) = (self.mouse - axis * 10., self.mouse + axis * 10.);
                scene.beam(a, b, 6., 1000., 0x101f37);
                scene.beam(a, b, 2., 1001., 0xffda80);
            }
        }
        self.window.set_cursor(if interactive {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        });
        if let Some(counter) = &mut self.fps {
            if counter.frame(Instant::now()) {
                self.gpu.fps(&counter.draw(&self.gpu.fonts));
            }
            scene.fps();
        }
        scene
    }
    fn tick(&mut self, dt: f32) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        self.poll_controller(dt);
        #[cfg(not(target_arch = "wasm32"))]
        let prompts = prompts::Prompts::detect(
            self.controller.connected || self.in_vr(),
            cfg!(any(target_os = "android", target_os = "ios")),
        );
        #[cfg(target_arch = "wasm32")]
        let prompts = prompts::WEB.get();
        if prompts != self.gpu.prompts {
            self.gpu.prompts = prompts;
            self.dirty = true;
            if let Some(cards) = &mut self.cards {
                cards.dirty = true;
            }
            self.window.request_redraw();
        }
        if let Some(t) = &mut self.transition {
            if t.advance(dt.min(0.08)) {
                let destination = t.destination;
                self.activate(destination);
            } else if t.finished() {
                self.transition = None;
            }
            self.sync_music();
            self.window.request_redraw();
            return 12;
        }
        if self.title_timer > 0. {
            self.title_timer -= dt;
            if self.title_timer <= 0. {
                self.window.set_title(self.title);
            }
        }
        self.sync_music();
        let (active, delay) = match self.screen {
            Screen::Launcher => {
                self.time += dt;
                if !self.about.open
                    && self.clicked.is_none()
                    && self.music_click.is_none()
                    && !self.fullscreen_pressed
                    && !self.vr_pressed
                {
                    self.attract.tick(dt);
                }
                (true, if self.attract.active() { 12 } else { 32 })
            }
            Screen::Solitaire => {
                let game = self.cards.as_mut().unwrap();
                let active = game.tick(dt);
                for sound in game.sounds.drain(..) {
                    if !game.muted
                        && let Some(audio) = &self.audio
                    {
                        audio.play(sound);
                    }
                }
                (
                    active,
                    if active {
                        12
                    } else if game.animating_table() {
                        30
                    } else {
                        150
                    },
                )
            }
            Screen::Cabinet(k) => (self.cabinets[k as usize].tick(dt, self.audio.as_ref()), 12),
            Screen::Golf => (self.golf.tick(dt, self.audio.as_ref()), 12),
            Screen::Reef => (self.reef.tick(dt, self.audio.as_ref()), 32),
            Screen::Pinball => (self.pinball.tick(dt, self.audio.as_ref()), 8),
            Screen::Prism => (self.prism.tick(dt, self.audio.as_ref()), 8),
            Screen::Crossing => (self.crossing.tick(dt, self.audio.as_ref()), 12),
            Screen::Climb => (self.climb.tick(dt, self.audio.as_ref()), 12),
            Screen::Shooter => (self.patrol.tick(dt, self.audio.as_ref()), 12),
        };
        if active {
            self.window.request_redraw();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.controller.connected {
            return delay.min(12);
        }
        delay
    }
}

#[cfg(not(target_arch = "wasm32"))]
type Ready = ();
#[cfg(target_arch = "wasm32")]
type Ready = Box<Arcade>;

#[derive(Default)]
struct App {
    #[cfg(target_arch = "wasm32")]
    proxy: Option<winit::event_loop::EventLoopProxy<Ready>>,
    arcade: Option<Arcade>,
    smoke: Option<Instant>,
    screen: Screen,
}

impl ApplicationHandler<Ready> for App {
    #[cfg(not(target_arch = "wasm32"))]
    fn resumed(&mut self, el: &ActiveEventLoop) {
        use winit::dpi::LogicalSize;
        if self.arcade.is_none() {
            let icon = launcher::icon(1);
            let icon = winit::window::Icon::from_rgba(icon.take(), 128, 128).unwrap();
            let attrs = Window::default_attributes()
                .with_window_icon(Some(icon))
                .with_title("Tiny Arcade")
                .with_inner_size(LogicalSize::new(1152., 768.))
                .with_min_inner_size(LogicalSize::new(780., 520.));
            let window = Arc::new(el.create_window(attrs).unwrap());
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            if std::env::args().any(|a| a == "--vr") {
                match vr::start(window.clone()) {
                    Ok((gpu, surface, vr)) => {
                        let mut arcade = Arcade::assemble(window, self.screen, gpu, surface);
                        arcade.vr = Some(vr);
                        arcade.configure();
                        self.arcade = Some(arcade);
                        return;
                    }
                    Err(e) => eprintln!("VR unavailable ({e}). Starting in desktop mode."),
                }
            }
            self.arcade = Some(block_on(Arcade::start(window, self.screen)));
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn resumed(&mut self, el: &ActiveEventLoop) {
        use wasm_bindgen::JsCast;
        use winit::platform::web::WindowAttributesExtWebSys;
        let Some(proxy) = self.proxy.take() else {
            return;
        };
        let canvas = web_sys::window()
            .unwrap()
            .document()
            .unwrap()
            .get_element_by_id("arcade")
            .unwrap()
            .dyn_into()
            .unwrap();
        let attrs = Window::default_attributes()
            .with_canvas(Some(canvas))
            .with_prevent_default(false);
        let window = Arc::new(el.create_window(attrs).unwrap());
        let screen = self.screen;
        // Return to the browser while the adapter and device promises resolve.
        wasm_bindgen_futures::spawn_local(async move {
            let arcade = Arcade::start(window, screen).await;
            let _ = proxy.send_event(Box::new(arcade));
        });
    }

    #[cfg(target_arch = "wasm32")]
    fn user_event(&mut self, _: &ActiveEventLoop, ready: Ready) {
        self.arcade = Some(*ready);
        let doc = web_sys::window().unwrap().document().unwrap();
        doc.get_element_by_id("status").unwrap().remove();
        let window = &self.arcade.as_ref().unwrap().window;
        window.focus_window();
        window.request_redraw();
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(t) = &mut self.arcade else { return };
        #[cfg(target_arch = "wasm32")]
        let checkpoint = {
            // Start Web Audio from a user gesture. Autoplay may be blocked before it.
            let pressed = match &event {
                WindowEvent::Touch(touch) => touch.phase == winit::event::TouchPhase::Started,
                WindowEvent::KeyboardInput { event, .. } => event.state.is_pressed(),
                WindowEvent::MouseInput { state, .. } => state.is_pressed(),
                _ => false,
            };
            if pressed && t.audio.is_none() {
                t.audio = audio::Audio::open();
                t.sync_music();
            }
            t.screen == Screen::Solitaire
                && matches!(
                    &event,
                    WindowEvent::KeyboardInput { .. }
                        | WindowEvent::MouseInput { .. }
                        | WindowEvent::Touch(_)
                        | WindowEvent::Focused(false)
                )
        };
        if t.screen == Screen::Launcher {
            match &event {
                WindowEvent::Focused(_) => {
                    t.wake_launcher();
                }
                WindowEvent::KeyboardInput { .. }
                | WindowEvent::MouseInput { .. }
                | WindowEvent::Touch(_)
                | WindowEvent::CursorMoved { .. }
                | WindowEvent::MouseWheel { .. }
                    if t.wake_launcher() =>
                {
                    return;
                }
                _ => {}
            }
        }
        match event {
            WindowEvent::CloseRequested => {
                el.exit();
                return;
            }
            WindowEvent::Focused(focus) => {
                t.focus = focus;
                #[cfg(not(target_arch = "wasm32"))]
                if !focus {
                    t.poll_controller(0.);
                }
                if focus && let Some(counter) = &mut t.fps {
                    *counter = fps::Counter::default();
                }
                t.sync_music();
                t.last = Instant::now();
                if !focus && let Screen::Cabinet(k) = t.screen {
                    t.cabinets[k as usize].pause();
                }
                if !focus && t.screen == Screen::Golf {
                    t.golf.pause()
                }
                if !focus && t.screen == Screen::Reef {
                    t.reef.pause();
                }
                if !focus && t.screen == Screen::Pinball {
                    t.pinball.pause();
                }
                if !focus && t.screen == Screen::Prism {
                    t.prism.focus_lost();
                }
                if !focus && t.screen == Screen::Crossing {
                    t.crossing.focus_lost();
                }
                if !focus && t.screen == Screen::Climb {
                    t.climb.focus_lost();
                }
                if !focus && t.screen == Screen::Shooter {
                    t.patrol.focus_lost();
                }
            }
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => t.configure(),
            WindowEvent::CursorMoved { position, .. } => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    t.controller.cursor = false;
                }
                t.move_pointer(position);
            }
            #[cfg(target_arch = "wasm32")]
            WindowEvent::Touch(touch) => {
                use winit::event::TouchPhase::*;
                // Only one finger owns the playfield. The joystick and action
                // buttons capture their own pointers outside the canvas.
                if touch.phase == Started && t.touch_id.is_none() {
                    t.touch_id = Some(touch.id);
                }
                if t.touch_id != Some(touch.id) {
                    return;
                }
                if touch.phase == Cancelled {
                    t.pointer(Vec2::splat(-500.));
                } else {
                    t.move_pointer(touch.location);
                }
                match touch.phase {
                    Started => t.mouse(true, false),
                    Moved => {}
                    Ended | Cancelled => {
                        t.touch_id = None;
                        t.mouse(false, false);
                    }
                }
            }
            WindowEvent::MouseInput {
                state,
                button: button @ (MouseButton::Left | MouseButton::Right),
                ..
            } => t.mouse(state.is_pressed(), button == MouseButton::Right),
            WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    t.key(code, event.logical_key, event.state.is_pressed())
                }
            }
            WindowEvent::RedrawRequested => {
                t.redraw();
                return;
            }
            _ => return,
        }
        // Browsers can discard a tab without an exit callback.
        #[cfg(target_arch = "wasm32")]
        if checkpoint && let Some(cards) = &mut t.cards {
            solitaire::persist(cards, true);
        }
        t.window.request_redraw();
    }
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if self.smoke.is_none()
            && let Some(arcade) = &mut self.arcade
        {
            if arcade.music_dirty {
                arcade.music.save();
            }
            arcade.patrol.persist(true);
            arcade.climb.persist();
            arcade.crossing.persist();
            arcade.pinball.persist();
            arcade.prism.persist();
            arcade.reef.persist();
            for game in &mut arcade.cabinets {
                game.persist();
            }
            if let Some(cards) = &mut arcade.cards {
                solitaire::persist(cards, true);
            }
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let Some(t) = &mut self.arcade else { return };
        let now = Instant::now();
        if self
            .smoke
            .is_some_and(|start| now.duration_since(start) > Duration::from_secs(3))
        {
            el.exit();
            return;
        }
        let dt = now.duration_since(t.last).as_secs_f32();
        t.last = now;
        if self.smoke.is_none() {
            if let Some(cards) = &mut t.cards {
                solitaire::persist(cards, false);
            }
            if std::mem::take(&mut t.music_dirty) {
                t.music.save();
            }
            t.patrol.persist(false);
            t.climb.persist();
            t.crossing.persist();
            t.pinball.persist();
            t.prism.persist();
            t.reef.persist();
            for game in &mut t.cabinets {
                game.persist();
            }
        }
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        t.update_vr(now);
        if t.in_vr() {
            if t.focus {
                t.tick(dt.min(0.25));
            }
            t.window.request_redraw();
            el.set_control_flow(ControlFlow::WaitUntil(now + Duration::from_millis(5)));
            return;
        }
        el.set_control_flow(if t.focus || self.smoke.is_some() {
            let delay = t.tick(dt.min(0.25));
            // The launcher always requests a redraw. On web that already
            // schedules the next animation frame, even under ControlFlow::Wait.
            if cfg!(target_arch = "wasm32") && t.screen == Screen::Launcher {
                ControlFlow::Wait
            } else {
                ControlFlow::WaitUntil(now + Duration::from_millis(delay))
            }
        } else {
            ControlFlow::Wait
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn preview(file: &str, args: &[String]) {
    let mut gpu = block_on(Gpu::new(&wgpu::Instance::default(), None, 1200, 800));
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    let (eye, args) = match args.split_first() {
        Some((flag, rest)) if matches!(flag.as_str(), "--vr" | "--vr-left" | "--vr-right") => {
            gpu.resize_targets(vr::BOARD[0], vr::BOARD[1]);
            (
                Some(match flag.as_str() {
                    "--vr-left" => -0.032,
                    "--vr-right" => 0.032,
                    _ => 0.,
                }),
                rest,
            )
        }
        _ => (None, args),
    };
    let scene = match args.first().map(String::as_str) {
        Some("about") => {
            let mut reader = about::About::default();
            reader.apply(about::Action::Open, &gpu.fonts);
            gpu.overlay(&reader.draw(&gpu.fonts, gpu.prompts));
            render::Scene::about(1200, 800)
        }
        Some("golf") => {
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            let vr = eye.is_some();
            #[cfg(not(any(target_os = "windows", target_os = "linux")))]
            let vr = false;
            golf::Golf::preview(args).render(&gpu, 1200, 800, vr)
        }
        Some("reef") => {
            let level = args
                .get(1)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, 3)
                - 1;
            reef::Reef::preview(level).render(&gpu, 1200, 800)
        }
        Some("launcher") => {
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            let vr =
                (eye.is_some() || args.get(1).is_some_and(|a| a == "vr")).then_some(eye.is_some());
            #[cfg(not(any(target_os = "windows", target_os = "linux")))]
            let vr = None;
            launcher::draw(&gpu, music::Settings::default(), Some(false), vr);
            launcher::scene(1200, 800, 1., 0)
        }
        Some(mode @ ("volt" | "quarry" | "ferry" | "cargo" | "coil")) => {
            let kind = match mode {
                "volt" => cabinets::Kind::Volt,
                "quarry" => cabinets::Kind::Quarry,
                "ferry" => cabinets::Kind::Ferry,
                _ => cabinets::Kind::Coil,
            };
            let stage = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
            let seconds = args.get(2).and_then(|s| s.parse().ok());
            cabinets::Cabinet::preview(kind, stage, seconds).render(&gpu, 1200, 800)
        }
        Some("pinball") => pinball::Pinball::preview(
            args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0),
            args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.),
        )
        .render(&gpu, 1200, 800),
        Some(mode @ ("prism" | "breakout" | "shield")) => {
            let stage = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
            let seconds = args.get(2).and_then(|s| s.parse().ok());
            let mut game = if mode == "shield" {
                prism::Prism::shield_preview(stage, seconds)
            } else {
                prism::Prism::preview(mode == "breakout", stage, seconds)
            };
            game.render(&gpu, 1200, 800)
        }
        Some(mode @ ("puddle" | "crossing")) => {
            let stage = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
            let seconds = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2.35);
            crossing::Crossing::preview(mode, stage, seconds).render(&gpu, 1200, 800)
        }
        Some(mode @ ("climb" | "ascent")) => {
            let stage = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
            climb::Climb::preview(mode, stage, args.get(2).and_then(|s| s.parse().ok()))
                .render(&gpu, 1200, 800)
        }
        Some(mode @ ("patrol" | "battle" | "initials" | "patrol-scores")) => {
            let stage = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
            let seconds = args.get(2).and_then(|s| s.parse().ok());
            shooter::Patrol::preview(mode, stage, seconds).render(&gpu, 1200, 800)
        }
        _ => {
            let p = solitaire::preview(args);
            gpu.ui(
                &solitaire::ui::draw(&p, &gpu.fonts, gpu.prompts),
                p.look.theme,
            );
            p.scene(1200, 800)
        }
    };
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    if let Some(eye) = eye {
        vr::preview(&gpu, scene, args.first().map_or("", String::as_str), eye)
            .save_png(file)
            .unwrap();
        return;
    }
    gpu.screenshot(scene, 1200, 800).save_png(file).unwrap();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    #[cfg(all(feature = "trailers", any(windows, target_os = "linux")))]
    if args.is_empty()
        && std::env::current_exe()
            .ok()
            .as_deref()
            .and_then(std::path::Path::file_stem)
            == Some(std::ffi::OsStr::new("TinyARCADE-Trailers"))
    {
        trailers::run(&[]).expect("Trailer export failed");
        return;
    }
    match args.as_slice() {
        #[cfg(all(feature = "trailers", any(windows, target_os = "linux")))]
        [flag, rest @ ..] if flag == "--trailers" => {
            trailers::run(rest).expect("Trailer export failed");
            return;
        }
        [flag, file, ..] if flag == "--icon" => {
            launcher::icon(8).save_png(file).unwrap();
            return;
        }
        [flag, file, rest @ ..] if flag == "--preview" => {
            preview(file, rest);
            return;
        }
        _ => {}
    }
    let mut app = App::default();
    for arg in args {
        match arg.as_str() {
            "--smoke-test" => app.smoke = Some(Instant::now()),
            "--golf" => app.screen = Screen::Golf,
            "--reef" => app.screen = Screen::Reef,
            "--quarry" => app.screen = Screen::Cabinet(cabinets::Kind::Quarry),
            "--ferry" => app.screen = Screen::Cabinet(cabinets::Kind::Ferry),
            "--cargo" | "--coil" => app.screen = Screen::Cabinet(cabinets::Kind::Coil),
            "--solitaire" => app.screen = Screen::Solitaire,
            "--pinball" => app.screen = Screen::Pinball,
            "--prism" | "--breakout" => app.screen = Screen::Prism,
            "--volt" => app.screen = Screen::Cabinet(cabinets::Kind::Volt),
            "--crossing" => app.screen = Screen::Crossing,
            "--climb" => app.screen = Screen::Climb,
            "--shooter" => app.screen = Screen::Shooter,
            _ => {}
        }
    }
    EventLoop::new().unwrap().run_app(&mut app).unwrap();
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use winit::platform::web::EventLoopExtWebSys;
    std::panic::set_hook(Box::new(|error| {
        web_sys::console::error_1(&error.to_string().into());
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            let status = doc.get_element_by_id("status").unwrap_or_else(|| {
                let node = doc.create_element("p").unwrap();
                node.set_id("status");
                doc.body().unwrap().append_child(&node).unwrap();
                node
            });
            status.set_text_content(Some(
                "Tiny Arcade could not run. Check that WebGL 2 is available, then reload.",
            ));
        }
    }));
    let event_loop = EventLoop::<Ready>::with_user_event().build().unwrap();
    let proxy = Some(event_loop.create_proxy());
    event_loop.spawn_app(App {
        proxy,
        ..App::default()
    });
}
