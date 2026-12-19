//! Vector art for the deck, table and controls. Coordinates use a 100 × 140 card.
use crate::{game::Card, theme::Theme};
use tiny_skia::*;
use ttf_parser::{Face, OutlineBuilder, Tag};

pub const GOLD: u32 = 0xffda93;
pub const WHITE: u32 = 0xfff8e9;
pub const INK: u32 = 0x102437;
const RED: u32 = 0xc63243;
const BRASS: u32 = 0xd59742;

pub fn color(c: u32, a: u8) -> Color {
    Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, a)
}

pub struct Canvas {
    pub img: Pixmap,
    pub t: Transform,
}

pub struct Fonts {
    pub serif: Face<'static>,
    pub sans: Face<'static>,
}

impl Fonts {
    pub fn new() -> Self {
        let mut serif = Face::parse(include_bytes!("../assets/LibreBaskerville.ttf"), 0).unwrap();
        let mut sans = Face::parse(include_bytes!("../assets/DMSans.ttf"), 0).unwrap();
        serif.set_variation(Tag::from_bytes(b"wght"), 500.);
        sans.set_variation(Tag::from_bytes(b"wght"), 600.);
        Self { serif, sans }
    }
}

struct Outline(PathBuilder);

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }
    fn quad_to(&mut self, x: f32, y: f32, u: f32, v: f32) {
        self.0.quad_to(x, y, u, v);
    }
    fn curve_to(&mut self, x: f32, y: f32, u: f32, v: f32, s: f32, t: f32) {
        self.0.cubic_to(x, y, u, v, s, t);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

pub fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    let mut p = PathBuilder::new();
    let a = x + w;
    let b = y + h;
    let d = r * 0.448;
    p.move_to(x + r, y);
    p.line_to(a - r, y);
    p.cubic_to(a - d, y, a, y + d, a, y + r);
    p.line_to(a, b - r);
    p.cubic_to(a, b - d, a - d, b, a - r, b);
    p.line_to(x + r, b);
    p.cubic_to(x + d, b, x, b - d, x, b - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + d, x + d, y, x + r, y);
    p.close();
    p.finish().unwrap()
}

pub fn path(points: &[(f32, f32)], close: bool) -> Path {
    let mut p = PathBuilder::new();
    p.move_to(points[0].0, points[0].1);
    for &(x, y) in &points[1..] {
        p.line_to(x, y);
    }
    if close {
        p.close();
    }
    p.finish().unwrap()
}

impl Canvas {
    pub fn new(w: u32, h: u32, s: u32) -> Self {
        Self {
            img: Pixmap::new(w * s, h * s).unwrap(),
            t: Transform::from_scale(s as f32, s as f32),
        }
    }

    pub fn fill(&mut self, p: &Path, c: u32, a: u8) {
        let mut paint = Paint::default();
        paint.set_color(color(c, a));
        self.img
            .fill_path(p, &paint, FillRule::Winding, self.t, None);
    }

    pub fn gradient(&mut self, p: &Path, y1: f32, y2: f32, stops: &[(f32, u32)]) {
        let paint = Paint {
            shader: LinearGradient::new(
                Point::from_xy(0., y1),
                Point::from_xy(0., y2),
                stops
                    .iter()
                    .map(|&(v, c)| GradientStop::new(v, color(c, 255)))
                    .collect(),
                SpreadMode::Pad,
                Transform::identity(),
            )
            .unwrap(),
            ..Default::default()
        };
        self.img
            .fill_path(p, &paint, FillRule::Winding, self.t, None);
    }

    pub fn stroke(&mut self, p: &Path, width: f32, c: u32, a: u8) {
        let mut paint = Paint::default();
        paint.set_color(color(c, a));
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        self.img.stroke_path(p, &paint, &stroke, self.t, None);
    }

    pub fn poly(&mut self, points: &[(f32, f32)], c: u32) {
        self.fill(&path(points, true), c, 255);
    }
    pub fn line(&mut self, points: &[(f32, f32)], w: f32, c: u32, a: u8) {
        self.stroke(&path(points, false), w, c, a);
    }
    pub fn dot(&mut self, x: f32, y: f32, r: f32, c: u32, a: u8) {
        self.fill(&PathBuilder::from_circle(x, y, r).unwrap(), c, a);
    }

    pub fn star(&mut self, x: f32, y: f32, r: f32, c: u32) {
        let t = r * 0.19;
        self.poly(
            &[
                (x, y - r),
                (x + t, y - t),
                (x + r * 0.74, y),
                (x + t, y + t),
                (x, y + r),
                (x - t, y + t),
                (x - r * 0.74, y),
                (x - t, y - t),
            ],
            c,
        );
    }

    // Text is centred about the cap height so numbers stay aligned as they change.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, font: &Face, s: &str, x: f32, y: f32, size: f32, c: u32, spacing: f32) {
        self.draw_text(font, s, (x, y), size, c, Some(spacing));
    }

    pub fn label(&mut self, font: &Face, s: &str, x: f32, y: f32, size: f32, c: u32) {
        self.draw_text(font, s, (x, y), size, c, None);
    }

    fn draw_text(
        &mut self,
        font: &Face,
        s: &str,
        (x, y): (f32, f32),
        size: f32,
        c: u32,
        centered: Option<f32>,
    ) {
        let spacing = centered.unwrap_or_default();
        let scale = size / font.units_per_em() as f32;
        let mut glyphs = Vec::new();
        let mut width = 0.;
        for ch in s.chars() {
            let id = font.glyph_index(ch).unwrap_or_default();
            glyphs.push((id, width));
            width += font.glyph_hor_advance(id).unwrap_or(0) as f32 * scale + spacing;
        }
        let left = if centered.is_some() {
            x - (width - spacing) * 0.5
        } else {
            x
        };
        let t = self.t;
        for (id, offset) in glyphs {
            let mut out = Outline(PathBuilder::new());
            font.outline_glyph(id, &mut out);
            if let Some(p) = out.0.finish() {
                self.t = t
                    .pre_translate(left + offset, y + size * 0.354)
                    .pre_scale(scale, -scale);
                self.fill(&p, c, 255);
            }
        }
        self.t = t;
    }

    pub fn suit(&mut self, s: usize, x: f32, y: f32, size: f32, c: u32, a: u8) {
        let t = self.t;
        self.t = t.pre_translate(x, y).pre_scale(size / 20., size / 20.);
        let mut b = PathBuilder::new();
        match s {
            0 => {
                b.move_to(0., -11.);
                b.cubic_to(-2., -7., -10., -3., -10., 2.);
                b.cubic_to(-10., 8., -4., 9., -1., 5.);
                b.quad_to(-1., 8., -5., 10.);
                b.line_to(5., 10.);
                b.quad_to(1., 8., 1., 5.);
                b.cubic_to(4., 9., 10., 8., 10., 2.);
                b.cubic_to(10., -3., 2., -7., 0., -11.);
            }
            1 => {
                b.move_to(0., 10.);
                b.cubic_to(-1., 7., -10., 1., -10., -4.);
                b.cubic_to(-10., -11., -3., -12., 0., -6.);
                b.cubic_to(3., -12., 10., -11., 10., -4.);
                b.cubic_to(10., 1., 1., 7., 0., 10.);
            }
            2 => {
                for (u, v) in [(0., -5.), (-5., 2.), (5., 2.)] {
                    self.dot(u, v, 5.45, c, a);
                }
                b.move_to(-5., 10.);
                b.quad_to(-1., 8., -1., 0.);
                b.line_to(1., 0.);
                b.quad_to(1., 8., 5., 10.);
            }
            _ => {
                b.move_to(0., -11.);
                b.line_to(8.4, 0.);
                b.line_to(0., 11.);
                b.line_to(-8.4, 0.);
            }
        }
        b.close();
        self.fill(&b.finish().unwrap(), c, a);
        self.t = t;
    }

    pub(crate) fn tree(&mut self, x: f32, y: f32, h: f32, w: f32, c: u32) {
        let mut pts = vec![(x, y - h)];
        for side in [1., -1.] {
            for i in 0..10 {
                let j = if side > 0. { i } else { 9 - i };
                let q = 0.15 + j as f32 * 0.094;
                let dx = side * w * (0.07 + q * 0.43);
                let tip = (x + dx, y - h * (1. - q));
                let base = (x + dx * 0.37, y - h * (1.08 - q));
                if side > 0. {
                    pts.extend([tip, base]);
                } else {
                    pts.extend([base, tip]);
                }
            }
        }
        self.poly(&pts, c);
    }
}

pub(crate) fn back(p: &mut Canvas) {
    p.img.fill(color(0xffedc6, 255));
    let frame = rounded(2.4, 2.4, 95.2, 135.2, 5.);
    p.gradient(
        &frame,
        0.,
        140.,
        &[
            (0., 0x111f41),
            (0.33, 0x215580),
            (0.49, 0xe69f66),
            (0.6, 0x226278),
            (1., 0x081830),
        ],
    );
    let rng = &mut fastrand::Rng::with_seed(351);
    for _ in 0..74 {
        p.dot(
            8. + rng.f32() * 84.,
            9. + rng.f32() * 45.,
            0.17 + rng.f32() * 0.4,
            WHITE,
            208,
        );
    }
    for (x, y, r) in [
        (22., 32., 3.),
        (76., 22., 2.3),
        (83., 46., 3.2),
        (36., 17., 1.6),
        (15., 51., 1.9),
    ] {
        p.star(x, y, r, GOLD);
    }
    for r in [19., 22.] {
        p.stroke(
            &PathBuilder::from_circle(50., 47., r).unwrap(),
            0.48,
            GOLD,
            160,
        );
    }
    p.dot(50., 47., 15.5, 0xffdda1, 255);
    p.dot(50., 47., 14., 0xffefc2, 255);
    p.poly(
        &[
            (3., 68.),
            (19., 53.),
            (33., 66.),
            (67., 58.),
            (83., 49.),
            (97., 63.),
            (97., 90.),
            (3., 90.),
        ],
        0x5a7589,
    );
    p.poly(
        &[
            (3., 74.),
            (22., 61.),
            (30., 64.),
            (49., 40.),
            (60., 54.),
            (63., 52.),
            (78., 70.),
            (85., 65.),
            (97., 74.),
            (97., 91.),
            (3., 91.),
        ],
        0x133555,
    );
    p.poly(
        &[(20., 76.), (49., 40.), (41., 60.), (44., 57.), (36., 69.)],
        0x3b7994,
    );
    p.poly(
        &[
            (32., 61.),
            (49., 39.6),
            (60., 54.),
            (51., 48.),
            (54., 58.),
            (48., 49.),
            (43., 57.),
            (44., 51.),
        ],
        0xfff7db,
    );
    p.poly(
        &[
            (51., 70.),
            (63., 52.),
            (71., 62.),
            (64., 58.),
            (62., 64.),
            (62., 59.),
        ],
        0xf4bc7a,
    );
    p.poly(
        &[(3., 66.), (50., 85.), (97., 64.), (97., 112.), (3., 112.)],
        0x0b243e,
    );
    p.gradient(
        &rounded(4., 83., 92., 46., 1.),
        83.,
        129.,
        &[(0., 0x4d92a1), (1., 0x102740)],
    );
    for i in 0..30 {
        let y = 83. + i as f32;
        let x = 50. + rng.f32() * 7. - 3.5;
        let dx = rng.f32() * 16. * (113. - y) / 30.;
        p.line(&[(x - dx, y), (x + dx, y)], 0.5, GOLD, 200);
    }
    for side in [false, true] {
        let t = p.t;
        if side {
            p.t = t.pre_translate(100., 0.).pre_scale(-1., 1.);
        }
        for i in 0..14 {
            let x = 8. + i as f32 * 2.6;
            p.tree(
                x,
                95. + x * 0.5,
                (50. - x) * rng.f32() * 0.8 + 9.,
                9.,
                0x091c32,
            );
        }
        p.poly(
            &[(3., 80.), (55., 115.), (55., 137.), (6., 137.), (3., 134.)],
            0x091c32,
        );
        p.t = t;
    }
    for d in [5., 7.] {
        p.stroke(
            &rounded(d, d, 100. - 2. * d, 140. - 2. * d, 3.),
            0.6,
            GOLD,
            230,
        );
    }
    for _ in 0..2 {
        for x in [10., 90.] {
            p.star(x, 10., 4., GOLD);
        }
        p.line(
            &[(27., 7.), (39., 7.), (50., 15.), (61., 7.), (73., 7.)],
            0.65,
            GOLD,
            255,
        );
        p.star(50., 9., 3.3, GOLD);
        p.t = p.t.pre_translate(100., 140.).pre_scale(-1., -1.);
    }
}

fn court(p: &mut Canvas, card: Card, c: u32, theme: Theme) {
    let pal = theme.palette();
    let queen = card.rank() == 12;
    let jack = card.rank() == 11;
    let hair = if queen { BRASS } else { INK };
    let cloth = if card.red() { pal.red } else { pal.accent };
    let face = 0xffdfad;
    p.fill(&rounded(20., 23., 60., 94., 2.), pal.paper, 255);
    for _ in 0..2 {
        p.dot(50., 50., 23., 0xf9f0d9, 255);
        p.poly(
            &[(25., 62.), (33., 38.), (62., 35.), (69., 69.), (31., 78.)],
            hair,
        );
        p.poly(
            &[
                (40., 39.),
                (59., 39.),
                (60., 45.),
                (65., 50.),
                (60., 50.),
                (59., 56.),
                (51., 57.),
                (51., 65.),
                (37., 58.),
            ],
            face,
        );
        p.poly(&[(34., 38.), (48., 38.), (43., 48.), (36., 55.)], hair);
        p.dot(53., 45., 1.35, INK, 255);
        p.line(&[(51., 42.), (56., 43.)], 1., INK, 255);
        p.line(&[(55., 53.), (59., 53.)], 1.1, RED, 255);
        if !queen && !jack {
            p.poly(
                &[
                    (43., 46.),
                    (52., 52.),
                    (60., 51.),
                    (58., 63.),
                    (49., 70.),
                    (41., 55.),
                ],
                INK,
            );
            p.line(&[(47., 54.), (53., 61.), (56., 59.)], 0.9, BRASS, 255);
        }
        if jack {
            p.dot(42., 36., 9., cloth, 255);
            p.poly(&[(31., 43.), (35., 35.), (68., 35.), (61., 41.)], c);
            p.poly(&[(40., 37.), (50., 27.), (65., 26.)], BRASS);
        } else {
            p.poly(
                &[
                    (34., 41.),
                    (28., 28.),
                    (40., 34.),
                    (47., 25.),
                    (55., 34.),
                    (66., 28.),
                    (61., 41.),
                ],
                BRASS,
            );
            p.line(&[(35., 38.), (60., 38.)], 1., WHITE, 255);
            p.star(47., 34., 4., cloth);
        }
        p.dot(38., 48., 2., BRASS, 255);
        p.poly(&[(20., 63.), (35., 54.), (80., 82.), (20., 82.)], cloth);
        p.line(&[(22., 67.), (35., 59.), (68., 80.)], 2., GOLD, 255);
        p.line(&[(22., 71.), (35., 63.), (64., 81.)], 1., GOLD, 255);
        p.suit(card.suit(), 72., 33., 9., c, 255);
        p.t = p.t.pre_translate(100., 140.).pre_scale(-1., -1.);
    }
    p.poly(&[(20., 79.), (80., 57.), (80., 64.), (20., 86.)], BRASS);
    p.line(&[(21., 82.), (79., 61.)], 1.3, GOLD, 255);
    p.dot(50., 71., 8., BRASS, 255);
    p.dot(50., 71., 6., WHITE, 255);
    p.suit(card.suit(), 50., 71., 8., c, 255);
    p.stroke(&rounded(20., 23., 60., 94., 2.), 1., pal.trim, 255);
}

pub fn card_art(fonts: &Fonts, id: u8, theme: Theme) -> Pixmap {
    let mut p = Canvas::new(100, 140, 3);
    let pal = theme.palette();
    let card = Card(id);
    let c = if card.red() { pal.red } else { pal.black };
    theme.stationery(&mut p);
    for _ in 0..2 {
        let ten = card.rank() == 10;
        p.text(
            &fonts.sans,
            card.label(),
            if ten { 16. } else { 12. },
            13.,
            20.,
            c,
            -1.,
        );
        p.suit(card.suit(), if ten { 34. } else { 26. }, 13., 12., c, 255);
        p.t = p.t.pre_translate(100., 140.).pre_scale(-1., -1.);
    }
    let n = card.rank();
    if n >= 11 {
        court(&mut p, card, c, theme);
    } else if n == 1 {
        theme.ace(&mut p, card.suit(), c);
    } else {
        let mut pip = |x: f32, y: f32| {
            let t = p.t;
            if y > 70. {
                p.t = t.pre_translate(2. * x, 2. * y).pre_scale(-1., -1.);
            }
            p.suit(
                card.suit(),
                x,
                y,
                if n <= 3 {
                    22.
                } else if n < 9 {
                    18.
                } else {
                    16.5
                },
                c,
                255,
            );
            p.t = t;
        };
        if n <= 3 {
            pip(50., 35.);
            pip(50., 105.);
        } else {
            for x in [27., 73.] {
                pip(x, 32.);
                pip(x, 108.);
                if (6..=8).contains(&n) {
                    pip(x, 70.);
                }
                if n >= 9 {
                    pip(x, 57.);
                    pip(x, 83.);
                }
            }
        }
        if matches!(n, 3 | 5 | 9) {
            pip(50., 70.);
        }
        if matches!(n, 7 | 8 | 10) {
            pip(50., 49.);
        }
        if matches!(n, 8 | 10) {
            pip(50., 91.);
        }
    }
    p.img
}

// A continuous night sky fades into several layers of alpine forest.
pub fn landscape() -> Pixmap {
    let mut p = Canvas::new(1400, 800, 2);
    let rng = &mut fastrand::Rng::with_seed(857);
    let sky = rounded(0., 0., 1400., 800., 0.);
    p.gradient(
        &sky,
        0.,
        800.,
        &[
            (0., 0x071927),
            (0.24, 0x103643),
            (0.62, 0x16605d),
            (0.84, 0x45988a),
            (1., 0x123441),
        ],
    );
    let paint = Paint {
        shader: RadialGradient::new(
            Point::from_xy(700., 370.),
            Point::from_xy(700., 370.),
            680.,
            vec![
                GradientStop::new(0., color(0x238e78, 175)),
                GradientStop::new(1., color(0x12606c, 0)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap(),
        ..Default::default()
    };
    p.img.fill_path(&sky, &paint, FillRule::Winding, p.t, None);
    for _ in 0..620 {
        let x = rng.f32() * 1400.;
        let y = 88. + rng.f32() * 535.;
        p.dot(x, y, 0.25 + rng.f32() * 0.8, 0xcce9da, rng.u8(35..155));
    }
    for (x, y, r) in [
        (90., 170., 4.),
        (1180., 322., 3.),
        (102., 382., 2.6),
        (1310., 237., 3.),
        (496., 192., 3.2),
        (587., 280., 2.7),
        (1350., 120., 4.),
    ] {
        p.star(x, y, r, 0xffe1a3);
    }
    for (i, c) in [0x215862, 0x174958, 0x103845, 0x0a2937, 0x061d2b]
        .into_iter()
        .enumerate()
    {
        let layer = i as f32;
        let mut ridge = vec![(0., 810.)];
        let mut y = 0.;
        for j in 0..=350 {
            let x = j as f32 * 4.;
            let slope = (1. - (x - 700.).abs() / 700.).sqrt();
            y = y * 0.967 + (rng.f32() - 0.5) * (11. - layer * 1.3);
            let h = 315.
                + layer * 80.
                + slope * (320. - layer * 45.)
                + y
                + (x * 0.016 + layer * 2.).sin() * 24.;
            ridge.push((x, h));
            if i >= 2 {
                let size = (rng.f32() * 0.84 + 0.16) * (layer - 1.) * (86. - slope * 69.);
                p.tree(x, h + 4., size, size * 0.38, c);
            }
        }
        ridge.push((1400., 810.));
        p.poly(&ridge, c);
    }
    // Fine grain breaks up banding on large displays.
    for px in p.img.data_mut().as_chunks_mut::<4>().0 {
        let noise = rng.i16(-3..=3);
        for v in &mut px[..3] {
            *v = (*v as i16 + noise).clamp(0, 255) as u8;
        }
    }
    p.img
}

pub fn icon() -> Pixmap {
    let mut icon = Canvas::new(128, 128, 8);
    let frame = rounded(10., 10., 108., 108., 24.);
    icon.fill(&frame, INK, 255);
    let mut mask = Mask::new(1024, 1024).unwrap();
    mask.fill_path(&frame, FillRule::Winding, true, icon.t);
    let mut peaks = Canvas::new(128, 128, 8);
    peaks.t = peaks.t.pre_translate(2., -12.).pre_scale(1.24, 1.24);
    back(&mut peaks);
    icon.img.draw_pixmap(
        0,
        0,
        peaks.img.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        Some(&mask),
    );
    icon.stroke(&rounded(12., 12., 104., 104., 22.), 2., GOLD, 255);
    icon.img
}
