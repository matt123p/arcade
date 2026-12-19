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
    let mut game = save_path(GAME_FILE)
        .and_then(|file| std::fs::read_to_string(file).ok())
        .and_then(|text| Play::restore(&text))
        .unwrap_or_else(|| Play::new(play::FIRST));
    if let Some(file) = save_path(SCORES_FILE)
        && let Ok(text) = std::fs::read_to_string(file)
    {
        game.scores = scores::HighScores::decode(&text);
    }
    game
}
pub fn key(g: &mut Play, key: Key) {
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

pub fn persist(game: &mut Play, exit: bool) {
    if exit && let Err(e) = save(GAME_FILE, &game.transcript()) {
        eprintln!("Could not save game: {e}");
    }
    if std::mem::take(&mut game.scores.pending_save) {
        save_scores(&game.scores);
    }
}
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
