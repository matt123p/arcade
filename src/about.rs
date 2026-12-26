//! Launcher-only, offline credits and licence reader.
use crate::{canvas::*, launcher::*};
use glam::Vec2;
use tiny_skia::Pixmap;
use winit::keyboard::KeyCode;

const SECTIONS: [(&str, &str); 4] = [
    ("Credits", include_str!("../CREDITS.md")),
    ("Libraries", include_str!("../THIRD-PARTY.txt")),
    (
        "Fonts",
        concat!(
            include_str!("../assets/DMSans-OFL.txt"),
            "\n\n",
            include_str!("../assets/LibreBaskerville-OFL.txt")
        ),
    ),
    (
        "Licences",
        concat!(
            include_str!("../LICENSE"),
            "\n\n",
            include_str!("../packaging/COPYRIGHT.txt"),
            "\n\n",
            include_str!("../COPYING")
        ),
    ),
];
const ROWS: usize = 17;
const SIZE: f32 = 17.;
const TABS: [f32; 4] = [280., 490., 700., 910.];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Source,
    Privacy,
    Open,
    Close,
    Section(usize),
    Page(isize),
    First,
    Last,
}

#[derive(Default)]
pub struct About {
    pub open: bool,
    section: usize,
    page: usize,
    lines: Vec<&'static str>,
    pressed: Option<Action>,
}

fn wrap<'a>(lines: &mut Vec<&'a str>, mut line: &'a str, font: &ttf_parser::Face) {
    let scale = SIZE / font.units_per_em() as f32;
    loop {
        let mut width = 0.;
        let mut space = None;
        let mut end = line.len();
        for (at, ch) in line.char_indices() {
            if ch.is_whitespace() && at > 0 {
                space = Some(at);
            }
            let glyph = font.glyph_index(ch).unwrap_or_default();
            width += font.glyph_hor_advance(glyph).unwrap_or_default() as f32 * scale;
            if width > 866. {
                end = space.unwrap_or(at);
                break;
            }
        }
        lines.push(&line[..end]);
        line = line[end..].trim_start();
        if line.is_empty() {
            break;
        }
    }
}

const SOURCE_URL: &str = "https://github.com/matt123p/tiny-arcade";
#[cfg(not(target_arch = "wasm32"))]
const PRIVACY_URL: &str = "https://matt123p.github.io/tiny-arcade/privacy.html";
#[cfg(target_arch = "wasm32")]
const PRIVACY_URL: &str = "./privacy.html";

#[cfg(target_arch = "wasm32")]
fn open_link(url: &'static str) {
    if let Some(window) = web_sys::window() {
        let _ = window.open_with_url_and_target_and_features(url, "_blank", "noopener,noreferrer");
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn open_link(url: &'static str) {
    std::thread::spawn(move || {
        let opener = if cfg!(target_os = "macos") {
            "open"
        } else if cfg!(windows) {
            "explorer.exe"
        } else {
            "xdg-open"
        };
        if let Err(e) = std::process::Command::new(opener).arg(url).status() {
            eprintln!("Could not open {url}: {e}");
        }
    });
}

impl About {
    pub fn target(&self, p: Vec2) -> Option<Action> {
        if !self.open {
            if hit(
                p,
                SOURCE_CENTER.x,
                SOURCE_CENTER.y,
                SOURCE_SIZE,
                SOURCE_SIZE,
            ) {
                return Some(Action::Source);
            }
            return hit(p, 1085., 64., 122., 44.).then_some(Action::Open);
        }
        if hit(p, 830., 106., 188., 42.) {
            return Some(Action::Privacy);
        }
        if hit(p, 1000., 106., 116., 42.) {
            return Some(Action::Close);
        }
        for (i, x) in TABS.iter().enumerate() {
            if hit(p, *x, 200., 192., 40.) {
                return Some(Action::Section(i));
            }
        }
        if hit(p, 236., 691., 144., 42.) && self.page > 0 {
            return Some(Action::Page(-1));
        }
        if hit(p, 964., 691., 144., 42.) && self.page + 1 < self.pages() {
            return Some(Action::Page(1));
        }
        None
    }
    pub fn mouse(&mut self, down: bool, p: Vec2, f: &Fonts) -> bool {
        let target = self.target(p);
        if down {
            self.pressed = target;
            return false;
        }
        if let Some(action) = self.pressed.take()
            && Some(action) == target
        {
            self.apply(action, f);
            return true;
        }
        false
    }
    pub fn key(&mut self, k: KeyCode, f: &Fonts) {
        use KeyCode::*;
        let action = match k {
            Escape | Enter => Action::Close,
            KeyP => Action::Privacy,
            PageUp => Action::Page(-10),
            PageDown => Action::Page(10),
            ArrowLeft | ArrowUp => Action::Page(-1),
            ArrowRight | ArrowDown | Space => Action::Page(1),
            Tab => Action::Section((self.section + 1) % SECTIONS.len()),
            Home => Action::First,
            End => Action::Last,
            _ => return,
        };
        self.apply(action, f);
    }
    fn pages(&self) -> usize {
        self.lines.len().div_ceil(ROWS).max(1)
    }
    pub fn apply(&mut self, action: Action, f: &Fonts) {
        self.pressed = None;
        match action {
            Action::Source => open_link(SOURCE_URL),
            Action::Privacy => open_link(PRIVACY_URL),
            Action::Open => {
                self.open = true;
                self.apply(Action::Section(0), f);
            }
            Action::Close => self.open = false,
            Action::Section(i) => {
                self.section = i;
                self.page = 0;
                self.lines.clear();
                // Wrap once per section, including long crate names and URLs.
                let text = SECTIONS[i].1;
                // The fixed title already displays the game's copyright and licence.
                let body = if i == 0 {
                    text.split_once("\n\n").map_or(text, |(_, body)| body)
                } else {
                    text
                };
                for section in body.split_inclusive("\n\n") {
                    let before = self.lines.len();
                    for line in section.lines() {
                        wrap(&mut self.lines, line, &f.sans);
                    }
                    // Keep each music credit with its source on the same page.
                    let remaining = ROWS - before % ROWS;
                    if i == 0 && self.lines.len() - before > remaining && remaining < ROWS {
                        self.lines
                            .splice(before..before, std::iter::repeat_n("", remaining));
                    }
                }
            }
            Action::Page(n) => self.page = self.page.saturating_add_signed(n).min(self.pages() - 1),
            Action::First => self.page = 0,
            Action::Last => self.page = self.pages() - 1,
        }
    }
    pub fn draw(&self, f: &Fonts, prompts: crate::prompts::Prompts) -> Pixmap {
        let mut c = Canvas::new(1200, 800, 2);
        background(&mut c);
        let card = rounded(117., 55., 966., 690., 26.);
        c.fill(&card, INK, 250);
        c.stroke(&card, 1.6, MINT, 125);
        c.label(&f.serif, "Tiny Arcade", 164., 108., 33., PAPER);
        c.label(
            &f.sans,
            "© 2026 Matt Pyne    ·    Code under GPL v3 or later    ·    No warranty",
            166.,
            151.,
            17.,
            GOLD,
        );
        button(&mut c, f, "Close   ×", 1000., 106., 116., false);
        let privacy = prompts.choose("Privacy policy   P", "Privacy policy   Y", "Privacy policy");
        button(&mut c, f, privacy, 830., 106., 188., false);
        for (i, x) in TABS.iter().enumerate() {
            button(&mut c, f, SECTIONS[i].0, *x, 200., 192., self.section == i);
        }
        for (i, line) in self
            .lines
            .iter()
            .skip(self.page * ROWS)
            .take(ROWS)
            .enumerate()
        {
            let (label, color) = if let Some(title) = line.strip_prefix("## ") {
                (title, GOLD)
            } else if line.starts_with("http") {
                (*line, MINT)
            } else {
                (*line, PAPER)
            };
            c.label(
                &f.sans,
                label.trim_start(),
                166.,
                254. + i as f32 * 24.,
                SIZE,
                color,
            );
        }
        if self.page > 0 {
            button(&mut c, f, "‹  Previous", 236., 691., 144., false);
        }
        if self.page + 1 < self.pages() {
            button(&mut c, f, "Next  ›", 964., 691., 144., false);
        }
        c.text(
            &f.sans,
            &format!("{}   /   {}", self.page + 1, self.pages()),
            600.,
            680.,
            17.,
            MINT,
            0.,
        );
        c.text(
            &f.sans,
            prompts.choose(
                "Tab  Sections     ·     Arrows  Pages     ·     Esc  Close",
                "X  Sections     ·     D-pad  Pages     ·     B  Close",
                "Tap a section or use the page buttons",
            ),
            600.,
            710.,
            14.,
            MUTED,
            0.,
        );
        c.img
    }
}
pub fn button(c: &mut Canvas, f: &Fonts, label: &str, x: f32, y: f32, w: f32, active: bool) {
    let b = rounded(x - w / 2., y - 20., w, 40., 12.);
    c.fill(&b, if active { MINT } else { 0x223b58 }, 255);
    c.stroke(&b, 1.2, MINT, 165);
    c.text(
        &f.sans,
        label,
        x,
        y,
        16.,
        if active { INK } else { PAPER },
        0.,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;
    #[test]
    fn navigation_and_close() {
        let f = Fonts::new();
        let mut a = About::default();
        let source = SOURCE_CENTER;
        assert_eq!(a.target(vec2(110., 96.)), None);
        assert_eq!(a.target(vec2(200., 64.)), None);
        assert_eq!(a.target(source), Some(Action::Source));
        let privacy = vec2(830., 106.);
        assert_eq!(a.target(privacy), None);
        a.mouse(true, source, &f);
        assert!(!a.mouse(false, vec2(1085., 64.), &f));
        for down in [true, false] {
            a.mouse(down, vec2(1085., 64.), &f);
        }
        assert!(a.open);
        assert_eq!(a.target(source), None);
        for i in 0..4 {
            assert_eq!(a.target(privacy), Some(Action::Privacy));
            assert_eq!(a.target(vec2(1000., 106.)), Some(Action::Close));
            assert_eq!(a.section, i);
            assert!(a.pages() > 1);
            a.key(KeyCode::End, &f);
            a.key(KeyCode::ArrowRight, &f);
            assert_eq!(a.page, a.pages() - 1);
            a.key(KeyCode::Tab, &f);
            assert_eq!(a.page, 0);
        }
        a.key(KeyCode::Escape, &f);
        assert!(!a.open);
    }
}
