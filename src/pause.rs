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
            Screen::Prism => self.prism.quit(),
            Screen::Reef => self.reef.quit(),
            Screen::Cabinet(k) => self.cabinets[k as usize].quit(),
            Screen::Launcher | Screen::Racing => return,
        }
        self.switch(Screen::Launcher);
    }

    pub fn draw_pause_focus(&self, scene: &mut Scene) {
        if !matches!(self.layout(), "paused" | "board-paused") {
            return;
        }
        // Draw over the cached menu so changing focus needs no texture upload.
        let (x, y) = match self.screen {
            Screen::Solitaire => (if self.pause_quit { 695. } else { 505. }, 460.),
            _ => {
                let (button, resume_y) = match self.screen {
                    Screen::Shooter => (crate::shooter::QUIT, 505.),
                    Screen::Prism => (crate::prism::QUIT, 438.),
                    Screen::Reef => (crate::reef::QUIT, 469.),
                    _ => (crate::stage_ui::QUIT, 462.),
                };
                (button.0, if self.pause_quit { button.1 } else { resume_y })
            }
        };
        let a = vec2(x - 48., y + 18.);
        let b = vec2(x + 48., y + 18.);
        scene.beam(a, b, 7., 1000., 0x101f37);
        scene.beam(a, b, 3., 1001., 0xffda80);
    }
}
