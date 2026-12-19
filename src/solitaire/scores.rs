use crate::solitaire::theme::Theme;
use std::{cmp::Reverse, fmt::Write};

const LIMIT: usize = 10;
const WIN_POINTS: u32 = 52 * 10 + 21 * 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub seconds: u32,
    pub moves: usize,
    pub theme: Theme,
}

impl Entry {
    fn parse(line: &str) -> Option<(bool, Self)> {
        let mut fields = line.split_whitespace();
        let draw_three = match fields.next()? {
            "1" => false,
            "3" => true,
            _ => return None,
        };
        let entry = Self {
            seconds: fields.next()?.parse().ok()?,
            moves: fields.next()?.parse().ok()?,
            theme: Theme::parse(fields.next()?)?,
        };
        (entry.moves > 0 && fields.next().is_none()).then_some((draw_three, entry))
    }

    pub fn points(self) -> u32 {
        WIN_POINTS + 600u32.saturating_sub(self.seconds)
    }

    fn key(self) -> (Reverse<u32>, usize, u32) {
        (Reverse(self.points()), self.moves, self.seconds)
    }
}

#[derive(Default)]
pub struct HighScores {
    tables: [Vec<Entry>; 2],
    pub pending_save: bool,
}

impl HighScores {
    pub fn entries(&self, draw_three: bool) -> &[Entry] {
        &self.tables[draw_three as usize]
    }

    pub fn record(&mut self, draw_three: bool, entry: Entry) -> Option<usize> {
        let table = &mut self.tables[draw_three as usize];
        let index = table.partition_point(|existing| existing.key() <= entry.key());
        if index >= LIMIT {
            return None;
        }
        table.insert(index, entry);
        table.truncate(LIMIT);
        self.pending_save = true;
        Some(index + 1)
    }

    pub fn encode(&self) -> String {
        let mut text = String::new();
        for draw_three in [false, true] {
            let draw = if draw_three { 3 } else { 1 };
            for e in self.entries(draw_three) {
                writeln!(text, "{draw} {} {} {}", e.seconds, e.moves, e.theme.name()).unwrap();
            }
        }
        text
    }

    pub fn decode(text: &str) -> Self {
        let mut scores = Self::default();
        for (draw_three, entry) in text.lines().filter_map(Entry::parse) {
            scores.record(draw_three, entry);
        }
        scores.pending_save = false;
        scores
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(seconds: u32, moves: usize) -> Entry {
        Entry {
            seconds,
            moves,
            theme: Theme::Winter,
        }
    }

    #[test]
    fn ranks_by_points_then_moves_then_time() {
        assert_eq!(entry(240, 120).points(), 985);
        assert_eq!(entry(600, 120).points(), 625);
        assert_eq!(entry(900, 120).points(), 625);
        let mut scores = HighScores::default();
        for (seconds, moves) in [(800, 110), (600, 120), (700, 110), (300, 125)] {
            scores.record(false, entry(seconds, moves));
        }
        assert_eq!(
            scores.entries(false),
            &[
                entry(300, 125),
                entry(700, 110),
                entry(800, 110),
                entry(600, 120)
            ]
        );
    }

    #[test]
    fn keeps_ten_per_draw_and_recovers_valid_rows() {
        let mut scores = HighScores::default();
        for seconds in (100..115).rev() {
            assert_eq!(scores.record(false, entry(seconds, 120)), Some(1));
        }
        assert_eq!(scores.record(false, entry(109, 120)), None);
        assert_eq!(scores.record(true, entry(500, 115)), Some(1));
        assert!(scores.pending_save);
        let saved = format!(
            "broken\n2 50 100 Boats\n{}3 500 0 Day\n1 12 3",
            scores.encode()
        );
        let loaded = HighScores::decode(&saved);
        assert!(!loaded.pending_save);
        assert_eq!(loaded.entries(false).len(), 10);
        assert_eq!(loaded.entries(false)[9], entry(109, 120));
        assert_eq!(loaded.entries(true), &[entry(500, 115)]);
        assert_eq!(loaded.encode(), scores.encode());
    }
}
