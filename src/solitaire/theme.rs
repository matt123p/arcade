//! The same illustrated motifs are used on the faces, backs and deck picker.
mod scenes;
use crate::solitaire::art::{Canvas, GOLD, INK, WHITE, rounded};
use Theme::*;
use std::f32::consts::TAU;
use tiny_skia::{PathBuilder, Pixmap};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Theme {
    Easter,
    Xmas,
    Summer,
    Winter,
    Morning,
    Day,
    Evening,
    #[default]
    Night,
    Holiday,
    Cars,
    Boats,
    Planes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Appearance {
    pub theme: Theme,
    pub animate: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: Night,
            animate: true,
        }
    }
}

pub struct Palette {
    pub paper: u32,
    pub black: u32,
    pub red: u32,
    pub accent: u32,
    pub trim: u32,
    pub sky: u32,
}

impl Theme {
    pub const ALL: [Self; 12] = [
        Easter, Xmas, Summer, Winter, Morning, Day, Evening, Night, Holiday, Cars, Boats, Planes,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Easter => "Easter",
            Xmas => "Xmas",
            Summer => "Summer",
            Winter => "Winter",
            Morning => "Morning",
            Day => "Day",
            Evening => "Evening",
            Night => "Night",
            Holiday => "Holiday",
            Cars => "Cars",
            Boats => "Boats",
            Planes => "Planes",
        }
    }
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|t| t.name().eq_ignore_ascii_case(name))
    }

    pub fn palette(self) -> Palette {
        let (paper, black, red, accent, trim, sky) = match self {
            Easter => (0xf9edff, 0x372649, 0xc62b64, 0x9660bc, 0xe295b2, 0x784171),
            Xmas => (0xfff1da, 0x093831, 0xbc1d37, 0x06735d, 0xc09036, 0x126052),
            Summer => (0xfff2c9, 0x273324, 0xcb3b21, 0x448032, 0xe89a19, 0x447545),
            Winter => (0xe1f4ff, 0x123456, 0xc3264d, 0x397ac2, 0x6db3da, 0x3568a0),
            Morning => (0xffeadb, 0x382535, 0xc23e30, 0xb76456, 0xee9849, 0xbb665b),
            Day => (0xe9faff, 0x073460, 0xd03438, 0x2287bd, 0xe79940, 0x237cb3),
            Evening => (0xf7e5f7, 0x301843, 0xbe2548, 0x7246a2, 0xe18661, 0x853c73),
            Night => (0xf9f3e6, INK, 0xc63243, 0x165376, 0xc09043, 0x000000),
            Holiday => (0xdff9ef, 0x00353e, 0xd32e44, 0x008c82, 0xfb855b, 0x008b88),
            Cars => (0xf5f0e7, 0x1d2029, 0xcd2033, 0x515367, 0xe44c39, 0x924542),
            Boats => (0xe8efff, 0x122755, 0xc32339, 0x214f92, 0xd05142, 0x155088),
            Planes => (0xeeeffd, 0x172d48, 0xb92834, 0x486893, 0xd18945, 0x53679e),
        };
        Palette {
            paper,
            black,
            red,
            accent,
            trim,
            sky,
        }
    }

    pub fn back(self) -> Pixmap {
        let mut still = scenes::back(self);
        if matches!(self, Day | Morning | Summer) {
            still.draw_pixmap(
                0,
                0,
                self.motion_layer().as_ref(),
                &Default::default(),
                tiny_skia::Transform::identity(),
                None,
            );
        }
        still
    }

    pub fn layers(self) -> [Pixmap; 2] {
        [scenes::back(self), self.motion_layer()]
    }

    fn motion_layer(self) -> Pixmap {
        scenes::motion_layer(self)
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&t| t == self).unwrap()
    }

    // Keep the rank corners and pip field clear even on a ten.
    pub fn stationery(self, p: &mut Canvas) {
        let pal = self.palette();
        p.gradient(
            &rounded(0., 0., 100., 140., 0.),
            0.,
            140.,
            &[(0., 0xfffefa), (1., pal.paper)],
        );
        for _ in 0..2 {
            let t = p.t;
            p.line(&[(46., 12.5), (69., 12.5)], 0.75, pal.trim, 185);
            p.dot(46., 12.5, 1.2, pal.trim, 210);
            self.emblem(p, 83., 13., 0.90);
            match self {
                Cars => {
                    for i in 0..12 {
                        p.fill(
                            &rounded(5. + (i % 2) as f32 * 3., 34. + i as f32 * 3., 3., 3., 0.),
                            pal.black,
                            105,
                        );
                    }
                    p.line(&[(4., 34.), (4., 70.)], 1.3, pal.red, 205);
                }
                Boats | Planes => {
                    for i in 0..3 {
                        let y = 40. + i as f32 * 8.;
                        p.line(
                            &[(5., y), (10., y + 2.5)],
                            2.2,
                            if i == 1 { pal.red } else { pal.accent },
                            180,
                        );
                    }
                    p.line(&[(7.5, 62.), (7.5, 89.)], 0.7, pal.accent, 140);
                }
                _ => {
                    p.line(&[(7.5, 29.), (7.5, 61.)], 0.7, pal.accent, 125);
                    p.line(&[(7.5, 79.), (7.5, 111.)], 0.7, pal.accent, 125);
                    match self {
                        Winter => snowflake(p, 7.5, 70., 5., pal.accent),
                        Easter | Summer => flower(p, 7.5, 70., 4.5, pal.trim, pal.accent),
                        Xmas => holly(p, 7.5, 70., 0.5),
                        Holiday => {
                            p.line(&[(4., 75.), (10., 70.), (4., 65.)], 1.5, pal.accent, 155)
                        }
                        _ => p.star(7.5, 70., 4.4, pal.trim),
                    }
                }
            }
            p.t = t.pre_translate(100., 140.).pre_scale(-1., -1.);
        }
    }

    fn emblem(self, p: &mut Canvas, x: f32, y: f32, s: f32) {
        let t = p.t;
        p.t = t.pre_translate(x, y).pre_scale(s, s);
        match self {
            Easter => egg(p, 0., 0., 8., 0xe67aaa, 0xffdd79),
            Xmas => holly(p, 0., 0., 1.),
            Summer => flower(p, 0., 0., 10., 0xf9ad10, 0x78391d),
            Winter => snowflake(p, 0., 0., 10., 0x3685bd),
            Morning => {
                sun(p, 0., 2., 6., 0xf4a12b);
                p.fill(&rounded(-12., 2., 24., 9., 0.), 0xfffcf3, 255);
                for (y, w) in [(2., 12.), (5., 8.), (8., 4.)] {
                    p.line(&[(-w, y), (w, y)], 1.5, 0xc9553c, 255);
                }
            }
            Day => balloon(p, 0., -3., 6.5),
            Evening => skyline(p, 0., 0., 0.25),
            Night => {
                p.dot(-2., 0., 9., 0xe2aa48, 255);
                p.dot(1., -3., 7.7, 0xfffcf4, 255);
                p.star(7., -3., 4., 0x17477a);
                p.star(0., 2., 2.3, 0x17477a);
            }
            Holiday => palm(p, 0., 9., 0.43),
            Cars => car(p, 0., 3., 0.34),
            Boats => sail(p, 0., 7., 0.35),
            Planes => jet(p, 0., 1., 0.33, 0x3874a8),
        }
        p.t = t;
    }
}

fn ellipse(p: &mut Canvas, x: f32, y: f32, rx: f32, ry: f32, c: u32) {
    let t = p.t;
    p.t = t.pre_translate(x, y).pre_scale(rx, ry);
    p.dot(0., 0., 1., c, 255);
    p.t = t;
}

fn flower(p: &mut Canvas, x: f32, y: f32, r: f32, petals: u32, center: u32) {
    let t = p.t;
    for i in 0..10 {
        p.t = t.pre_translate(x, y).pre_rotate(i as f32 * 36.);
        ellipse(p, 0., -0.62 * r, 0.21 * r, 0.41 * r, petals);
    }
    p.t = t;
    p.dot(x, y, r * 0.46, center, 255);
}

fn egg(p: &mut Canvas, x: f32, y: f32, r: f32, c: u32, band: u32) {
    let t = p.t;
    p.t = t.pre_translate(x, y).pre_scale(r / 10., r / 10.);
    let mut b = PathBuilder::new();
    b.move_to(0., -13.);
    b.cubic_to(9., -13., 17., 12., 0., 12.);
    b.cubic_to(-17., 12., -9., -13., 0., -13.);
    p.fill(&b.finish().unwrap(), c, 255);
    p.line(
        &[(-8., 0.), (-4., 3.), (0., 0.), (4., 3.), (8., 0.)],
        2.,
        band,
        255,
    );
    for x in [-4., 0., 4.] {
        p.dot(x, -5., 1.2, WHITE, 255);
        p.dot(x, 7., 1., WHITE, 255);
    }
    p.t = t;
}

fn holly(p: &mut Canvas, x: f32, y: f32, s: f32) {
    let t = p.t;
    for side in [-1., 1.] {
        p.t = t.pre_translate(x, y).pre_scale(s * side, s);
        p.poly(
            &[
                (0., 2.),
                (0., -5.),
                (4., -4.),
                (10., -9.),
                (10., -2.),
                (13., 1.),
                (6., 2.),
                (4., 5.),
            ],
            0x097250,
        );
        p.line(&[(1., 2.), (8., -5.)], 0.8, 0x9ac96c, 255);
    }
    p.t = t;
    for (u, v) in [(-3., 3.), (3., 3.), (0., 7.)] {
        p.dot(x + s * u, y + s * v, 3.2 * s, 0xcf203b, 255);
    }
}

fn snowflake(p: &mut Canvas, x: f32, y: f32, r: f32, c: u32) {
    let t = p.t;
    for i in 0..6 {
        p.t = t
            .pre_translate(x, y)
            .pre_rotate(60. * i as f32)
            .pre_scale(r / 10., r / 10.);
        p.line(&[(0., 0.), (0., -10.)], 1.5, c, 255);
        p.line(&[(-3., -7.), (0., -4.), (3., -7.)], 1.4, c, 255);
    }
    p.t = t;
}

fn sun(p: &mut Canvas, x: f32, y: f32, r: f32, c: u32) {
    p.dot(x, y, r, c, 255);
    for i in 0..16 {
        let (u, v) = (i as f32 * TAU / 16.).sin_cos();
        p.line(
            &[
                (x + u * r * 1.25, y + v * r * 1.25),
                (x + u * r * 1.6, y + v * r * 1.6),
            ],
            r * 0.13,
            c,
            220,
        );
    }
}

fn balloon(p: &mut Canvas, x: f32, y: f32, r: f32) {
    let t = p.t;
    p.t = t.pre_translate(x, y).pre_scale(r / 20., r / 20.);
    p.fill(&rounded(-4., 29., 8., 6., 1.), 0x6a341f, 255);
    for side in [-1., 1.] {
        p.line(&[(side * 7., 22.), (side * 3., 30.)], 1.6, INK, 255);
    }
    for (w, c) in [(20., 0xd22e41), (14., 0xffda91), (7., 0xee5331)] {
        let mut b = PathBuilder::new();
        b.move_to(0., -20.);
        b.cubic_to(w * 1.12, -20., w * 1.42, 4., w * 0.34, 23.);
        b.line_to(-w * 0.34, 23.);
        b.cubic_to(-w * 1.42, 4., -w * 1.12, -20., 0., -20.);
        p.fill(&b.finish().unwrap(), c, 255);
    }
    p.line(&[(-7., 23.), (7., 23.)], 2., INK, 255);
    p.t = t;
}

fn skyline(p: &mut Canvas, x: f32, y: f32, s: f32) {
    let t = p.t;
    p.t = t.pre_translate(x, y).pre_scale(s, s);
    p.dot(13., -7., 20., 0xffb257, 255);
    for (i, h) in [21., 34., 25., 52., 30., 38., 20.].into_iter().enumerate() {
        let x = i as f32 * 12. - 42.;
        p.fill(&rounded(x, 25. - h, 12.5, h, 0.), 0x332855, 255);
        if i == 3 {
            p.poly(
                &[(x, 25. - h), (x + 6., 7. - h), (x + 12., 25. - h)],
                0x332855,
            );
        }
        for j in 0..(h / 6.) as usize {
            p.line(
                &[(x + 3., 22. - 6. * j as f32), (x + 6., 22. - 6. * j as f32)],
                1.75,
                0xffbd65,
                220,
            );
        }
    }
    p.t = t;
}

fn palm(p: &mut Canvas, x: f32, y: f32, s: f32) {
    let t = p.t;
    p.t = t.pre_translate(x, y).pre_scale(s, s);
    p.poly(
        &[
            (-13., 0.),
            (-10., -20.),
            (-2., -34.),
            (1., -34.),
            (-5., -17.),
            (-6., 0.),
        ],
        0x734727,
    );
    for (i, a) in [-118., -84., -49., -15., 32., 65., 104.]
        .into_iter()
        .enumerate()
    {
        p.t = t
            .pre_translate(x, y - 33. * s)
            .pre_scale(s, s)
            .pre_rotate(a);
        p.poly(
            &[
                (-1., 1.),
                (-4., -10.),
                (-4., -16.),
                (-3., -13.),
                (0., -20.),
                (6., -23.),
                (4., -18.),
                (3., -11.),
                (2., -14.),
                (2., -6.),
            ],
            if i % 2 == 0 { 0x064839 } else { 0x11815d },
        );
    }
    p.t = t;
}

fn car(p: &mut Canvas, x: f32, y: f32, s: f32) {
    let t = p.t;
    p.t = t.pre_translate(x, y).pre_scale(s, s);
    p.poly(
        &[(-27., -11.), (-16., -22.), (3., -22.), (17., -11.)],
        0xaa1427,
    );
    p.poly(
        &[(-23., -11.), (-15., -20.), (2., -20.), (14., -11.)],
        0xbfe9ee,
    );
    p.line(&[(-7., -20.), (-6., -12.)], 1.8, INK, 255);
    p.poly(
        &[
            (-36., -13.),
            (-27., -12.),
            (-18., -10.),
            (29., -12.),
            (36., -7.),
            (36., 1.),
            (-34., 1.),
        ],
        0xdb2232,
    );
    p.line(&[(-32., -5.), (32., -5.)], 1.8, 0xffc25e, 255);
    p.line(&[(-32., 0.), (35., 0.)], 2., 0x822638, 255);
    p.dot(33., -7., 2.4, 0xffefbe, 255);
    for x in [-22., 22.] {
        p.dot(x, 0., 7.8, INK, 255);
        p.dot(x, 0., 4.1, 0xdfe9ed, 255);
        p.dot(x, 0., 2.3, 0x475a70, 255);
    }
    p.t = t;
}

fn sail(p: &mut Canvas, x: f32, y: f32, s: f32) {
    let t = p.t;
    p.t = t.pre_translate(x, y).pre_scale(s, s);
    p.poly(&[(-28., -4.), (29., -4.), (20., 4.), (-20., 4.)], 0x172e56);
    p.line(&[(-23., 0.), (23., 0.)], 1.6, 0xf04e33, 255);
    p.line(&[(-3., -4.), (-3., -50.)], 1.7, INK, 255);
    p.poly(&[(-3., -42.), (-3., -50.), (12., -47.)], 0xe6293e);
    p.poly(&[(-6., -41.), (-6., -7.), (-25., -7.)], 0xf0493a);
    p.poly(&[(0., -40.), (26., -7.), (0., -7.)], 0xfff7df);
    p.stroke(
        &crate::solitaire::art::path(&[(0., -40.), (26., -7.), (0., -7.)], true),
        1.,
        0x356285,
        255,
    );
    p.t = t;
}

fn jet(p: &mut Canvas, x: f32, y: f32, s: f32, c: u32) {
    let t = p.t;
    p.t = t.pre_translate(x, y).pre_scale(s, s).pre_rotate(-19.);
    p.poly(
        &[(-6., 0.), (-26., -22.), (-17., -22.), (10., 0.)],
        0x9fc1d9,
    );
    p.poly(
        &[(-30., 2.), (-42., -16.), (-34., -16.), (-20., -3.)],
        0xf45639,
    );
    p.poly(
        &[
            (-38., -4.),
            (26., -6.),
            (36., -3.),
            (41., 2.),
            (36., 5.),
            (-19., 6.),
            (-35., 2.),
        ],
        c,
    );
    p.line(&[(-31., 0.), (37., 1.)], 1.6, 0xe63e2e, 255);
    p.poly(&[(5., 2.), (20., 3.), (-10., 24.), (-20., 24.)], 0xc3d9e6);
    p.poly(
        &[(-20., 24.), (-16., 20.), (-5., 20.), (-10., 24.)],
        0xf45639,
    );
    p.line(&[(26., -3.), (32., -3.)], 2.6, INK, 255);
    for i in 0..8 {
        p.dot(20. - i as f32 * 4., -2.6, 0.95, INK, 255);
    }
    p.t = t;
}

impl Theme {
    // Larger illustrations on the aces surround a clear central suit.
    pub fn ace(self, p: &mut Canvas, suit: usize, ink: u32) {
        let pal = self.palette();
        let ring = |radius| PathBuilder::from_circle(50., 70., radius).unwrap();
        let t = p.t;
        match self {
            Easter => {
                egg(p, 50., 70., 31., 0xc195d9, 0xffbbcf);
                for x in [26., 74.] {
                    flower(p, x, 96., 7., 0xff85a8, GOLD);
                }
            }
            Xmas => {
                p.stroke(&ring(27.), 8., 0x156747, 255);
                for i in 0..12 {
                    let (u, v) = (TAU * i as f32 / 12.).sin_cos();
                    p.t = t
                        .pre_translate(50. + 27. * u, 70. + 27. * v)
                        .pre_rotate(-30. * i as f32);
                    holly(p, 0., 0., 0.74);
                }
                p.t = t;
                p.star(50., 42., 10., GOLD);
            }
            Summer => {
                flower(p, 50., 70., 37., 0xf19b07, 0x99451b);
                flower(p, 50., 70., 32., 0xffca23, 0x99451b);
            }
            Winter => {
                snowflake(p, 50., 70., 36., 0x80c8ec);
                p.stroke(&ring(23.), 1.2, pal.accent, 200);
            }
            Morning => {
                sun(p, 50., 70., 23., 0xfaac3b);
                for i in 0..3 {
                    let y = 91. + i as f32 * 5.;
                    let dx = 29. - i as f32 * 6.;
                    p.line(&[(50. - dx, y), (50. + dx, y)], 2.8, pal.accent, 255);
                }
            }
            Day => balloon(p, 50., 58., 29.),
            Evening => {
                p.dot(50., 60., 28., 0xffc784, 255);
                skyline(p, 50., 91., 0.8);
            }
            Night => {
                p.dot(49., 70., 30., 0xf3b953, 255);
                p.dot(55., 65., 28., pal.paper, 255);
                for (x, y, r) in [
                    (74., 53., 5.),
                    (64., 42., 3.),
                    (80., 77., 4.),
                    (43., 39., 2.5),
                ] {
                    p.star(x, y, r, pal.accent);
                }
            }
            Holiday => {
                p.dot(50., 69., 30., 0xffcc73, 255);
                palm(p, 34., 91., 0.84);
                for i in 0..3 {
                    let y = 91. + i as f32 * 4.;
                    p.line(
                        &[(25., y), (45., y - 3.), (70., y + 2.), (82., y)],
                        2.,
                        pal.accent,
                        220,
                    );
                }
                flower(p, 67., 91., 7., 0xf56262, GOLD);
            }
            Cars => {
                p.stroke(&ring(28.), 9., pal.black, 255);
                for i in 0..24 {
                    p.t = t.pre_translate(50., 70.).pre_rotate(i as f32 * 15.);
                    p.fill(
                        &rounded(-3.5, if i % 2 == 0 { -32. } else { -28. }, 7., 4., 0.),
                        WHITE,
                        235,
                    );
                }
                p.t = t;
                p.stroke(&ring(34.), 1.4, pal.red, 255);
            }
            Boats => {
                for i in 0..8 {
                    p.t = t.pre_translate(50., 70.).pre_rotate(i as f32 * 45.);
                    p.line(&[(0., -16.), (0., -34.)], 3., pal.accent, 255);
                    p.dot(0., -34., 2.6, pal.accent, 255);
                }
                p.t = t;
                p.stroke(&ring(26.), 4., pal.black, 255);
                p.stroke(&ring(26.), 1., GOLD, 255);
            }
            Planes => {
                for side in [-1., 1.] {
                    p.t = t.pre_translate(50., 70.).pre_scale(side, 1.);
                    for i in 0..4 {
                        let y = i as f32 * 6. - 13.;
                        let x = 38. - 4. * i as f32;
                        p.poly(
                            &[(0., y), (x, y - 6.), (x - 3., y - 1.), (0., y + 5.)],
                            pal.accent,
                        );
                    }
                }
                p.t = t;
                p.stroke(&ring(20.), 3., pal.trim, 255);
                p.star(50., 98., 5., pal.trim);
            }
        }
        let y = match self {
            Day => 58.,
            Evening => 57.,
            _ => 70.,
        };
        p.dot(50., y, 18.8, WHITE, 255);
        p.suit(suit, 50., y, 29., ink, 255);
    }
}
