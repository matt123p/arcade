mod art;
mod audio;
mod game;
mod play;
mod render;
mod scores;
mod theme;
mod ui;

use futures_lite::future::block_on;
use glam::vec2;
use play::{Button, Play};
use render::Gpu;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{CursorIcon, Window, WindowId},
};

const GAME_FILE: &str = "last-game.txt";
const SCORES_FILE: &str = "high-scores.txt";

struct Table {
    window: Arc<Window>,
    gpu: Gpu,
    surface: wgpu::Surface<'static>,
    game: Play,
    last: Instant,
    audio: Option<audio::Audio>,
    focus: bool,
}

impl Table {
    fn start(el: &ActiveEventLoop) -> Self {
        let window = Arc::new(
            el.create_window(
                Window::default_attributes()
                    .with_title("Moonridge Solitaire")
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
        let audio = audio::Audio::open();
        let mut game = save_path(GAME_FILE)
            .and_then(|file| std::fs::read_to_string(file).ok())
            .and_then(|text| Play::restore(&text))
            .unwrap_or_else(|| Play::new(play::FIRST));
        if let Some(file) = save_path(SCORES_FILE)
            && let Ok(text) = std::fs::read_to_string(file)
        {
            game.scores = scores::HighScores::decode(&text);
        }
        window.request_redraw();
        Self {
            window,
            gpu,
            surface,
            game,
            last: Instant::now(),
            audio,
            focus: true,
        }
    }

    fn key(&mut self, key: Key) {
        let g = &mut self.game;
        match key {
            Key::Named(NamedKey::Escape) => g.command(Button::Cancel),
            Key::Named(NamedKey::Enter) => g.command(Button::Confirm),
            Key::Named(NamedKey::Space) => g.draw(),
            Key::Character(s) => match s.to_lowercase().as_str() {
                "z" => g.command(Button::Undo),
                "y" => g.command(Button::Redo),
                "h" => g.command(Button::Hint),
                "r" => g.command(Button::Restart),
                "n" => g.command(Button::New),
                "m" => g.command(Button::Sound),
                "s" => g.command(Button::Settings),
                "l" => g.command(Button::Scores(g.board.rules.draw_three)),
                "d" => g.command(Button::Modes),
                "f" => g.command(Button::Finish),
                "?" => g.command(Button::Help),
                _ => {}
            },
            _ => {}
        }
    }

    fn redraw(&mut self) {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.window.set_cursor(if self.game.interactive() {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        });
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.gpu.configure(&self.surface, size.width, size.height);
                self.window.request_redraw();
                return;
            }
            Err(e) => {
                eprintln!("Could not present frame: {e}");
                return;
            }
        };
        if self.game.dirty {
            self.gpu
                .ui(&ui::draw(&self.game, &self.gpu.fonts), self.game.look.theme);
            self.game.dirty = false;
        }
        self.gpu.render(
            self.game.scene(size.width, size.height),
            &frame.texture.create_view(&Default::default()),
        );
        self.window.pre_present_notify();
        frame.present();
    }
}

#[derive(Default)]
struct App(Option<Table>, Option<Instant>);

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.0.is_none() {
            self.0 = Some(Table::start(el));
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(t) = &mut self.0 else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => {
                el.exit();
                return;
            }
            WindowEvent::Focused(focus) => {
                t.focus = focus;
                t.last = Instant::now();
            }
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                t.gpu.configure(&t.surface, size.width, size.height);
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
                t.game.pointer(
                    vec2(600., 400.) + (pos - 0.5) * render::extent(size.width, size.height),
                );
            }
            WindowEvent::MouseInput {
                state,
                button: button @ (MouseButton::Left | MouseButton::Right),
                ..
            } => {
                if state.is_pressed() {
                    t.game.down(button == MouseButton::Right);
                } else {
                    t.game.up();
                }
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                t.key(event.logical_key)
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
        if self.1.is_none()
            && let Some(table) = &self.0
        {
            if let Err(e) = save(GAME_FILE, &table.game.transcript()) {
                eprintln!("Could not save game: {e}");
            }
            if table.game.scores.pending_save {
                save_scores(&table.game.scores);
            }
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let Some(t) = &mut self.0 else {
            return;
        };
        let now = Instant::now();
        if let Some(start) = self.1
            && now.duration_since(start) > Duration::from_secs(3)
        {
            el.exit();
            return;
        }
        let dt = now.duration_since(t.last).as_secs_f32();
        t.last = now;
        let active = (t.focus || self.1.is_some()) && t.game.tick(dt.min(0.25));
        if self.1.is_none() && std::mem::take(&mut t.game.scores.pending_save) {
            save_scores(&t.game.scores);
        }
        for sound in t.game.sounds.drain(..) {
            if !t.game.muted
                && let Some(audio) = &t.audio
            {
                audio.play(sound);
            }
        }
        if active {
            t.window.request_redraw();
        }
        let delay = if active {
            12
        } else if t.game.animating_backs() {
            30
        } else {
            150
        };
        el.set_control_flow(if t.focus || self.1.is_some() {
            ControlFlow::WaitUntil(now + Duration::from_millis(delay))
        } else {
            ControlFlow::Wait
        });
    }
}

fn main() {
    if let Some(file) = std::env::args().skip_while(|a| a != "--icon").nth(1) {
        art::icon().save_png(file).unwrap();
        return;
    }
    if let Some(file) = std::env::args().skip_while(|a| a != "--preview").nth(1) {
        let mut gpu = block_on(Gpu::new(&wgpu::Instance::default(), None, 1200, 800));
        let mut p = Play::new(play::FIRST);
        p.tick(2.);
        for arg in std::env::args().skip(3) {
            match arg.as_str() {
                "help" => p.command(Button::Help),
                "settings" => p.command(Button::Settings),
                "modes" => p.command(Button::Modes),
                "scores" => p.command(Button::Scores(p.board.rules.draw_three)),
                "hint" => p.command(Button::Hint),
                "draw" => {
                    p.draw();
                    p.tick(1.);
                }
                name => {
                    if let Some(theme) = theme::Theme::parse(name) {
                        p.look.theme = theme;
                    }
                }
            }
        }
        gpu.ui(&ui::draw(&p, &gpu.fonts), p.look.theme);
        gpu.screenshot(p.scene(1200, 800), 1200, 800)
            .save_png(file)
            .unwrap();
        return;
    }
    let mut app = App::default();
    if std::env::args().any(|a| a == "--smoke-test") {
        app.1 = Some(Instant::now());
    }
    EventLoop::new().unwrap().run_app(&mut app).unwrap();
}

fn save_path(name: &str) -> Option<std::path::PathBuf> {
    let home = std::path::PathBuf::from(
        std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?,
    );
    let base = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else if cfg!(windows) {
        home.join("AppData/Local")
    } else {
        home.join(".local/share")
    };
    Some(base.join("Moonridge").join(name))
}

fn save_scores(scores: &scores::HighScores) {
    if let Err(e) = save(SCORES_FILE, &scores.encode()) {
        eprintln!("Could not save high scores: {e}");
    }
}

fn save(name: &str, data: &str) -> std::io::Result<()> {
    if let Some(file) = save_path(name) {
        std::fs::create_dir_all(file.parent().unwrap())?;
        let tmp = file.with_extension("tmp");
        std::fs::write(&tmp, data)?;
        std::fs::rename(tmp, file)?;
    }
    Ok(())
}
