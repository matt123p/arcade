//! Local arcade scores. Only completed runs with confirmed initials enter the table.
use crate::{
    canvas::{Canvas, Fonts, rounded},
    launcher::{GOLD, MINT, MUTED, PAPER, hit},
    storage,
};
use glam::Vec2;
use std::fmt::Write;
use winit::keyboard::{Key, KeyCode};

const INITIALS_FILE: &str = "initials.txt";

fn default_initials() -> [u8; 3] {
    storage::load(INITIALS_FILE)
        .and_then(|s| <[u8; 3]>::try_from(s.trim().as_bytes()).ok())
        .filter(|letters| letters.iter().all(u8::is_ascii_uppercase))
        .unwrap_or(*b"AAA")
}

const LIMIT: usize = 10;
#[derive(Clone, Debug, PartialEq)]
struct Row {
    initials: [u8; 3],
    points: u32,
    stage: u32,
    seconds: Option<u32>,
}
impl Row {
    fn name(&self) -> &str {
        std::str::from_utf8(&self.initials).unwrap()
    }
    fn parse(s: &str) -> Option<Self> {
        let mut fields = s.split_whitespace();
        let initials: [u8; 3] = fields.next()?.as_bytes().try_into().ok()?;
        let points = fields.next()?.parse().ok()?;
        let stage = fields.next()?.parse().ok()?;
        let seconds = match fields.next() {
            Some(s) => Some(s.parse().ok()?),
            None => None,
        };
        (initials.iter().all(u8::is_ascii_uppercase)
            && points > 0
            && stage > 0
            && fields.next().is_none())
        .then_some(Self {
            initials,
            points,
            stage,
            seconds,
        })
    }
}

#[derive(Default)]
enum View {
    #[default]
    Closed,
    Table(Option<usize>),
    Initials {
        row: Row,
        cursor: usize,
    },
}

pub const PANEL: [f32; 4] = [292., 74., 616., 652.];

#[derive(Default)]
pub struct Board {
    rows: Vec<Row>,
    fastest: bool,
    view: View,
    pending_save: Option<[u8; 3]>,
    pub dirty: bool,
}

impl Board {
    pub fn load(file: &str) -> Self {
        let data = storage::load(file).unwrap_or_default();
        Self::decode(&data)
    }
    fn decode(data: &str) -> Self {
        Self::parse(data, false)
    }
    pub fn fastest_times(file: &str) -> Self {
        Self::parse(&storage::load(file).unwrap_or_default(), true)
    }
    fn parse(data: &str, fastest: bool) -> Self {
        let mut board = Self {
            fastest,
            ..Default::default()
        };
        for row in data.lines().filter_map(Row::parse) {
            board.insert(row);
        }
        board
    }
    fn encode(&self) -> String {
        let mut data = String::new();
        for r in &self.rows {
            write!(data, "{} {} {}", r.name(), r.points, r.stage).unwrap();
            if let Some(seconds) = r.seconds {
                write!(data, " {seconds}").unwrap();
            }
            data.push('\n');
        }
        data
    }
    pub fn persist(&mut self, file: &str) {
        let Some(initials) = self.pending_save.take() else {
            return;
        };
        if let Err(e) = storage::save(INITIALS_FILE, std::str::from_utf8(&initials).unwrap()) {
            eprintln!("Could not save initials: {e}");
        }
        if let Err(e) = storage::save(file, &self.encode()) {
            eprintln!("Could not save {file}: {e}");
        }
    }
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    pub(crate) fn standings(&self) -> impl Iterator<Item = (&str, u32, u32, Option<u32>)> {
        self.rows
            .iter()
            .map(|r| (r.name(), r.points, r.stage, r.seconds))
    }
    #[cfg(test)]
    pub fn best_seconds(&self) -> Option<u32> {
        self.rows.first().and_then(|row| row.seconds)
    }
    pub fn best(&self) -> u32 {
        self.rows.first().map_or(0, |r| r.points)
    }
    fn rank(&self, points: u32) -> usize {
        self.rows.partition_point(|r| {
            if self.fastest {
                r.points <= points
            } else {
                r.points >= points
            }
        })
    }
    fn insert(&mut self, row: Row) -> usize {
        let i = self.rank(row.points);
        if i < LIMIT {
            self.rows.insert(i, row);
            self.rows.truncate(LIMIT);
        }
        i
    }
    pub fn finish(&mut self, points: u32, stage: u32) {
        self.finish_with_time(points, stage, None);
    }
    pub fn finish_with_time(&mut self, points: u32, stage: u32, seconds: Option<u32>) {
        if points > 0 && self.rank(points) < LIMIT {
            self.view = View::Initials {
                row: Row {
                    initials: default_initials(),
                    points,
                    stage,
                    seconds,
                },
                cursor: 0,
            };
            self.dirty = true;
        }
    }
    pub fn open(&mut self) {
        self.view = View::Table(None);
        self.dirty = true;
    }
    pub fn visible(&self) -> bool {
        !matches!(self.view, View::Closed)
    }
    fn confirm(&mut self) {
        self.view = if let View::Initials { ref row, .. } = self.view {
            self.pending_save = Some(row.initials);
            let index = self.insert(row.clone());
            View::Table(Some(index))
        } else {
            View::Closed
        };
        self.dirty = true;
    }
    fn cycle(&mut self, i: usize, delta: u8) {
        if let View::Initials { row, cursor } = &mut self.view {
            *cursor = i;
            row.initials[i] = b'A' + (row.initials[i] - b'A' + delta) % 26;
        }
    }
    pub fn key(&mut self, code: KeyCode, logical: &Key) {
        use KeyCode::*;
        self.dirty = true;
        match code {
            Escape => self.view = View::Closed,
            Enter | NumpadEnter => self.confirm(),
            _ => match &mut self.view {
                View::Initials { row, cursor } => {
                    let i = *cursor;
                    match code {
                        ArrowLeft | Backspace => *cursor = (i + 2) % 3,
                        ArrowRight | Tab => *cursor = (i + 1) % 3,
                        ArrowUp => self.cycle(i, 1),
                        ArrowDown => self.cycle(i, 25),
                        _ => {
                            if let Key::Character(s) = logical
                                && s.len() == 1
                                && s.as_bytes()[0].is_ascii_alphabetic()
                            {
                                row.initials[i] = s.as_bytes()[0].to_ascii_uppercase();
                                *cursor = (i + 1) % 3;
                            }
                        }
                    }
                }
                View::Table(_) if matches!(code, KeyL | Space) => self.confirm(),
                _ => {}
            },
        }
    }
    pub fn interactive(&self, p: Vec2) -> bool {
        match self.view {
            View::Closed => false,
            View::Table(_) => hit(p, 600., 669., 202., 46.),
            View::Initials { .. } => {
                hit(p, 600., 555., 208., 48.)
                    || hit(p, 600., 615., 128., 32.)
                    || (0..3).any(|i| hit(p, 494. + 106. * i as f32, 389., 88., 171.))
            }
        }
    }
    pub fn click(&mut self, p: Vec2) {
        if !self.interactive(p) {
            return;
        }
        self.dirty = true;
        if let View::Initials { cursor, .. } = &mut self.view {
            if p.y > 590. {
                self.view = View::Closed;
                return;
            }
            if p.y < 500. {
                let i = ((p.x - 494.) / 106.).round() as usize;
                if p.y < 349. {
                    self.cycle(i, 1);
                } else if p.y > 429. {
                    self.cycle(i, 25);
                } else {
                    *cursor = i;
                }
                return;
            }
        }
        self.confirm();
    }
    pub fn draw(
        &self,
        c: &mut Canvas,
        f: &Fonts,
        title: &str,
        stage: &str,
        paused: bool,
        prompts: crate::prompts::Prompts,
    ) {
        let paused = paused && !self.visible();
        const DARK: u32 = 0x0c1531;
        let text = &f.sans;
        let button = |c: &mut Canvas, y, label: &str| {
            c.fill(&rounded(498., y - 23., 204., 46., 14.), MINT, 255);
            c.text(text, label, 600., y, 17., DARK, 0.);
        };
        if !paused && !self.visible() {
            return;
        }
        c.fill(&rounded(0., 0., 1200., 800., 0.), 0x070920, 187);
        let entry = matches!(self.view, View::Initials { .. });
        let top = if entry { 145. } else { 78. };
        let rect = rounded(296., top, 608., 800. - 2. * top, 29.);
        c.fill(&rect, DARK, 255);
        c.stroke(&rect, 2., MINT, 176);
        let caption = if paused {
            format!("PAUSED   ·   {title}")
        } else {
            title.to_owned()
        };
        c.text(text, &caption, 600., top + 36., 15., MINT, 3.0);
        match &self.view {
            View::Initials { row, cursor } => {
                c.text(text, "NEW HIGH SCORE", 600., 225., 32., PAPER, 2.);
                c.text(
                    text,
                    &if self.fastest {
                        format!(
                            "RANK {:02}     ·     {}",
                            self.rank(row.points) + 1,
                            crate::canvas::timer(row.points)
                        )
                    } else {
                        format!(
                            "RANK {:02}     ·     {:06} POINTS",
                            self.rank(row.points) + 1,
                            row.points
                        )
                    },
                    600.,
                    269.,
                    18.,
                    GOLD,
                    2.,
                );
                if let Some(seconds) = row.seconds {
                    c.text(
                        text,
                        &format!("TIME   {}", crate::canvas::timer(seconds)),
                        600.,
                        308.,
                        18.,
                        MINT,
                        1.,
                    );
                }
                for i in 0..3 {
                    let x = 494. + i as f32 * 106.;
                    let hot = i == *cursor;
                    let col = if hot { MINT } else { MUTED };
                    let rect = rounded(x - 44., 347., 88., 84., 12.);
                    c.fill(&rect, if hot { MINT } else { 0x213359 }, 255);
                    c.text(
                        text,
                        &(row.initials[i] as char).to_string(),
                        x,
                        389.,
                        50.,
                        if hot { DARK } else { PAPER },
                        0.,
                    );
                    for d in [-1., 1.] {
                        let y = 389. + 65. * d;
                        c.line(
                            &[
                                (x - 10., y - d * 4.),
                                (x, y + d * 4.),
                                (x + 10., y - d * 4.),
                            ],
                            3.,
                            col,
                            255,
                        );
                    }
                }
                c.text(
                    text,
                    prompts.choose(
                        "Type to replace   ·   ← → select   ·   ↑ ↓ change",
                        "D-pad left / right to select   ·   up / down to change",
                        "Tap the arrows to change each letter",
                    ),
                    600.,
                    500.,
                    16.,
                    MUTED,
                    0.,
                );
                button(
                    c,
                    555.,
                    prompts.choose("Save   ·   Return", "Save   ·   A", "Save"),
                );
                if prompts == crate::prompts::Prompts::Touch {
                    c.stroke(&rounded(536., 599., 128., 32., 12.), 1.5, MINT, 220);
                }
                c.text(
                    text,
                    prompts.choose("Skip   ·   Esc", "Skip   ·   B", "Skip"),
                    600.,
                    615.,
                    16.,
                    MUTED,
                    0.,
                );
            }
            View::Closed if !paused => {}
            _ => {
                let selected = if let View::Table(i) = self.view {
                    i
                } else {
                    None
                };
                c.text(
                    text,
                    if self.fastest {
                        "FASTEST TIMES"
                    } else {
                        "HIGH SCORES"
                    },
                    600.,
                    157.,
                    33.,
                    PAPER,
                    3.,
                );
                let (rank, name, level) = if self.fastest {
                    (400., 600., 0.)
                } else {
                    (372., 468., 564.)
                };
                let time = 664.;
                for (x, s) in [
                    (rank, "RANK"),
                    (name, "NAME"),
                    (level, stage),
                    (790., if self.fastest { "TIME" } else { "SCORE" }),
                ] {
                    if x == 0. {
                        continue;
                    }
                    c.text(text, s, x, 211., 13., MINT, 2.);
                }
                if !self.fastest {
                    c.text(text, "TIME", time, 211., 13., MINT, 2.);
                }
                for i in 0..LIMIT {
                    let y = 249. + 39. * i as f32;
                    let hot = Some(i) == selected;
                    if hot || i % 2 == 0 {
                        c.fill(
                            &rounded(331., y - 18., 538., 36., 9.),
                            if hot { 0x1a655f } else { 0x172648 },
                            255,
                        );
                    }
                    let col = if i < 3 { GOLD } else { PAPER };
                    c.text(text, &format!("{:02}", i + 1), rank, y, 17., col, 1.);
                    if !self.fastest {
                        let duration = self
                            .rows
                            .get(i)
                            .and_then(|r| r.seconds)
                            .map(crate::canvas::timer)
                            .unwrap_or_else(|| "—".into());
                        let tint = if i < self.rows.len() { col } else { 0x536889 };
                        c.text(text, &duration, time, y, 17., tint, 0.);
                    }
                    if let Some(r) = self.rows.get(i) {
                        c.text(text, r.name(), name, y, 20., col, 3.);
                        if self.fastest {
                            c.text(text, &crate::canvas::timer(r.points), 790., y, 18., col, 1.);
                            continue;
                        }
                        c.text(text, &format!("{:02}", r.stage), level, y, 18., col, 1.);
                        c.text(text, &format!("{:06}", r.points), 790., y, 18., col, 1.);
                    } else {
                        for x in [name, level, 790.] {
                            if x == 0. {
                                continue;
                            }
                            c.text(text, "—", x, y, 16., 0x536889, 0.);
                        }
                    }
                }
                if paused {
                    use crate::pause::{QUIT, RESUME, WIDTH};
                    for ((x, y), label, bg, fg) in [
                        (RESUME, "Resume", MINT, DARK),
                        (QUIT, "Quit Game", 0x49243e, 0xffc4bd),
                    ] {
                        let rect = rounded(x - WIDTH / 2., y - 23., WIDTH, 46., 14.);
                        c.fill(&rect, bg, 255);
                        c.stroke(&rect, 1., fg, 155);
                        c.text(text, label, x, y, 18., fg, 0.);
                    }
                } else {
                    button(
                        c,
                        669.,
                        prompts.choose("Back   ·   Esc", "Back   ·   B", "Back"),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;
    use winit::keyboard::NamedKey;
    const ENTER: Key = Key::Named(NamedKey::Enter);

    #[test]
    fn fastest_times_limit_to_ten_and_keep_earlier_ties() {
        let mut b = Board::parse("OLD 15 1\nNEW 15 1\nABC 9 1", true);
        for time in 16..25 {
            b.finish(time, 1);
            b.key(KeyCode::Enter, &ENTER);
        }
        assert_eq!(b.rows.len(), 10);
        assert_eq!(b.best(), 9);
        assert_eq!(b.rows[1].name(), "OLD");
        assert_eq!(b.rows[2].name(), "NEW");
        assert_eq!(b.rows.last().unwrap().points, 22);
        assert_eq!(Board::parse(&b.encode(), true).rows, b.rows);
    }

    #[test]
    fn timed_scores_keep_legacy_rows_and_rank_by_points() {
        let mut b = Board::decode("OLD 480 3");
        b.finish_with_time(500, 2, Some(87));
        b.key(KeyCode::Enter, &ENTER);
        let saved = b.encode();
        assert!(saved.ends_with(" 500 2 87\nOLD 480 3\n"));
        assert_eq!(Board::decode(&saved).rows, b.rows);
    }

    #[test]
    fn typing_uses_logical_letters_and_confirm_only_saves_once() {
        let mut b = Board::default();
        b.finish(480, 3);
        for s in ["l", "!", "m", "p"] {
            b.key(KeyCode::KeyA, &Key::Character(s.into()));
        }
        assert!(b.pending_save.is_none());
        b.key(KeyCode::Enter, &ENTER);
        assert!(matches!(b.view, View::Table(Some(0))));
        assert_eq!(b.encode(), "LMP 480 3\n");
        assert_eq!(b.pending_save, Some(*b"LMP"));
        b.key(KeyCode::Enter, &ENTER);
        assert!(!b.visible());
        assert_eq!(Board::decode(&b.encode()).rows, b.rows);
    }
    #[test]
    fn confirmed_initials_follow_the_player_across_tables() {
        let mut first = Board::load("first.txt");
        let mut second = Board::load("second.txt");
        storage::save(INITIALS_FILE, "A?X").unwrap();
        assert_eq!(default_initials(), *b"AAA");
        first.finish(300, 1);
        for letter in ["a", "c", "e"] {
            first.key(KeyCode::KeyA, &Key::Character(letter.into()));
        }
        first.confirm();
        first.persist("first.txt");
        second.finish(200, 1);
        second.confirm();
        second.persist("second.txt");
        assert_eq!(Board::load("second.txt").encode(), "ACE 200 1\n");

        second.finish(400, 2);
        second.key(KeyCode::KeyB, &Key::Character("b".into()));
        second.key(KeyCode::Escape, &ENTER);
        second.persist("second.txt");
        assert_eq!(default_initials(), *b"ACE");

        second.finish(500, 3);
        second.key(KeyCode::KeyB, &Key::Character("b".into()));
        second.click(vec2(600., 555.));
        second.persist("second.txt");
        assert_eq!(default_initials(), *b"BCE");
        assert_eq!(Board::load("first.txt").encode(), "ACE 300 1\n");
    }

    #[test]
    fn arrows_and_mouse_wrap_and_escape_skips() {
        let mut b = Board::default();
        b.finish(400, 1);
        b.key(KeyCode::ArrowDown, &ENTER);
        b.key(KeyCode::ArrowRight, &ENTER);
        b.key(KeyCode::ArrowUp, &ENTER);
        b.click(vec2(706., 320.));
        b.click(vec2(600., 555.));
        assert_eq!(b.encode(), "ZBB 400 1\n");
        b.click(vec2(600., 669.));
        b.finish(900, 5);
        b.key(KeyCode::Escape, &ENTER);
        assert!(!b.visible());
        assert_eq!(b.best(), 400);
    }
    #[test]
    fn top_ten_preserves_earlier_ties_and_ignores_invalid_saves() {
        let mut b = Board::decode("xyz 600 0\nACE 100 1\nYOU 100 3\nBAD 0 1\nFOO 500\n");
        assert_eq!(b.rows.len(), 2);
        for i in 2..=9 {
            b.finish(i * 100, i);
            b.confirm();
        }
        assert_eq!(b.rows.len(), 10);
        assert_eq!(b.best(), 900);
        assert_eq!(b.rows[8].name(), "ACE");
        b.confirm();
        b.finish(100, 4);
        assert!(!b.visible());
        b.finish(150, 2);
        b.confirm();
        assert_eq!(b.rows.len(), 10);
        assert_eq!(b.rows[9].name(), "ACE");
        assert_eq!(b.rows[8].points, 150);
    }
}
