use crate::{Arcade, Screen, render::Scene, solitaire, vec2};
use winit::keyboard::KeyCode;

pub fn direction(code: KeyCode) -> Option<isize> {
    use KeyCode::*;
    match code {
        ArrowUp | ArrowLeft | KeyW | KeyA => Some(-1),
        ArrowDown | ArrowRight | KeyS | KeyD => Some(1),
        _ => None,
    }
}

impl Arcade {
    pub fn quit_paused_game(&mut self) {
        match self.screen {
            Screen::Solitaire => {
                let cards = self.cards.as_mut().unwrap();
                cards.command(solitaire::play::Button::Quit);
                cards.return_to_arcade = false;
            }
            Screen::Climb => self.climb.quit(),
            Screen::Crossing => self.crossing.quit(),
            Screen::Shooter => self.patrol.quit(),
            Screen::Pinball => self.pinball.quit(),
            Screen::Prism => self.prism.quit(),
            Screen::Golf => self.golf.quit(),
            Screen::Reef => self.reef.quit(),
            Screen::Cabinet(k) => self.cabinets[k as usize].quit(),
            Screen::Launcher => return,
        }
        self.switch(Screen::Launcher);
    }

    pub fn draw_pause_focus(&self, scene: &mut Scene) {
        if !matches!(self.layout(), "paused" | "board-paused") {
            return;
        }
        // Draw over the cached menu so changing focus needs no texture upload.
        let (x, y) = if self.pause_quit { QUIT } else { RESUME };
        let a = vec2(x - 48., y + 18.);
        let b = vec2(x + 48., y + 18.);
        scene.beam(a, b, 7., 1000., 0x101f37);
        scene.beam(a, b, 3., 1001., 0xffda80);
    }
}

pub const RESUME: (f32, f32) = (480., 669.);
pub const QUIT: (f32, f32) = (720., 669.);
pub const WIDTH: f32 = 210.;

pub fn button<T>(p: glam::Vec2, resume: T, quit: T) -> Option<T> {
    for ((x, y), action) in [(RESUME, resume), (QUIT, quit)] {
        if crate::launcher::hit(p, x, y, WIDTH, 46.) {
            return Some(action);
        }
    }
    None
}
