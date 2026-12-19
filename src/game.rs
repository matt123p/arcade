//! Configurable Klondike. All piles are stored bottom first.
use Pile::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Passes {
    One,
    Three,
    #[default]
    Unlimited,
}

impl Passes {
    pub fn limit(self) -> Option<u8> {
        match self {
            Self::One => Some(1),
            Self::Three => Some(3),
            Self::Unlimited => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rules {
    pub draw_three: bool,
    pub passes: Passes,
    pub any_card: bool,
    pub lock_foundations: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Card(pub u8);

impl Card {
    pub fn rank(self) -> u8 {
        self.0 % 13 + 1
    }
    pub fn suit(self) -> usize {
        self.0 as usize / 13
    }
    pub fn red(self) -> bool {
        self.suit() % 2 == 1
    }
    pub fn label(self) -> &'static str {
        [
            "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",
        ][self.0 as usize % 13]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pile {
    Stock,
    Waste,
    Home(usize),
    Column(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pick {
    pub pile: Pile,
    pub index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Draw,
    Move(Pick, Pile),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Board {
    pub rules: Rules,
    pub recycles: u8,
    pub stock: Vec<Card>,
    pub waste: Vec<Card>,
    pub homes: [Vec<Card>; 4],
    pub columns: [Vec<Card>; 7],
    pub hidden: [usize; 7],
}

impl Board {
    pub fn deal(seed: u64, rules: Rules) -> Self {
        let mut board = Self {
            rules,
            stock: (0..52).map(Card).collect(),
            ..Self::default()
        };
        fastrand::Rng::with_seed(seed).shuffle(&mut board.stock);
        for row in 0..7 {
            for i in row..7 {
                board.columns[i].push(board.stock.pop().unwrap());
                board.hidden[i] = row;
            }
        }
        board
    }

    fn pile_mut(&mut self, pile: Pile) -> &mut Vec<Card> {
        match pile {
            Stock => &mut self.stock,
            Waste => &mut self.waste,
            Home(i) => &mut self.homes[i],
            Column(i) => &mut self.columns[i],
        }
    }

    pub fn pile(&self, pile: Pile) -> &[Card] {
        match pile {
            Stock => &self.stock,
            Waste => &self.waste,
            Home(i) => &self.homes[i],
            Column(i) => &self.columns[i],
        }
    }

    pub fn selectable(&self, pick: Pick) -> bool {
        let len = self.pile(pick.pile).len();
        pick.index < len
            && match pick.pile {
                Stock => false,
                Waste => pick.index + 1 == len,
                Home(_) => !self.rules.lock_foundations && pick.index + 1 == len,
                Column(i) => pick.index >= self.hidden[i],
            }
    }

    pub fn legal(&self, from: Pick, to: Pile) -> bool {
        if from.pile == to || !self.selectable(from) {
            return false;
        }
        let cards = self.pile(from.pile);
        let card = cards[from.index];
        match to {
            Stock | Waste => false,
            Home(i) => {
                from.index + 1 == cards.len()
                    && card.suit() == i
                    && card.rank() as usize == self.homes[i].len() + 1
            }
            Column(i) => match self.columns[i].last() {
                Some(top) => top.red() != card.red() && top.rank() == card.rank() + 1,
                None => self.rules.any_card || card.rank() == 13,
            },
        }
    }

    pub fn can_draw(&self) -> bool {
        !self.stock.is_empty()
            || (!self.waste.is_empty()
                && self
                    .rules
                    .passes
                    .limit()
                    .is_none_or(|limit| self.recycles + 1 < limit))
    }

    pub fn play(&mut self, action: Action) -> bool {
        match action {
            Action::Draw => {
                if !self.can_draw() {
                    return false;
                }
                if self.stock.is_empty() {
                    if self.rules.passes != Passes::Unlimited {
                        self.recycles += 1;
                    }
                    std::mem::swap(&mut self.stock, &mut self.waste);
                    self.stock.reverse();
                } else {
                    let count = if self.rules.draw_three { 3 } else { 1 };
                    let start = self.stock.len().saturating_sub(count);
                    self.waste.extend(self.stock.drain(start..).rev());
                }
            }
            Action::Move(from, to) => {
                if !self.legal(from, to) {
                    return false;
                }
                let cards = self.pile_mut(from.pile).split_off(from.index);
                self.pile_mut(to).extend(cards);
                if let Column(i) = from.pile {
                    self.hidden[i] = self.hidden[i].min(self.columns[i].len().saturating_sub(1));
                }
            }
        }
        true
    }

    pub fn progress(&self) -> usize {
        self.homes.iter().map(Vec::len).sum()
    }

    pub fn finishable(&self) -> bool {
        self.hidden == [0; 7]
            && self.stock.is_empty()
            && self.waste.is_empty()
            && self.progress() < 52
    }

    pub fn foundation_move(&self) -> Option<Action> {
        (0..7).map(Column).chain([Waste]).find_map(|pile| {
            let index = self.pile(pile).len().checked_sub(1)?;
            let from = Pick { pile, index };
            let to = Home(self.pile(pile)[index].suit());
            self.legal(from, to).then_some(Action::Move(from, to))
        })
    }

    // Prefer exposing cards. Avoid shuttling the same run between equivalent columns.
    pub fn hint(&self) -> Option<Action> {
        if let Some(action) = self.foundation_move() {
            return Some(action);
        }
        let mut best = None;
        let mut priority = 0;
        for pile in (0..7).map(Column).chain([Waste]) {
            let cards = self.pile(pile);
            let start = match pile {
                Column(i) => self.hidden[i],
                _ => cards.len().saturating_sub(1),
            };
            for index in start..cards.len() {
                let pick = Pick { pile, index };
                let score = if pile == Waste {
                    3
                } else if index == start && index > 0 {
                    4 + index
                } else if index == 0 && cards[0].rank() != 13 {
                    2
                } else if index > 0
                    && self.homes[cards[index - 1].suit()].len() + 1
                        == cards[index - 1].rank() as usize
                {
                    1
                } else {
                    continue;
                };
                if score <= priority {
                    continue;
                }
                if let Some(to) = (0..7).map(Column).find(|&to| {
                    self.legal(pick, to)
                        && (pile == Waste || index > 0 || !self.pile(to).is_empty())
                }) {
                    best = Some(Action::Move(pick, to));
                    priority = score;
                }
            }
        }
        best.or_else(|| self.can_draw().then_some(Action::Draw))
    }
}

// Verify a complete route to victory before offering a shuffled deal.
pub fn winning_deal(mut seed: u64, rules: Rules) -> (u64, Board) {
    loop {
        let mut board = Board::deal(seed, rules);
        let mut draws = 0;
        for _ in 0..250 {
            let Some(action) = board.hint() else { break };
            if action == Action::Draw {
                draws += 1;
                if draws > board.waste.len() + board.stock.len() + 1 {
                    break;
                }
            } else {
                draws = 0;
            }
            board.play(action);
            if board.progress() == 52 {
                return (seed, Board::deal(seed, rules));
            }
        }
        seed = seed.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_rule_combination_has_a_verified_solution() {
        for draw_three in [false, true] {
            for passes in [Passes::One, Passes::Three, Passes::Unlimited] {
                for any_card in [false, true] {
                    for lock_foundations in [false, true] {
                        let rules = Rules {
                            draw_three,
                            passes,
                            any_card,
                            lock_foundations,
                        };
                        let (_, mut board) = winning_deal(1, rules);
                        assert_eq!(board.rules, rules);
                        for _ in 0..250 {
                            let Some(action) = board.hint() else {
                                break;
                            };
                            assert!(board.play(action));
                        }
                        assert_eq!(board.progress(), 52, "{rules:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn draw_three_keeps_order_and_stops_at_end_of_pass() {
        let mut b = Board {
            rules: Rules {
                draw_three: true,
                passes: Passes::One,
                ..Rules::default()
            },
            stock: (1..=5).map(Card).collect(),
            ..Board::default()
        };
        assert!(b.play(Action::Draw));
        assert_eq!(b.waste, [Card(5), Card(4), Card(3)]);
        assert!(!b.selectable(Pick {
            pile: Waste,
            index: 1
        }));
        assert!(b.selectable(Pick {
            pile: Waste,
            index: 2
        }));
        assert!(b.play(Action::Draw));
        assert_eq!(b.waste, [Card(5), Card(4), Card(3), Card(2), Card(1)]);
        assert!(!b.play(Action::Draw));
        assert_eq!(b.hint(), None);
    }

    #[test]
    fn lock_and_empty_column_rules_apply_to_moves() {
        let mut b = Board::default();
        b.homes[0].push(Card(0));
        b.columns[0].push(Card(14));
        let ace = Pick {
            pile: Home(0),
            index: 0,
        };
        assert!(b.legal(ace, Column(0)));
        b.rules.lock_foundations = true;
        assert!(!b.play(Action::Move(ace, Column(0))));
        let two = Pick {
            pile: Column(0),
            index: 0,
        };
        assert!(!b.legal(two, Column(1)));
        b.rules.any_card = true;
        assert!(b.play(Action::Move(two, Column(1))));
        assert_eq!(b.hint(), None);
    }

    #[test]
    fn deals_are_winnable() {
        for seed in [1, 4242, 12657, 85256, 998288] {
            let (number, mut b) = winning_deal(seed, Rules::default());
            println!(
                "{number}: {:?}",
                b.columns.each_ref().map(|c| c.last().unwrap().0)
            );
            assert_eq!(b.hidden, [0, 1, 2, 3, 4, 5, 6]);
            assert_eq!(b.stock.len(), 24);
            for _ in 0..250 {
                let Some(a) = b.hint() else { break };
                assert!(b.play(a));
                for (i, col) in b.columns.iter().enumerate() {
                    for pair in col[b.hidden[i]..].windows(2) {
                        assert_ne!(pair[0].red(), pair[1].red());
                        assert_eq!(pair[0].rank(), pair[1].rank() + 1);
                    }
                }
            }
            assert_eq!(b.progress(), 52);
        }
    }
    #[test]
    fn recycle_preserves_order() {
        let mut b = Board::deal(12, Rules::default());
        let original = b.clone();
        for _ in 0..25 {
            assert!(b.play(Action::Draw));
        }
        assert_eq!(b, original);
    }
    #[test]
    fn moving_runs_and_revealing() {
        let mut b = Board::default();
        b.columns[0] = vec![Card(2), Card(12), Card(24)];
        b.hidden[0] = 1;
        assert!(!b.play(Action::Move(
            Pick {
                pile: Column(0),
                index: 0
            },
            Column(1)
        )));
        let from = Pick {
            pile: Column(0),
            index: 1,
        };
        assert!(!b.play(Action::Move(from, Home(0))));
        assert!(b.play(Action::Move(from, Column(1))));
        assert_eq!(b.hidden[0], 0);
        assert_eq!(b.columns[1], [Card(12), Card(24)]);
    }
    #[test]
    fn matching_suit_and_color_rules() {
        let mut b = Board::default();
        b.waste.push(Card(13));
        b.columns[0].push(Card(40));
        b.columns[1].push(Card(1));
        let from = Pick {
            pile: Waste,
            index: 0,
        };
        assert!(!b.legal(from, Column(0)));
        assert!(b.legal(from, Column(1)));
        assert!(!b.legal(from, Home(0)));
        assert!(b.play(Action::Move(from, Home(1))));
        assert!(b.play(Action::Move(
            Pick {
                pile: Home(1),
                index: 0
            },
            Column(1)
        )));
    }
}
