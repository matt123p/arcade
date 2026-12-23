#[derive(Clone, Copy, Default)]
pub struct Cell {
    pub mine: bool,
    pub open: bool,
    pub flagged: bool,
    pub clue: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Won,
    Lost(usize),
}

pub struct Board {
    pub cols: usize,
    pub rows: usize,
    pub mines: usize,
    pub cells: Vec<Cell>,
    pub phase: Phase,
    pub flags: usize,
    remaining: usize,
    seed: u64,
}

impl Board {
    pub fn new(level: usize, seed: u64) -> Self {
        let (cols, rows, mines) = [(9, 9, 10), (16, 16, 40), (30, 16, 99)][level];
        Self {
            cols,
            rows,
            mines,
            cells: vec![Cell::default(); cols * rows],
            phase: Phase::Ready,
            flags: 0,
            remaining: cols * rows - mines,
            seed,
        }
    }

    pub(super) fn neighbors(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let (x, y, w) = (i % self.cols, i / self.cols, self.cols);
        (y.saturating_sub(1)..=(y + 1).min(self.rows - 1))
            .flat_map(move |r| (x.saturating_sub(1)..=(x + 1).min(w - 1)).map(move |c| r * w + c))
            .filter(move |&n| n != i)
    }

    fn plant(&mut self, first: usize) {
        let mut sites: Vec<_> = (0..self.cells.len())
            .filter(|&i| {
                (i % self.cols).abs_diff(first % self.cols) > 1
                    || (i / self.cols).abs_diff(first / self.cols) > 1
            })
            .collect();
        fastrand::Rng::with_seed(self.seed).shuffle(&mut sites);
        for &i in &sites[..self.mines] {
            self.cells[i].mine = true;
            for n in self.neighbors(i) {
                self.cells[n].clue += 1;
            }
        }
        self.phase = Phase::Playing;
    }

    pub fn active(&self) -> bool {
        matches!(self.phase, Phase::Ready | Phase::Playing)
    }

    pub fn mark(&mut self, i: usize) -> bool {
        if !self.active() || self.cells[i].open {
            return false;
        }
        let cell = &mut self.cells[i];
        cell.flagged = !cell.flagged;
        if cell.flagged {
            self.flags += 1
        } else {
            self.flags -= 1
        }
        true
    }

    pub fn reveal(&mut self, i: usize) -> bool {
        if !self.active() || self.cells[i].flagged {
            return false;
        }
        if self.phase == Phase::Ready {
            self.plant(i);
        }
        let mut pending = vec![i];
        if self.cells[i].open {
            let flags = self.neighbors(i).filter(|&n| self.cells[n].flagged).count();
            if flags != self.cells[i].clue as usize {
                return false;
            }
            pending.extend(self.neighbors(i));
        }
        let before = self.remaining;
        while let Some(n) = pending.pop() {
            let cell = &mut self.cells[n];
            if cell.open || cell.flagged {
                continue;
            }
            if cell.mine {
                self.phase = Phase::Lost(n);
                return true;
            }
            cell.open = true;
            self.remaining -= 1;
            if cell.clue == 0 {
                pending.extend(self.neighbors(n));
            }
        }
        if self.remaining == 0 {
            self.phase = Phase::Won;
            for c in &mut self.cells {
                c.flagged = c.mine;
            }
            self.flags = self.mines;
        }
        self.remaining != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_and_clues_are_safe_at_every_edge() {
        for level in 0..3 {
            let mut b = Board::new(level, 17);
            let len = b.cells.len();
            for first in [0, b.cols - 1, len / 2, len - b.cols, len - 1] {
                b = Board::new(level, first as u64);
                assert!(b.reveal(first));
                assert_eq!(b.cells[first].clue, 0);
                assert!(b.neighbors(first).all(|n| b.cells[n].open));
                assert_eq!(b.cells.iter().filter(|c| c.mine).count(), b.mines);
                for (i, c) in b.cells.iter().enumerate() {
                    assert_eq!(
                        c.clue as usize,
                        b.neighbors(i).filter(|&n| b.cells[n].mine).count()
                    );
                }
            }
        }
    }

    #[test]
    fn flags_block_flood_and_last_safe_cell_wins() {
        let mut b = Board::new(0, 48);
        b.mark(1);
        assert!(!b.reveal(1));
        assert_eq!(b.phase, Phase::Ready);
        b.reveal(0);
        for i in 2..b.cells.len() {
            if !b.cells[i].mine && !b.cells[i].open {
                b.reveal(i);
            }
        }
        assert!(!b.cells[1].open);
        assert!(b.mark(1) && b.reveal(1));
        assert_eq!(b.phase, Phase::Won);
        assert_eq!(b.flags, 10);
        assert!(!b.mark(1) && !b.reveal(2));
    }

    #[test]
    fn opening_a_number_requires_matching_flags_and_can_detonate() {
        for correct in [true, false] {
            let mut b = Board::new(0, 1);
            b.plant(80);
            let i = (0..81)
                .find(|&n| !b.cells[n].mine && b.cells[n].clue == 1)
                .unwrap();
            b.reveal(i);
            assert!(!b.reveal(i));
            let mine = b.neighbors(i).find(|&n| b.cells[n].mine).unwrap();
            let other = b.neighbors(i).find(|&n| n != mine).unwrap();
            b.mark(if correct { mine } else { other });
            assert!(b.reveal(i));
            if correct {
                assert!(b.cells[other].open);
            } else {
                assert_eq!(b.phase, Phase::Lost(mine));
                assert!(!b.mark(other));
            }
        }
    }
}
