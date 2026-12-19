mod audio;
mod canvas;
mod climb;
mod crossing;
mod gt;
mod launcher;
mod leaderboard;
mod model;
mod racing;
mod render;
mod shooter;
mod solitaire;
mod stage_ui;
mod storage;

use futures_lite::future::block_on;
use glam::{Vec2, vec2};
use render::Gpu;
use solitaire::play::Play;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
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
    Racing,
    Shooter,
    Climb,
    Crossing,
    Tour,
}

struct Arcade {
    window: Arc<Window>,
    gpu: Gpu,
    surface: wgpu::Surface<'static>,
    screen: Screen,
    cards: Option<Play>,
    rally: racing::Rally,
    patrol: shooter::Patrol,
    climb: climb::Climb,
    crossing: crossing::Crossing,
    tour: gt::Tour,
    choice: usize,
    clicked: Option<usize>,
    mouse: Vec2,
    dirty: bool,
    time: f32,
    last: Instant,
    audio: Option<audio::Audio>,
    focus: bool,
}
impl Arcade {
    fn start(el: &ActiveEventLoop, screen: Screen) -> Self {
        let window = Arc::new(
            el.create_window(
                Window::default_attributes()
                    .with_title("Moonridge Arcade")
                    .with_inner_size(LogicalSize::new(1152., 768.))
                    .with_min_inner_size(LogicalSize::new(780., 520.)),
            )
            .unwrap(),
        );
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window.clone()).unwrap();
        let size = window.inner_size();
        let mut gpu = block_on(Gpu::new(&instance, Some(&surface), size.width, size.height));
        gpu.configure(&surface, size.width, size.height);
        let mut app = Self {
            window,
            gpu,
            surface,
            screen: Screen::Launcher,
            cards: None,
            rally: racing::Rally::new(),
            patrol: shooter::Patrol::load(),
            climb: climb::Climb::load(),
            crossing: crossing::Crossing::load(),
            tour: gt::Tour::load(),
            choice: 0,
            clicked: None,
            mouse: Vec2::splat(-500.),
            dirty: true,
            time: 0.,
            last: Instant::now(),
            audio: audio::Audio::open(),
            focus: true,
        };
        app.switch(screen);
        app
    }

    fn switch(&mut self, screen: Screen) {
        if let Some(audio) = &self.audio {
            audio.engine(0.);
        }
        self.clicked = None;
        self.dirty = true;
        self.screen = screen;
        self.window.set_title(match screen {
            Screen::Launcher => "Moonridge Arcade",
            Screen::Solitaire => {
                let cards = self.cards.get_or_insert_with(solitaire::load);
                cards.dirty = true;
                cards.pointer(self.mouse);
                "Moonridge Solitaire"
            }
            Screen::Tour => {
                self.tour.show(self.mouse);
                "Sunset GT"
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
            Screen::Racing => {
                self.rally.show();
                self.rally.pointer(self.mouse);
                "Pocket Rally"
            }
        });
        self.window.request_redraw();
    }
    const GAMES: [Screen; 6] = [
        Screen::Solitaire,
        Screen::Racing,
        Screen::Shooter,
        Screen::Climb,
        Screen::Crossing,
        Screen::Tour,
    ];
    fn launch(&mut self) {
        self.switch(Self::GAMES[self.choice]);
    }
    fn pointer(&mut self, p: Vec2) {
        self.mouse = p;
        match self.screen {
            Screen::Launcher => {
                if let Some(i) = launcher::choice(p) {
                    self.dirty |= self.choice != i;
                    self.choice = i;
                }
            }
            Screen::Solitaire => self.cards.as_mut().unwrap().pointer(p),
            Screen::Racing => self.rally.pointer(p),
            Screen::Shooter => self.patrol.pointer(p),
            Screen::Climb => self.climb.pointer(p),
            Screen::Crossing => self.crossing.pointer(p),
            Screen::Tour => self.tour.pointer(p),
        }
    }
    fn mouse(&mut self, down: bool, right: bool) {
        match self.screen {
            Screen::Launcher if !right => {
                let over = launcher::choice(self.mouse);
                if down {
                    self.clicked = over;
                } else if let Some(i) = self.clicked.take()
                    && Some(i) == over
                {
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
            Screen::Tour if !right && down && self.tour.click() => self.switch(Screen::Launcher),
            Screen::Crossing if !right && down && self.crossing.click() => {
                self.switch(Screen::Launcher)
            }
            Screen::Climb if !right && down && self.climb.click() => self.switch(Screen::Launcher),
            Screen::Shooter if !right => {
                if self.patrol.mouse(down) {
                    self.switch(Screen::Launcher);
                }
            }
            Screen::Racing if !right => {
                if self.rally.mouse(down) {
                    self.switch(Screen::Launcher);
                } else {
                    self.rally.pointer(self.mouse);
                }
            }
            _ => {}
        }
    }
    fn key(&mut self, code: KeyCode, logical: Key, down: bool) {
        use KeyCode::*;
        match self.screen {
            Screen::Launcher if down => match code {
                ArrowRight | ArrowLeft | Tab => {
                    let count = Self::GAMES.len();
                    self.choice =
                        (self.choice + if code == ArrowLeft { count - 1 } else { 1 }) % count;
                    self.dirty = true;
                }
                Enter | Space => self.launch(),
                Digit1 | Digit2 | Digit3 | Digit4 | Digit5 | Digit6 => {
                    self.choice = match code {
                        Digit1 => 0,
                        Digit2 => 1,
                        Digit3 => 2,
                        Digit4 => 3,
                        Digit5 => 4,
                        _ => 5,
                    };
                    self.launch();
                }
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
            Screen::Tour if self.tour.board().visible() => {
                if down {
                    self.tour.board().key(code, &logical);
                }
            }
            Screen::Tour if self.tour.key(code, down) => self.switch(Screen::Launcher),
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
            Screen::Racing if self.rally.key(code, down) => self.switch(Screen::Launcher),
            _ => {}
        }
    }
    fn redraw(&mut self) {
        let size = self.window.inner_size();
        let (w, h) = (size.width, size.height);
        if w == 0 || h == 0 {
            return;
        }
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.gpu.configure(&self.surface, w, h);
                self.window.request_redraw();
                return;
            }
            Err(e) => {
                eprintln!("Could not present frame: {e}");
                return;
            }
        };
        let (scene, interactive) = match self.screen {
            Screen::Launcher => {
                if std::mem::take(&mut self.dirty) {
                    self.gpu
                        .overlay(&launcher::draw(&self.gpu.fonts, self.choice));
                }
                (
                    launcher::scene(w, h, self.time),
                    launcher::choice(self.mouse).is_some(),
                )
            }
            Screen::Solitaire => {
                let game = self.cards.as_mut().unwrap();
                if std::mem::take(&mut game.dirty) {
                    self.gpu
                        .ui(&solitaire::ui::draw(game, &self.gpu.fonts), game.look.theme);
                }
                (game.scene(w, h), game.interactive())
            }
            Screen::Tour => (self.tour.render(&self.gpu, w, h), self.tour.interactive()),
            Screen::Crossing => (
                self.crossing.render(&self.gpu, w, h),
                self.crossing.interactive(),
            ),
            Screen::Climb => (self.climb.render(&self.gpu, w, h), self.climb.interactive()),
            Screen::Shooter => (
                self.patrol.render(&self.gpu, w, h),
                self.patrol.interactive(),
            ),
            Screen::Racing => (self.rally.render(&self.gpu, w, h), self.rally.interactive()),
        };
        self.window.set_cursor(if interactive {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        });
        self.gpu
            .render(scene, &frame.texture.create_view(&Default::default()));
        self.window.pre_present_notify();
        frame.present();
    }
    fn tick(&mut self, dt: f32) -> u64 {
        let (active, delay) = match self.screen {
            Screen::Launcher => {
                self.time += dt;
                (true, 32)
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
                    } else if game.animating_backs() {
                        30
                    } else {
                        150
                    },
                )
            }
            Screen::Tour => (self.tour.tick(dt, self.audio.as_ref()), 12),
            Screen::Crossing => (self.crossing.tick(dt, self.audio.as_ref()), 12),
            Screen::Climb => (self.climb.tick(dt, self.audio.as_ref()), 12),
            Screen::Shooter => (self.patrol.tick(dt, self.audio.as_ref()), 12),
            Screen::Racing => (self.rally.tick(dt, self.audio.as_ref()), 12),
        };
        if active {
            self.window.request_redraw();
        }
        delay
    }
}

#[derive(Default)]
struct App {
    arcade: Option<Arcade>,
    smoke: Option<Instant>,
    screen: Screen,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.arcade.is_none() {
            self.arcade = Some(Arcade::start(el, self.screen));
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(t) = &mut self.arcade else { return };
        match event {
            WindowEvent::CloseRequested => {
                el.exit();
                return;
            }
            WindowEvent::Focused(focus) => {
                t.focus = focus;
                t.last = Instant::now();
                if !focus && t.screen == Screen::Tour {
                    t.tour.focus_lost();
                    if let Some(audio) = &t.audio {
                        audio.engine(0.);
                    }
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
                if !focus && t.screen == Screen::Racing {
                    t.rally.focus_lost();
                    if let Some(audio) = &t.audio {
                        audio.engine(0.);
                    }
                }
            }
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                t.gpu.configure(&t.surface, size.width, size.height)
            }
            WindowEvent::CursorMoved { position, .. } => {
                let size = t.window.inner_size();
                if size.width == 0 || size.height == 0 {
                    return;
                }
                let pos = vec2(
                    position.x as f32 / size.width as f32,
                    position.y as f32 / size.height as f32,
                );
                t.pointer(vec2(600., 400.) + (pos - 0.5) * render::extent(size.width, size.height));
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
        t.window.request_redraw();
    }
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if self.smoke.is_none()
            && let Some(arcade) = &mut self.arcade
        {
            arcade.patrol.persist(true);
            arcade.climb.persist();
            arcade.crossing.persist();
            arcade.tour.persist();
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
            t.patrol.persist(false);
            t.climb.persist();
            t.crossing.persist();
            t.tour.persist();
        }
        el.set_control_flow(if t.focus || self.smoke.is_some() {
            ControlFlow::WaitUntil(now + Duration::from_millis(t.tick(dt.min(0.25))))
        } else {
            ControlFlow::Wait
        });
    }
}

fn preview(file: &str, args: &[String]) {
    let mut gpu = block_on(Gpu::new(&wgpu::Instance::default(), None, 1200, 800));
    let scene = match args.first().map(String::as_str) {
        Some("launcher") => {
            gpu.overlay(&launcher::draw(&gpu.fonts, 0));
            launcher::scene(1200, 800, 1.)
        }
        Some(mode @ ("gt" | "drive")) => {
            let id = args
                .get(1)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, 3)
                - 1;
            let sec = args
                .get(2)
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(5.);
            gt::Tour::preview(mode, id, sec).render(&gpu, 1200, 800)
        }
        Some(mode @ ("puddle" | "crossing")) => {
            crossing::Crossing::preview(mode).render(&gpu, 1200, 800)
        }
        Some(mode @ ("climb" | "ascent")) => climb::Climb::preview(mode).render(&gpu, 1200, 800),
        Some(mode @ ("patrol" | "battle" | "initials" | "patrol-scores")) => {
            shooter::Patrol::preview(mode).render(&gpu, 1200, 800)
        }
        Some(mode @ ("race" | "garage" | "pause" | "results" | "grid")) => {
            let course = args
                .get(1)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, racing::TRACKS.len())
                - 1;
            let seconds = args.get(2).and_then(|time| time.parse().ok());
            racing::Rally::preview(mode, course, seconds).render(&gpu, 1200, 800)
        }
        _ => {
            let p = solitaire::preview(args);
            gpu.ui(&solitaire::ui::draw(&p, &gpu.fonts), p.look.theme);
            p.scene(1200, 800)
        }
    };
    gpu.screenshot(scene, 1200, 800).save_png(file).unwrap();
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag, file, ..] if flag == "--icon" => {
            solitaire::art::icon().save_png(file).unwrap();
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
            "--solitaire" => app.screen = Screen::Solitaire,
            "--gt" => app.screen = Screen::Tour,
            "--crossing" => app.screen = Screen::Crossing,
            "--climb" => app.screen = Screen::Climb,
            "--shooter" => app.screen = Screen::Shooter,
            "--racing" => app.screen = Screen::Racing,
            _ => {}
        }
    }
    EventLoop::new().unwrap().run_app(&mut app).unwrap();
}
