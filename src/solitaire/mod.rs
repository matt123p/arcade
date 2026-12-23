use crate::storage::{self, save};
pub mod art;
pub mod game;
pub mod play;
pub mod scores;
pub mod theme;
pub mod ui;

use play::{Button, Play};
use winit::keyboard::{Key, NamedKey};
const GAME_FILE: &str = "last-game.txt";
const SCORES_FILE: &str = "high-scores.txt";

pub fn load() -> Play {
    let mut game = storage::load(GAME_FILE)
        .and_then(|text| Play::restore(&text))
        .unwrap_or_else(|| Play::new(play::FIRST));
    load_scores(&mut game);
    game
}
pub(crate) fn load_scores(game: &mut Play) {
    game.scores = saved_scores();
}
pub(crate) fn saved_scores() -> scores::HighScores {
    storage::load(SCORES_FILE)
        .map(|text| scores::HighScores::decode(&text))
        .unwrap_or_default()
}
pub fn key(g: &mut Play, key: Key) {
    match key {
        Key::Named(NamedKey::Escape) => g.escape(),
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

pub fn persist(game: &mut Play, exit: bool) {
    if exit && let Err(e) = save(GAME_FILE, &game.transcript()) {
        eprintln!("Could not save game: {e}");
    }
    if std::mem::take(&mut game.scores.pending_save) {
        save_scores(&game.scores);
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub fn preview(args: &[String]) -> Play {
    let mut p = Play::new(play::FIRST);
    p.tick(2.);
    for arg in args {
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
    p
}
fn save_scores(scores: &scores::HighScores) {
    if let Err(e) = save(SCORES_FILE, &scores.encode()) {
        eprintln!("Could not save high scores: {e}");
    }
}
