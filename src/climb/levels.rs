//! Stage geometry is shared by collision detection, acorns and scenery.
//! Coordinates run from the bottom branch to the nest.
#[derive(Clone, Copy)]
pub struct Deck {
    pub left: f32,
    pub right: f32,
    pub slope: f32,
    y: f32,
    pub ladders: &'static [f32],
    pub spring: Option<f32>,
    pub gap: Option<(f32, f32)>,
    pub prize: f32,
}
impl Deck {
    const fn gap(mut self, a: f32, b: f32) -> Self {
        self.gap = Some((a, b));
        self
    }
    const fn spring(mut self, x: f32) -> Self {
        self.spring = Some(x);
        self
    }
    pub fn height(self, x: f32) -> f32 {
        self.y + (x - 600.) * self.slope
    }
    pub fn direction(self) -> f32 {
        self.slope.signum()
    }
    pub fn supports(self, x: f32) -> bool {
        x >= self.left - 4.
            && x <= self.right + 4.
            && !self.gap.is_some_and(|(a, b)| x > a + 4. && x < b - 4.)
    }
}
const fn row(
    left: f32,
    right: f32,
    y: f32,
    slope: f32,
    ladders: &'static [f32],
    prize: f32,
) -> Deck {
    Deck {
        left,
        right,
        y,
        slope,
        ladders,
        prize,
        spring: None,
        gap: None,
    }
}

#[derive(Clone, Copy)]
pub enum Prize {
    Carrot,
    Peach,
    Blueberry,
    Star,
    Gem,
    Snowflake,
    Flower,
    Apple,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Power {
    Umbrella,
    Snack,
    Balloon,
}
#[derive(Clone, Copy)]
pub enum Trap {
    Pipe(usize, f32),
    Beetle(usize, f32, f32),
}
pub struct Level {
    pub prize: Prize,
    /// Power, branch index from the bottom, and horizontal position.
    pub boost: (Power, usize, f32),
    pub trap: Option<Trap>,
    pub name: &'static str,
    pub start: f32,
    pub goal: f32,
    pub rows: &'static [Deck],
}
impl Level {
    pub fn top(&self) -> usize {
        self.rows.len() - 1
    }
    pub fn squirrel(&self) -> f32 {
        let roof = self.rows[self.top()];
        if roof.slope < 0. {
            roof.right - 66.
        } else {
            roof.left + 66.
        }
    }
    pub fn release(&self) -> f32 {
        self.squirrel() + self.rows[self.top()].direction() * 58.
    }
}
pub fn stage_index(stage: u32) -> usize {
    (stage as usize - 1) % LEVELS.len()
}
pub fn stage_level(stage: u32) -> &'static Level {
    &LEVELS[stage_index(stage)]
}

pub const LEVELS: [Level; 8] = [
    Level {
        prize: Prize::Carrot,
        boost: (Power::Umbrella, 1, 644.),
        trap: None,
        name: "Pine Switchbacks",
        start: 1070.,
        goal: 235.,
        rows: &[
            row(64., 1136., 702., -0.032, &[358., 798.], 554.),
            row(64., 1040., 577., 0.032, &[505.], 204.),
            row(160., 1136., 452., -0.032, &[278., 855.], 615.),
            row(64., 1040., 327., 0.032, &[724.], 413.),
            row(160., 1136., 202., -0.032, &[], 551.),
        ],
    },
    Level {
        prize: Prize::Peach,
        boost: (Power::Snack, 1, 380.),
        trap: Some(Trap::Pipe(2, 766.)),
        name: "Sunset Ravine",
        start: 120.,
        goal: 975.,
        rows: &[
            row(64., 1136., 704., 0.025, &[529.], 308.),
            row(205., 1136., 569., -0.039, &[930.], 840.).gap(676., 758.),
            row(64., 1014., 455., 0.016, &[251., 409.], 610.),
            row(176., 1136., 311., -0.02, &[805.], 275.).gap(545., 630.),
            row(64., 1052., 195., 0.028, &[], 706.),
        ],
    },
    Level {
        prize: Prize::Blueberry,
        boost: (Power::Umbrella, 1, 371.),
        trap: Some(Trap::Beetle(1, 505., 762.)),
        name: "Mushroom Falls",
        start: 1060.,
        goal: 792.,
        rows: &[
            row(64., 1136., 705., 0.016, &[], 835.).spring(454.),
            row(296., 1120., 534., -0.04, &[820.], 610.),
            row(90., 944., 375., 0.045, &[], 495.)
                .gap(564., 651.)
                .spring(245.),
            row(178., 980., 201., -0.021, &[], 544.),
        ],
    },
    Level {
        prize: Prize::Star,
        boost: (Power::Balloon, 1, 850.),
        trap: Some(Trap::Pipe(1, 692.)),
        name: "Moonlit Steps",
        start: 135.,
        goal: 745.,
        rows: &[
            row(64., 1136., 704., 0.016, &[584.], 323.),
            row(215., 1136., 602., -0.015, &[944.], 770.),
            row(123., 1010., 500., 0.018, &[352.], 513.).gap(637., 719.),
            row(240., 795., 400., -0.022, &[], 473.).spring(681.),
            row(64., 864., 299., 0.012, &[287.], 515.),
            row(205., 1136., 199., -0.018, &[], 627.),
        ],
    },
    Level {
        prize: Prize::Gem,
        boost: (Power::Snack, 1, 680.),
        trap: Some(Trap::Beetle(3, 270., 485.)),
        name: "Amber Canyon",
        start: 1070.,
        goal: 968.,
        rows: &[
            row(64., 1136., 703., 0.023, &[338.], 652.),
            row(184., 1136., 595., -0.019, &[], 774.)
                .gap(490., 581.)
                .spring(1000.),
            row(406., 1080., 457., 0.032, &[515.], 670.).gap(771., 870.),
            row(122., 721., 318., -0.04, &[235.], 379.),
            row(64., 1094., 193., 0.024, &[], 750.).gap(522., 623.),
        ],
    },
    Level {
        prize: Prize::Snowflake,
        boost: (Power::Umbrella, 1, 155.),
        trap: Some(Trap::Pipe(3, 775.)),
        name: "Frosted Pines",
        start: 118.,
        goal: 321.,
        rows: &[
            row(64., 1136., 697., -0.033, &[290., 834.], 534.),
            row(64., 938., 551., 0.048, &[], 390.)
                .gap(566., 662.)
                .spring(454.),
            row(331., 1136., 378., -0.051, &[], 908.)
                .gap(663., 769.)
                .spring(992.),
            row(80., 1072., 205., 0.019, &[], 634.),
        ],
    },
    Level {
        prize: Prize::Flower,
        boost: (Power::Balloon, 1, 795.),
        trap: Some(Trap::Beetle(0, 534., 847.)),
        name: "Firefly Hollow",
        start: 1060.,
        goal: 944.,
        rows: &[
            row(64., 1136., 703., -0.016, &[], 738.).spring(450.),
            row(64., 977., 601., 0.022, &[866.], 530.).gap(618., 714.),
            row(294., 1116., 501., -0.017, &[385.], 706.),
            row(84., 749., 393., 0.017, &[], 528.).spring(654.),
            row(142., 1020., 286., -0.019, &[268.], 600.).gap(410., 516.),
            row(64., 1050., 190., 0.012, &[], 786.).gap(604., 697.),
        ],
    },
    Level {
        prize: Prize::Apple,
        boost: (Power::Balloon, 2, 260.),
        trap: Some(Trap::Pipe(3, 601.)),
        name: "Canopy Crown",
        start: 128.,
        goal: 234.,
        rows: &[
            row(64., 1136., 704., 0.018, &[854.], 436.),
            row(204., 1136., 601., -0.014, &[], 683.)
                .gap(476., 581.)
                .spring(303.),
            row(64., 981., 504., 0.013, &[823.], 474.).gap(562., 669.),
            row(259., 1136., 405., -0.019, &[402.], 967.),
            row(89., 1040., 304., 0.02, &[], 549.)
                .gap(659., 765.)
                .spring(945.),
            row(145., 1136., 194., -0.018, &[], 411.).gap(543., 651.),
        ],
    },
];
