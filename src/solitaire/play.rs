use crate::render::*;
use crate::solitaire::{
    game::{Pile::*, *},
    scores::{Entry, HighScores},
    theme::{Appearance, Theme},
};
use glam::{Vec2, vec2};
use std::f32::consts::PI;

pub const PILES: [Pile; 13] = [
    Stock,
    Waste,
    Home(0),
    Home(1),
    Home(2),
    Home(3),
    Column(0),
    Column(1),
    Column(2),
    Column(3),
    Column(4),
    Column(5),
    Column(6),
];
pub const FIRST: u64 = 1;

pub fn slot(pile: Pile) -> Vec2 {
    let (i, y) = match pile {
        Stock => (0, 207.),
        Waste => (1, 207.),
        Home(i) => (i + 3, 207.),
        Column(i) => (i, 414.),
    };
    vec2(144. + 152. * i as f32, y)
}

fn layout(b: &Board) -> [Pose; 52] {
    let mut a = [Pose::default(); 52];
    for pile in PILES {
        let cards = b.pile(pile);
        let mut xy = slot(pile);
        for (index, card) in cards.iter().enumerate() {
            let mut p = Pose {
                xy,
                z: 1. + THICK * index as f32,
                ..Default::default()
            };
            match pile {
                Stock => {
                    p.angle = PI;
                    p.z = 1. + index as f32 * 0.94;
                }
                Waste => {
                    p.xy.x += index.saturating_sub(cards.len().saturating_sub(3)) as f32 * 52.;
                    p.z = 1. + index as f32 * THICK;
                }
                Home(_) => {}
                Column(i) => {
                    let down = b.hidden[i];
                    let up = cards.len() - down - 1;
                    let closed = if up == 0 {
                        28.
                    } else {
                        ((192. - up as f32 * 29.) / down.max(1) as f32).clamp(10., 28.)
                    };
                    let open = ((192. - closed * down as f32) / up.max(1) as f32).min(39.);
                    if index < down {
                        p.angle = PI;
                        xy.y += closed;
                    } else {
                        xy.y += open;
                    }
                    xy.y += THICK * 0.394;
                }
            }
            a[card.0 as usize] = p;
        }
    }
    a
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modal {
    Paused,
    Settings(Rules),
    Scores(bool),
    Help,
    New,
    Restart,
    Won,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Arcade,
    Quit,
    Settings,
    Scores(bool),
    Modes,
    PickTheme(Theme),
    Motion,
    Choose(Rules),
    Defaults,
    Undo,
    Redo,
    Hint,
    Restart,
    New,
    Help,
    Sound,
    Finish,
    Cancel,
    Confirm,
}

#[derive(Clone, Copy)]
pub enum Sound {
    Deal,
    Slide,
    Home(usize),
    Win,
    Invalid,
}

#[derive(Clone, Copy)]
struct Tween {
    from: Pose,
    to: Pose,
    delay: f32,
    duration: f32,
    lift: f32,
}

impl Tween {
    fn at(self, time: f32) -> Pose {
        let t = ((time - self.delay) / self.duration).clamp(0., 1.);
        let arc = (PI * t).sin();
        let mut p = self.from.mix(self.to, t * t * (3. - 2. * t));
        p.z += arc * self.lift;
        p.roll += arc * 0.044 * (self.to.xy.x - self.from.xy.x).signum();
        p
    }
}

#[derive(Clone, Copy)]
struct Drag {
    from: Pick,
    start: Vec2,
    moved: bool,
}

pub struct Play {
    pub credit: crate::music::IntroCredit,
    pub return_to_arcade: bool,
    pub scores: HighScores,
    pub win_rank: Option<usize>,
    pub look: Appearance,
    pub draft: Appearance,
    pub modes_open: bool,
    back_time: f32,
    pub board: Board,
    pub seed: u64,
    history: Vec<(Board, Action)>,
    redo: Vec<(Board, Action)>,
    pub elapsed: f32,
    pub muted: bool,
    pub modal: Option<Modal>,
    pub mouse: Vec2,
    pub hover: Option<Button>,
    pub sounds: Vec<Sound>,
    pub auto: bool,
    pub notice: String,
    pub won_time: f32,
    pub dirty: bool,
    notice_left: f32,
    time: f32,
    duration: f32,
    tweens: [Tween; 52],
    hover_lift: [f32; 52],
    drag: Option<Drag>,
    selected: Option<Pick>,
    hint: Option<Action>,
    pressed: Option<Button>,
}

impl Play {
    pub fn new(seed: u64) -> Self {
        Self::with_rules(seed, Rules::default())
    }

    fn with_rules(seed: u64, rules: Rules) -> Self {
        let (seed, board) = winning_deal(seed, rules);
        let places = layout(&board);
        let mut tweens = places.map(|to| Tween {
            from: to,
            to,
            delay: 0.,
            duration: 0.01,
            lift: 0.,
        });
        let mut count = 0;
        for row in 0..7 {
            for i in row..7 {
                let id = board.columns[i][row].0 as usize;
                let from = Pose {
                    xy: slot(Stock),
                    z: 50. - count as f32,
                    angle: PI,
                    roll: 0.,
                };
                tweens[id] = Tween {
                    from,
                    to: places[id],
                    delay: count as f32 * 0.034,
                    duration: 0.36,
                    lift: 83.,
                };
                count += 1;
            }
        }
        Self {
            credit: Default::default(),
            return_to_arcade: false,
            scores: HighScores::default(),
            win_rank: None,
            look: Appearance::default(),
            draft: Appearance::default(),
            modes_open: false,
            back_time: 0.,
            board,
            seed,
            history: vec![],
            redo: vec![],
            elapsed: 0.,
            muted: false,
            modal: None,
            mouse: Vec2::splat(-500.),
            hover: None,
            sounds: vec![],
            auto: false,
            notice: String::new(),
            won_time: 0.,
            dirty: true,
            notice_left: 0.,
            time: 0.,
            duration: 1.3,
            tweens,
            hover_lift: [0.; 52],
            drag: None,
            selected: None,
            hint: None,
            pressed: None,
        }
    }

    pub fn moves(&self) -> usize {
        self.history.len()
    }

    fn result(&self) -> Entry {
        Entry {
            seconds: self.elapsed as u32,
            moves: self.moves(),
            theme: self.look.theme,
        }
    }

    pub fn score(&self) -> u32 {
        let progress = self.board.progress();
        if progress == 52 {
            self.result().points()
        } else {
            (progress * 10 + (21 - self.board.hidden.iter().sum::<usize>()) * 5) as u32
        }
    }

    pub fn enabled(&self, b: Button) -> bool {
        match b {
            Button::Defaults => {
                matches!(self.modal, Some(Modal::Settings(r)) if r != Rules::default())
            }
            Button::Choose(_) => matches!(self.modal, Some(Modal::Settings(_))),
            Button::PickTheme(_) | Button::Motion => {
                self.modes_open && matches!(self.modal, Some(Modal::Settings(_)))
            }
            Button::Undo | Button::Restart => !self.history.is_empty(),
            Button::Redo => !self.redo.is_empty(),
            _ => true,
        }
    }

    fn positions(&self) -> [Pose; 52] {
        let mut poses = self.tweens.map(|t| t.at(self.time));
        for (pose, lift) in poses.iter_mut().zip(self.hover_lift) {
            pose.z += lift * 9.;
            pose.angle += lift * 0.085;
            pose.roll -= lift * 0.014;
        }
        if let Some(d) = self.drag.filter(|d| d.moved) {
            for (i, card) in self.board.pile(d.from.pile)[d.from.index..]
                .iter()
                .enumerate()
            {
                let p = &mut poses[card.0 as usize];
                p.xy += self.mouse - d.start + vec2(0., 41.);
                p.z += 120. + i as f32 * 0.05;
                p.roll = 0.025;
            }
        }
        poses
    }

    fn transition(&mut self, poses: [Pose; 52]) {
        let dest = layout(&self.board);
        self.hover_lift.fill(0.);
        self.time = 0.;
        self.duration = 0.32;
        for (id, tween) in self.tweens.iter_mut().enumerate() {
            let from = poses[id];
            let to = dest[id];
            let flip = (from.angle - to.angle).abs() > 0.1;
            let far = from.xy.distance(to.xy) > 75.;
            let lift = if flip {
                80.
            } else if far {
                53.
            } else {
                0.
            };
            *tween = Tween {
                from,
                to,
                lift,
                delay: 0.,
                duration: if flip { 0.32 } else { 0.235 },
            };
        }
        self.clear();
        self.dirty = true;
    }

    fn clear(&mut self) {
        self.drag = None;
        self.selected = None;
        self.hint = None;
        self.pressed = None;
        if !self.notice.is_empty() {
            self.notice.clear();
            self.dirty = true;
        }
    }

    fn message(&mut self, text: &str) {
        self.notice = text.into();
        self.notice_left = 3.8;
        self.dirty = true;
    }

    fn play(&mut self, action: Action) {
        let poses = self.positions();
        let before = self.board.clone();
        if !self.board.play(action) {
            return;
        }
        self.redo.clear();
        self.history.push((before, action));
        self.transition(poses);
        self.sounds.push(match action {
            Action::Draw => Sound::Deal,
            Action::Move(_, Home(_)) => Sound::Home(self.board.progress()),
            _ => Sound::Slide,
        });
        self.check_win();
    }

    fn check_win(&mut self) {
        if self.board.progress() == 52 {
            self.win_rank = self
                .scores
                .record(self.board.rules.draw_three, self.result());
            self.modal = Some(Modal::Won);
            self.won_time = 0.;
            self.sounds.push(Sound::Win);
        }
    }

    fn live_preview(&self) -> bool {
        matches!(self.modal, Some(Modal::Settings(_))) && self.modes_open && self.draft.animate
    }

    pub fn animating_table(&self) -> bool {
        self.live_preview() || (self.look.animate && self.modal.is_none())
    }

    pub fn paused(&self) -> bool {
        self.modal == Some(Modal::Paused)
    }

    pub fn escape(&mut self) {
        if self.modal.is_some() {
            self.command(Button::Cancel);
        } else {
            self.clear();
            self.modal = Some(Modal::Paused);
            self.pointer(self.mouse);
            self.dirty = true;
        }
    }
    pub fn tick(&mut self, dt: f32) -> bool {
        if self.paused() {
            return self.dirty;
        }
        self.dirty |= self.credit.tick(dt);
        let mut redraw = self.time < self.duration;
        if self.animating_table() {
            let last = (self.back_time * 24.) as u32;
            self.back_time = (self.back_time + dt) % std::f32::consts::TAU;
            redraw |= last != (self.back_time * 24.) as u32;
        }
        self.time += dt;
        // Only lift the top card. Raising a buried card would hide the rest of its run.
        let hovered = if self.time >= self.duration
            && self.modal.is_none()
            && !self.auto
            && self.drag.is_none()
            && self.selected.is_none()
            && self.hint.is_none()
        {
            self.hit().and_then(|pick| {
                let group = self.board.pile(pick.pile);
                if pick.index + 1 == group.len() {
                    group.last().copied()
                } else {
                    None
                }
            })
        } else {
            None
        };
        let step = dt.min(0.035) * 7.;
        for (id, lift) in self.hover_lift.iter_mut().enumerate() {
            let goal = if hovered == Some(Card(id as u8)) {
                1.
            } else {
                0.
            };
            if *lift != goal {
                *lift += (goal - *lift).clamp(-step, step);
                redraw = true;
            }
        }
        if self.modal == Some(Modal::Won) && self.won_time < 5. {
            self.won_time += dt;
            redraw = true;
        }
        if self.modal.is_none() && self.moves() > 0 {
            let last = self.elapsed as u32;
            self.elapsed += dt;
            self.dirty |= last != self.elapsed as u32;
        }
        if self.notice_left > 0. {
            self.notice_left -= dt;
            if self.notice_left <= 0. {
                self.notice.clear();
                self.hint = None;
                self.dirty = true;
            }
        }
        // Keep the music muted until the last card has landed, even though
        // the win dialog opens as soon as the final move starts.
        if self.auto && self.time >= 0.24 {
            match self.board.foundation_move() {
                Some(action) if self.modal.is_none() => self.play(action),
                Some(_) => {} // Scores temporarily suspend the sequence.
                None => self.auto = false,
            }
        }
        redraw || self.dirty
    }

    pub fn command(&mut self, b: Button) {
        use Button::*;
        if !self.enabled(b) {
            return;
        }
        match (self.modal, b) {
            (Some(Modal::Paused), Quit) => {}
            (_, Quit) => return,
            (None, _) | (_, Confirm | Cancel) => {}
            (Some(Modal::Won | Modal::Scores(_)), Scores(_))
            | (Some(Modal::Won | Modal::Paused), Arcade) => {}
            (
                Some(Modal::Settings(_)),
                Settings | Modes | PickTheme(_) | Motion | Choose(_) | Defaults,
            ) => {}
            _ => return,
        }
        if !matches!(b, Scores(_)) && !matches!(self.modal, Some(Modal::Scores(_) | Modal::Paused))
        {
            self.auto = false;
        }
        self.clear();
        self.dirty = true;
        match b {
            Quit => {
                self.deal(fastrand::u64(..), self.board.rules);
                self.return_to_arcade = true;
            }
            Arcade => self.return_to_arcade = true,
            Scores(draw_three) => self.modal = Some(Modal::Scores(draw_three)),
            Settings | Modes => {
                if self.modal.is_none() {
                    self.draft = self.look;
                    self.modal = Some(Modal::Settings(self.board.rules));
                }
                self.modes_open = b == Modes;
            }
            PickTheme(theme) => self.draft.theme = theme,
            Motion => self.draft.animate = !self.draft.animate,
            Choose(rules) => self.modal = Some(Modal::Settings(rules)),
            Defaults => self.modal = Some(Modal::Settings(Rules::default())),
            Undo => {
                if let Some((prev, action)) = self.history.pop() {
                    let poses = self.positions();
                    self.redo
                        .push((std::mem::replace(&mut self.board, prev), action));
                    self.transition(poses);
                    self.sounds.push(crate::solitaire::play::Sound::Slide);
                }
            }
            Redo => {
                if let Some((next, action)) = self.redo.pop() {
                    let poses = self.positions();
                    self.history
                        .push((std::mem::replace(&mut self.board, next), action));
                    self.transition(poses);
                    self.check_win();
                }
            }
            Hint => {
                self.hint = self.board.hint();
                // A draw suggestion should lead to a move within one pass of the stock.
                if self.hint == Some(Action::Draw) {
                    let mut probe = self.board.clone();
                    let useful = (0..=probe.stock.len() + probe.waste.len()).any(|_| {
                        probe.play(Action::Draw) && matches!(probe.hint(), Some(Action::Move(..)))
                    });
                    if !useful {
                        self.hint = None;
                    }
                }
                let msg = match self.hint {
                    Some(Action::Draw) if self.board.stock.is_empty() => {
                        "Select the empty stock to turn the waste pile over."
                    }
                    Some(Action::Draw) if self.board.rules.draw_three => {
                        "Draw the next group from the stock."
                    }
                    Some(Action::Draw) => "Draw a card from the stock.",
                    Some(Action::Move(_, Home(_))) => {
                        "Move the gold card to the highlighted foundation."
                    }
                    Some(Action::Move(_, _)) => "Move the gold card to the mint outline.",
                    None if self.board.rules.lock_foundations => {
                        "Try undoing a move or restarting this deal."
                    }
                    None => "Try undoing a move or bringing a card back from a foundation.",
                };
                self.message(msg);
            }
            Restart => self.modal = Some(Modal::Restart),
            New => {
                if self.moves() == 0 {
                    self.deal(fastrand::u64(..), self.board.rules);
                } else {
                    self.modal = Some(Modal::New);
                }
            }
            Help => self.modal = Some(Modal::Help),
            Sound => self.muted = !self.muted,
            Finish => self.auto = self.board.finishable(),
            Cancel | Confirm if matches!(self.modal, Some(Modal::Scores(_))) => {
                self.modal = (self.board.progress() == 52).then_some(Modal::Won);
            }
            Cancel => {
                if self.modal != Some(Modal::Won) {
                    self.modal = None;
                }
            }
            Confirm => match self.modal {
                Some(Modal::Settings(rules)) => {
                    self.look = self.draft;
                    self.modal = None;
                    if rules != self.board.rules {
                        self.deal(fastrand::u64(..), rules);
                    }
                }
                Some(Modal::New | Modal::Won) => self.deal(fastrand::u64(..), self.board.rules),
                Some(Modal::Restart) => self.deal(self.seed, self.board.rules),
                _ => self.modal = None,
            },
        }
        self.pointer(self.mouse);
    }

    fn deal(&mut self, seed: u64, rules: Rules) {
        let mut next = Self::with_rules(seed, rules);
        next.scores = std::mem::take(&mut self.scores);
        next.credit = self.credit;
        next.look = self.look;
        next.muted = self.muted;
        next.mouse = self.mouse;
        *self = next;
    }

    fn hit(&self) -> Option<Pick> {
        let inside = |center: Vec2| {
            (self.mouse - center)
                .abs()
                .cmple(vec2(WIDTH, HEIGHT) * 0.5)
                .all()
        };
        for pile in PILES {
            let cards = self.board.pile(pile);
            for (index, card) in cards.iter().enumerate().rev() {
                if inside(self.tweens[card.0 as usize].to.center()) {
                    return Some(Pick { pile, index });
                }
            }
            if cards.is_empty() && inside(slot(pile)) {
                return Some(Pick { pile, index: 0 });
            }
        }
        None
    }

    pub fn pointer(&mut self, xy: Vec2) {
        self.mouse = xy;
        let hover = crate::solitaire::ui::button_at(self, xy);
        if self.hover != hover {
            self.hover = hover;
            self.dirty = true;
        }
        if let Some(d) = &mut self.drag {
            d.moved |= d.start.distance(xy) > 5.;
        }
    }

    pub fn interactive(&self) -> bool {
        self.hover.is_some()
            || (self.modal.is_none()
                && self.hit().is_some_and(|p| {
                    (p.pile == Stock && self.board.can_draw())
                        || self.board.selectable(p)
                        || self.selected.is_some_and(|s| self.board.legal(s, p.pile))
                }))
    }

    pub fn down(&mut self, right: bool) {
        self.pressed = self.hover;
        if self.pressed.is_some() || self.modal.is_some() || self.auto {
            return;
        }
        let Some(pick) = self.hit() else {
            self.clear();
            return;
        };
        if self.duration > 1. {
            self.time = self.duration;
        }
        if pick.pile == Stock {
            self.draw();
            return;
        }
        let prev = self.selected;
        self.clear();
        if let Some(from) = prev
            && self.board.legal(from, pick.pile)
        {
            self.play(Action::Move(from, pick.pile));
            return;
        }
        if !self.board.selectable(pick) {
            return;
        }
        if right || prev == Some(pick) {
            let card = self.board.pile(pick.pile)[pick.index];
            let to = Home(card.suit());
            if self.board.legal(pick, to) {
                self.play(Action::Move(pick, to));
            }
            return;
        }
        self.selected = Some(pick);
        self.drag = Some(Drag {
            from: pick,
            start: self.mouse,
            moved: false,
        });
    }

    fn drop_target(&self, from: Pick) -> Option<Pile> {
        let card = self.board.pile(from.pile)[from.index];
        let pos = self.positions()[card.0 as usize].center();
        let mut best = None;
        let mut distance = 100.;
        for to in PILES {
            if !self.board.legal(from, to) {
                continue;
            }
            let center = self
                .board
                .pile(to)
                .last()
                .map(|c| self.tweens[c.0 as usize].to.center())
                .unwrap_or(slot(to));
            let d = (pos - center).length().min((self.mouse - center).length());
            if d < distance {
                best = Some(to);
                distance = d;
            }
        }
        best
    }

    pub fn up(&mut self) {
        if let Some(b) = self.pressed.take()
            && self.hover == Some(b)
        {
            self.command(b);
            return;
        }
        if let Some(d) = self.drag.filter(|d| d.moved) {
            if let Some(to) = self.drop_target(d.from) {
                self.play(Action::Move(d.from, to));
            } else {
                self.sounds.push(Sound::Invalid);
                self.transition(self.positions());
            }
        }
        self.drag = None;
    }

    pub fn scene(&self, w: u32, h: u32) -> Scene {
        let mut s = Scene::new(
            w,
            h,
            self.look.theme,
            (self.look.animate && self.modal.is_none()).then_some(self.back_time),
        );
        if self.modal.is_none() {
            s.controls(false);
        }
        s.begin_actors();
        let poses = self.positions();
        let held = self.drag.filter(|d| d.moved);
        let target = held.and_then(|d| self.drop_target(d.from));
        let source = match self.hint {
            Some(Action::Move(from, _)) => Some(from),
            _ => self.selected,
        };
        let mut cards = vec![];
        for pile in PILES {
            let group = self.board.pile(pile);
            let highlight = if let Some(Action::Move(_, to)) = self.hint {
                to == pile
            } else {
                self.selected
                    .is_some_and(|from| self.board.legal(from, pile))
            };
            for (index, card) in group.iter().enumerate() {
                let pose = poses[card.0 as usize];
                let lift = (pose.z - self.tweens[card.0 as usize].to.z).max(0.);
                cards.push((pose, card.0, lift, pile, index));
            }
            if highlight || (pile == Stock && self.hint == Some(Action::Draw)) {
                let top = group.last().map(|c| poses[c.0 as usize]).unwrap_or(Pose {
                    xy: slot(pile),
                    ..Default::default()
                });
                let bright = target == Some(pile) || self.hint.is_some();
                s.glow(
                    top.center(),
                    top.z + 1.,
                    if bright {
                        [0.45, 1., 0.82, 1.]
                    } else {
                        [0.28, 0.72, 0.59, 0.8]
                    },
                );
            }
        }
        cards.sort_by(|a, b| a.0.z.total_cmp(&b.0.z));
        for (pose, id, lift, pile, index) in cards {
            if lift > 1. || matches!(pile, Column(_)) || index == 0 || pile == Waste {
                s.shadow(pose, lift);
            }
            // Shrink the corner index only when a long run would cover its rank.
            let scale = if matches!(pile, Column(_))
                && pose.angle.abs() < 0.01
                && let Some(next) = self.board.pile(pile).get(index + 1)
            {
                let offset = poses[next.0 as usize].center() - pose.center();
                if offset.x.abs() < 1. && offset.y > 0. {
                    (offset.y / 28.).clamp(0.4, 1.)
                } else {
                    1.
                }
            } else {
                1.
            };
            s.card(pose, id, scale);
            if source == Some(Pick { pile, index }) {
                s.glow(pose.center(), pose.z + 1., [1., 0.78, 0.26, 1.]);
            }
        }
        if let Some(m) = self.modal {
            let (w, h) = super::ui::modal_size(self, m);
            s.layers.popup = Some([598. - w * 0.5, 398. - h * 0.5, w + 4., h + 4.]);
            s.layers.hide_home = !super::ui::home_visible(self);
            s.controls(true);
            if self.live_preview() {
                s.preview_back(self.draft.theme, self.back_time);
            }
        }
        if self.modal == Some(Modal::Won) {
            s.celebrate(self.won_time);
        }
        s
    }
}

impl Play {
    pub(crate) fn demo_move(&mut self) {
        if let Some(action) = self.board.hint() {
            self.play(action);
        }
    }

    pub fn draw(&mut self) {
        if self.modal.is_none() && !self.auto {
            self.clear();
            if !self.board.can_draw() {
                if !self.board.waste.is_empty() {
                    self.message("No stock passes left. You can still play the top waste card.");
                }
                return;
            }
            if self.duration > 1. {
                self.time = self.duration;
            }
            self.play(Action::Draw);
        }
    }
}

// A save is a deal seed and a transcript. Replaying legal moves restores undo history
// without trusting card locations or ranks read from disk.
impl Play {
    pub fn transcript(&self) -> String {
        let r = self.board.rules;
        let mut data = format!(
            "v3 {} {} {} {} {} {} {} {} {}\n",
            self.seed,
            self.elapsed as u32,
            self.muted,
            r.draw_three,
            r.passes.limit().unwrap_or(0),
            r.any_card,
            r.lock_foundations,
            self.look.theme.name(),
            self.look.animate
        );
        for (_, action) in &self.history {
            match action {
                Action::Draw => data.push_str("draw\n"),
                Action::Move(from, to) => {
                    let idx = |pile: Pile| PILES.iter().position(|&p| p == pile).unwrap();
                    data.push_str(&format!("{} {} {}\n", idx(from.pile), from.index, idx(*to)));
                }
            }
        }
        data
    }
    pub fn restore(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        let mut header = lines.next()?.split_whitespace();
        let version = header.next()?;
        let seed = header.next()?.parse().ok()?;
        let elapsed = header.next()?.parse::<u32>().ok()? as f32;
        let muted = header.next()?.parse().ok()?;
        let rules = match version {
            "v1" => Rules::default(),
            "v2" | "v3" => Rules {
                draw_three: header.next()?.parse().ok()?,
                passes: match header.next()? {
                    "0" => Passes::Unlimited,
                    "1" => Passes::One,
                    "3" => Passes::Three,
                    _ => return None,
                },
                any_card: header.next()?.parse().ok()?,
                lock_foundations: header.next()?.parse().ok()?,
            },
            _ => return None,
        };
        let mut g = Self::with_rules(seed, rules);
        if version == "v3" {
            g.look = Appearance {
                theme: Theme::parse(header.next()?)?,
                animate: header.next()?.parse().ok()?,
            };
        }
        if g.seed != seed {
            return None;
        }
        g.elapsed = elapsed;
        g.muted = muted;
        for line in lines {
            let action = if line == "draw" {
                Action::Draw
            } else {
                let mut args = line.split_whitespace();
                let mut num = || args.next()?.parse::<usize>().ok();
                let from = Pick {
                    pile: *PILES.get(num()?)?,
                    index: num()?,
                };
                Action::Move(from, *PILES.get(num()?)?)
            };
            let before = g.board.clone();
            if !g.board.play(action) {
                return None;
            }
            g.history.push((before, action));
        }
        if g.board.progress() == 52 {
            g.deal(fastrand::u64(..), rules);
        }
        if g.moves() > 0 {
            g.transition(layout(&g.board));
            g.time = 1.;
        }
        Some(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(g: &mut Play, at: Vec2) {
        g.pointer(at);
        g.down(false);
        g.up();
    }

    #[test]
    fn quit_ends_the_deal_but_keeps_the_rules() {
        let mut g = Play::new(FIRST);
        let rules = g.board.rules;
        g.draw();
        g.tick(1.);
        g.escape();
        click(&mut g, vec2(720., 669.));
        assert!(g.return_to_arcade && g.modal.is_none());
        assert_eq!(g.moves(), 0);
        assert_eq!(g.elapsed, 0.);
        assert_eq!(g.board.rules, rules);
    }

    #[test]
    fn escape_pauses_the_clock_and_resumes_the_same_deal() {
        let mut g = Play::new(FIRST);
        g.draw();
        g.tick(1.);
        let before = g.transcript();
        g.escape();
        assert!(g.paused());
        g.draw();
        g.tick(5.);
        assert_eq!(g.transcript(), before);
        g.escape();
        assert!(!g.paused());
        g.tick(1.);
        assert_eq!(g.elapsed, 2.);
        g.command(Button::Help);
        g.escape();
        assert!(g.modal.is_none());
    }

    #[test]
    fn scores_pause_a_deal_without_changing_rules_or_moves() {
        let mut g = Play::new(FIRST);
        g.draw();
        g.tick(1.);
        let before = g.transcript();
        click(&mut g, vec2(783., 48.));
        assert_eq!(g.modal, Some(Modal::Scores(false)));
        click(&mut g, vec2(688., 191.));
        assert_eq!(g.modal, Some(Modal::Scores(true)));
        g.tick(3.);
        g.draw();
        g.command(Button::Undo);
        g.command(Button::Cancel);
        assert!(g.modal.is_none());
        assert_eq!(g.transcript(), before);
        assert!(!g.scores.pending_save);
    }

    #[test]
    fn settings_clicks_are_staged_until_applied() {
        let mut g = Play::new(FIRST);
        g.draw();
        g.tick(2.);
        let original = g.transcript();
        click(&mut g, vec2(891., 48.));
        click(&mut g, vec2(838., 267.));
        g.tick(3.);
        g.draw();
        click(&mut g, vec2(609., 621.));
        assert!(g.modal.is_none());
        assert_eq!(g.transcript(), original);

        g.command(Button::Settings);
        for (x, y) in [(838., 267.), (724., 342.), (838., 417.), (838., 492.)] {
            click(&mut g, vec2(x, y));
        }
        let r = Rules {
            draw_three: true,
            passes: Passes::Three,
            any_card: true,
            lock_foundations: true,
        };
        assert_eq!(g.modal, Some(Modal::Settings(r)));
        assert_eq!(g.transcript(), original);
        click(&mut g, vec2(805., 621.));
        assert_eq!(g.board.rules, r);
        assert_eq!(g.moves(), 0);
        g.draw();
        assert_eq!(g.board.waste.len(), 3);
        g.command(Button::Restart);
        g.command(Button::Confirm);
        assert_eq!(g.board.rules, r);
        g.command(Button::New);
        assert_eq!(g.board.rules, r);
        g.command(Button::Settings);
        click(&mut g, vec2(369., 621.));
        assert_eq!(g.modal, Some(Modal::Settings(Rules::default())));
        g.command(Button::Confirm);
        assert_eq!(g.board.rules, Rules::default());
    }

    #[test]
    fn pass_count_survives_undo_and_save_replay() {
        let rules = Rules {
            draw_three: true,
            passes: Passes::Three,
            any_card: true,
            lock_foundations: true,
        };
        let mut g = Play::with_rules(FIRST, rules);
        for _ in 0..18 {
            g.draw();
        }
        assert_eq!(g.board.recycles, 2);
        let mut saved = Play::restore(&g.transcript()).unwrap();
        assert_eq!(saved.board, g.board);
        saved.command(Button::Undo);
        assert_eq!(saved.board.recycles, 1);
        assert!(saved.board.stock.is_empty());
        saved.command(Button::Redo);
        assert_eq!(saved.board, g.board);
        for _ in 0..8 {
            saved.draw();
        }
        assert!(!saved.board.can_draw());
        saved.draw();
        assert_eq!(saved.moves(), 26);
        let legacy = Play::restore("v1 1 30 true\ndraw\n").unwrap();
        assert_eq!(legacy.board.rules, Rules::default());
        assert_eq!(legacy.board.waste.len(), 1);
        assert!(legacy.muted);
        assert!(Play::restore("v2 1 30 true true 2 false false").is_none());
    }

    #[test]
    fn full_game_with_pointer_controls() {
        let mut g = Play::new(FIRST);
        g.tick(2.);
        for _ in 0..250 {
            let Some(action) = g.board.hint() else {
                break;
            };
            let mut expected = g.board.clone();
            assert!(expected.play(action));
            match action {
                Action::Draw => click(&mut g, slot(Stock)),
                Action::Move(from, to) => {
                    let positions = g.positions();
                    let card = g.board.pile(from.pile)[from.index];
                    let dest = g
                        .board
                        .pile(to)
                        .last()
                        .map(|c| positions[c.0 as usize].center())
                        .unwrap_or(slot(to));
                    click(&mut g, positions[card.0 as usize].center() - vec2(0., 76.));
                    click(&mut g, dest);
                }
            }
            assert_eq!(g.board, expected, "move {}: {:?}", g.moves(), action);
            g.tick(0.5);
        }
        assert_eq!(g.modal, Some(Modal::Won));
        assert_eq!(g.board.progress(), 52);
        assert_eq!(g.win_rank, Some(1));
        let result = g.result();
        assert_eq!(result.points(), g.score());
        click(&mut g, vec2(501., 487.));
        assert_eq!(g.modal, Some(Modal::Scores(false)));
        g.tick(5.);
        click(&mut g, vec2(600., 692.));
        assert_eq!(g.modal, Some(Modal::Won));
        assert_eq!(g.result(), result);
        assert!(
            Play::restore(&g.transcript())
                .unwrap()
                .scores
                .entries(false)
                .is_empty()
        );
        g.command(Button::Confirm);
        assert!(g.modal.is_none());
        assert_eq!(g.win_rank, None);
        assert_eq!(g.scores.entries(false), &[result]);
        assert_eq!(g.score(), 0);
    }

    #[test]
    fn drag_undo_save_and_restart() {
        let mut g = Play::new(FIRST);
        g.tick(2.);
        let start = g.board.clone();
        let p = g.positions()[0].center();
        g.pointer(p);
        g.down(false);
        g.pointer(slot(Home(0)));
        g.up();
        assert_eq!(g.board.progress(), 1);
        assert_eq!(g.board.hidden[1], 0);
        g.command(Button::Undo);
        assert_eq!(g.board, start);
        g.command(Button::Redo);
        g.draw();
        g.tick(5.);
        let mut restored = Play::restore(&g.transcript()).unwrap();
        assert_eq!(restored.board, g.board);
        assert_eq!(restored.moves(), 2);
        restored.command(Button::Undo);
        assert_eq!(restored.board.progress(), 1);
        restored.command(Button::Restart);
        restored.command(Button::Confirm);
        assert_eq!(restored.board, start);
        assert_eq!(restored.moves(), 0);
    }

    #[test]
    fn rejected_drop_and_paused_timer() {
        let mut g = Play::new(FIRST);
        g.tick(2.);
        let before = g.board.clone();
        g.pointer(slot(Column(0)));
        g.down(false);
        g.pointer(slot(Home(2)));
        g.up();
        assert_eq!(g.board, before);
        g.draw();
        g.command(Button::Help);
        g.tick(4.);
        g.draw();
        assert_eq!(g.elapsed, 0.);
        assert_eq!(g.moves(), 1);
        assert!(Play::restore("v1 1 0 true\n100 4 2").is_none());
        assert!(Play::restore("v1 1 0 false\n6 0 3").is_none());
    }

    #[test]
    fn auto_finish_stays_active_until_cancelled_or_the_last_card_lands() {
        let mut g = Play::with_rules(
            FIRST,
            Rules {
                draw_three: true,
                ..Rules::default()
            },
        );
        for _ in 0..250 {
            if g.board.finishable() {
                break;
            }
            g.play(g.board.hint().unwrap());
            g.tick(1.);
        }
        g.command(Button::Finish);
        assert!(g.auto);
        g.command(Button::Cancel);
        assert!(!g.auto);
        g.command(Button::Finish);
        for _ in 0..52 {
            assert!(g.auto);
            g.tick(0.25);
            if g.modal == Some(Modal::Won) {
                break;
            }
        }
        assert_eq!(g.modal, Some(Modal::Won));
        g.tick(0.2);
        assert!(g.auto);
        g.tick(0.05);
        assert!(!g.auto);
        assert_eq!(g.scores.entries(true), &[g.result()]);
        assert!(g.scores.entries(false).is_empty());
    }
}

#[cfg(test)]
mod mode_tests {
    use super::*;

    fn click(p: &mut Play, x: f32, y: f32) {
        p.pointer(vec2(x, y));
        p.down(false);
        p.up();
    }

    #[test]
    fn gallery_switch_preserves_deal_history_and_clock() {
        let mut p = Play::new(FIRST);
        p.draw();
        p.draw();
        p.command(Button::Undo);
        p.tick(1.);
        let board = p.board.clone();
        for (i, theme) in Theme::ALL.into_iter().enumerate() {
            click(&mut p, 161., 742.);
            assert!(p.modes_open);
            click(
                &mut p,
                327. + 182. * (i % 4) as f32,
                266. + 144. * (i / 4) as f32,
            );
            p.tick(1.);
            click(&mut p, 805., 708.);
            assert_eq!(p.look.theme, theme);
            assert!(p.modal.is_none());
            assert_eq!(p.board, board);
            assert_eq!(p.moves(), 1);
            assert_eq!(p.elapsed, 1.);
            assert!(p.enabled(Button::Redo));
            let saved = Play::restore(&p.transcript()).unwrap();
            assert_eq!(saved.look, p.look);
            assert_eq!(saved.board, p.board);
        }
        p.command(Button::Redo);
        assert_eq!(p.board.waste.len(), 2);
    }

    #[test]
    fn deck_and_rules_are_staged_together() {
        let mut p = Play::new(FIRST);
        let before = p.transcript();
        p.command(Button::Settings);
        click(&mut p, 690., 192.);
        click(&mut p, 342., 708.);
        p.command(Button::PickTheme(Theme::Holiday));
        assert_eq!(before, p.transcript());
        p.command(Button::Cancel);
        assert_eq!(p.look, Appearance::default());
        p.command(Button::Modes);
        assert_eq!(p.draft, p.look);
        p.command(Button::PickTheme(Theme::Winter));
        p.command(Button::Motion);
        p.command(Button::Settings);
        p.command(Button::Choose(Rules {
            draw_three: true,
            ..Default::default()
        }));
        p.command(Button::Confirm);
        assert!(p.board.rules.draw_three);
        assert_eq!(p.look.theme, Theme::Winter);
        assert!(!p.animating_table());
        p.draw();
        p.command(Button::Restart);
        p.command(Button::Confirm);
        assert_eq!(p.look.theme, Theme::Winter);
        assert!(!Play::restore(&p.transcript()).unwrap().look.animate);
        let legacy = Play::restore("v2 1 0 false false 0 false false\ndraw").unwrap();
        assert_eq!(legacy.look, Appearance::default());
        assert_eq!(legacy.moves(), 1);
    }
}
