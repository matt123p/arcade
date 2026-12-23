//! Small objects in the unused end of the road-marking atlas.
use super::*;
use crate::racing::race::{Track, WIDTH};

const COUNT: usize = 5;
fn slot(index: usize) -> f32 {
    795. + index as f32 * 90.
}

pub struct Prop {
    pos: Vec2,
    angle: f32,
    scale: f32,
    index: usize,
}

impl Prop {
    pub fn draw(&self, scene: &mut Scene, y: f32) {
        scene.circuit_sprite(
            self.pos,
            Vec2::from_angle(self.angle) * self.scale,
            vec2(slot(self.index), y),
            vec2(88., 76.),
        );
    }
}

// Seed independently of the opponents so the landmarks stay put on retries.
pub fn scatter(track: &Track) -> Vec<Prop> {
    let mut rng = fastrand::Rng::with_seed(410 + track.location as u64);
    let mut props: Vec<Prop> = Vec::new();
    for (side, offset) in [(-1., 25.), (1., 25.), (-1., 149.), (1., 149.)] {
        let mut s = 0.;
        let mut choices = [0, 1, 2, 3, 4];
        while s < track.length {
            rng.shuffle(&mut choices);
            for index in choices {
                let (p, dir) = track.sample(s);
                s += 103. + rng.f32() * 59.;
                let scale = 0.84 + rng.f32() * 0.80;
                let radius = 39. * scale;
                let pos = p + dir.perp() * side * (WIDTH + radius + offset + rng.f32() * 54.);
                if track
                    .path
                    .iter()
                    .any(|v| v.distance_squared(pos) < (WIDTH + radius + 16.).powi(2))
                    || track.hazards.iter().any(|h| {
                        matches!(h.kind, crate::racing::hazards::Kind::Area(_))
                            && (h.pos + h.dir * 118.).distance_squared(pos) < (radius + 65.).powi(2)
                    })
                    || props.iter().any(|other| {
                        other.pos.distance_squared(pos) < (radius + 39. * other.scale).powi(2)
                    })
                {
                    continue;
                }
                props.push(Prop {
                    pos,
                    index,
                    scale,
                    angle: rng.f32() * 1.7 - 0.85,
                });
            }
        }
    }
    props
}

pub fn paint(c: &mut Canvas, f: &Fonts, location: Location, y: f32) {
    let base = c.t;
    for i in 0..COUNT {
        c.t = base.pre_translate(slot(i), y);
        object(c, f, location, i);
    }
    c.t = base;
}

fn tile(c: &mut Canvas, w: f32, h: f32, color: u32) {
    c.fill(&rounded(3. - w / 2., 5. - h / 2., w, h, 5.), INK, 84);
    let face = rounded(-w / 2., -h / 2., w, h, 5.);
    c.fill(&face, color, 255);
    c.stroke(&face, 2., PAPER, 135);
}
fn disk(c: &mut Canvas, r: f32, color: u32) {
    c.dot(3., 5., r, INK, 88);
    c.dot(0., 0., r, color, 255);
    rim(c, 0., 0., r - 1., 2., PAPER, 118);
}

fn object(c: &mut Canvas, f: &Fonts, location: Location, i: usize) {
    use Location::*;
    let col = [0xff5756, 0x38afea, GOLD, 0x63d69d, 0xd689ff][i];
    match (location, i) {
        (Desktop, 0 | 1) | (Blackboard, 0) => {
            c.t = c.t.pre_scale(0.22, 0.34);
            pencil(c, 0., 0., 0., col);
        }
        (Desktop, 2) => {
            tile(c, 52., 52., 0xffe874);
            for y in [-10., 0., 10.] {
                c.line(&[(-16., y), (12. - y, y - 2.)], 2., INK, 150);
            }
            c.poly(&[(9., 26.), (26., 9.), (9., 9.)], PAPER);
        }
        (Desktop, _) => {
            tile(c, 46., 46., 0x374665);
            c.fill(&rounded(-19., -21., 38., 36., 6.), 0x657395, 255);
            c.text(
                &f.sans,
                if i == 3 { "W" } else { "A" },
                0.,
                -3.,
                23.,
                PAPER,
                0.,
            );
        }
        (Dining, 0 | 1) => {
            disk(c, 26., if i == 0 { 0xe59b53 } else { PAPER });
            if i == 0 {
                for (x, y) in [
                    (-12., -9.),
                    (5., -13.),
                    (15., 2.),
                    (-3., 4.),
                    (-14., 9.),
                    (6., 15.),
                ] {
                    c.dot(x, y, 3.6, 0x753732, 255);
                }
            } else {
                c.dot(-3., 1., 14., 0xffa51a, 255);
                c.dot(-6., -4., 5., GOLD, 255);
            }
        }
        (Dining, 2) => {
            tile(c, 51., 51., 0xcf7536);
            c.fill(&rounded(-21., -21., 42., 42., 6.), 0xffd28a, 255);
            c.fill(&rounded(-11., -8., 22., 16., 4.), GOLD, 255);
        }
        (Dining, _) => {
            rim(c, 25., 0., 10., 6., col, 255);
            disk(c, 25., col);
            c.dot(0., 0., 20., 0x582830, 255);
            rim(c, 0., 0., 18., 2., 0xc67847, 255);
            c.dot(-9., -7., 3., PAPER, 125);
        }
        (Bedroom, 0..=2) => brick(c, 0., 0., 0., col, if i == 0 { 3 } else { 2 }),
        (Bedroom, _) => {
            tile(c, 49., 49., if i == 3 { PAPER } else { 0xfd5460 });
            for (x, y) in [(-13., -13.), (13., 13.), (-13., 13.), (13., -13.), (0., 0.)]
                .into_iter()
                .take(i + 1)
            {
                c.dot(x, y, 4.5, INK, 255);
            }
        }
        (Snooker, 4) => {
            tile(c, 38., 38., 0x2885d3);
            c.dot(0., 0., 13., 0x89bde5, 255);
            c.dot(0., 0., 9., 0x356096, 255);
        }
        (Snooker, _) => {
            disk(c, 24., if i == 3 { INK } else { col });
            c.dot(0., 0., 12., PAPER, 255);
            c.text(&f.sans, ["3", "2", "1", "8"][i], 0., 0., 16., INK, 0.);
            c.dot(-12., -13., 5., PAPER, 158);
        }
        (Vinyl, 0 | 1) => {
            disk(c, 31., 0x151426);
            for r in [16., 21., 26.] {
                rim(c, 0., 0., r, 1., PAPER, 64);
            }
            c.dot(0., 0., 12., col, 255);
            c.dot(0., 0., 3., PAPER, 255);
        }
        (Vinyl, 2) => {
            tile(c, 39., 60., INK);
            for (y, r) in [(-15., 9.), (11., 15.)] {
                rim(c, 0., y, r, 2., GOLD, 255);
                c.dot(0., y, r / 2., 0x637291, 255);
            }
        }
        (Vinyl, _) => {
            tile(c, 69., 44., INK);
            c.fill(&rounded(-30., -17., 60., 27., 3.), col, 255);
            for x in [-15., 15.] {
                c.dot(x, 0., 8., INK, 255);
                c.dot(x, 0., 4., PAPER, 255);
            }
            c.line(&[(-19., 16.), (19., 16.)], 5., 0x64758c, 255);
        }
        (Backseat, 0 | 1) => {
            tile(c, 46., 58., INK);
            c.fill(&rounded(-18., -22., 36., 26., 3.), 0xf34939, 255);
            c.text(&f.sans, "PRESS", 0., -10., 10., PAPER, 0.);
            c.line(&[(-13., 15.), (13., 15.)], 5., 0x818ea0, 255);
        }
        (Backseat, 2) => {
            c.line(&[(-31., -10.), (31., -10.)], 6., GOLD, 255);
            for x in [-17., 17.] {
                c.dot(x, 1., 17., GOLD, 255);
                c.dot(x, 1., 14., INK, 255);
                c.line(&[(x - 8., 4.), (x, -6.)], 4., PAPER, 110);
            }
        }
        (Backseat, _) => {
            disk(c, 27., INK);
            c.dot(0., 0., 17., 0xb5c3d3, 255);
            for j in 0..5 {
                let v = Vec2::from_angle(TAU * j as f32 / 5.) * 10.;
                c.dot(v.x, v.y, 4., INK, 255);
            }
            c.dot(0., 0., 4., col, 255);
        }
        (Beach, 0 | 1) => {
            disk(c, 31., PAPER);
            for j in 0..8 {
                let a = Vec2::from_angle(j as f32 * TAU / 8.) * 31.;
                let b = a.rotate(Vec2::from_angle(TAU / 8.));
                c.poly(
                    &[(0., 0.), (a.x, a.y), (b.x, b.y)],
                    if j % 2 == 0 { col } else { PAPER },
                );
            }
            c.dot(0., 0., 5., GOLD, 255);
        }
        (Beach, 2 | 3) => {
            for j in 0..5 {
                let a = Vec2::from_angle(j as f32 * TAU / 5.);
                let b = a.perp() * 11.;
                c.poly(
                    &[(b.x, b.y), (a.x * 34., a.y * 34.), (-b.x, -b.y)],
                    0xf36e4d,
                );
                c.dot(a.x * 16., a.y * 16., 2., PAPER, 180);
            }
            c.dot(0., 0., 10., 0xff9757, 255);
        }
        (Beach, _) => {
            for j in 0..7 {
                let a = Vec2::from_angle(j as f32 * TAU / 7.);
                let b = a * 17. + a.perp() * 10.;
                c.poly(&[(0., 0.), (b.x, b.y), (a.x * 37., a.y * 37.)], 0x18935a);
                c.poly(
                    &[
                        (0., 0.),
                        (a.x * 37., a.y * 37.),
                        (a.x * 34. - b.x, a.y * 34. - b.y),
                    ],
                    0x63c64e,
                );
            }
            c.dot(0., 0., 6., 0xa86c42, 255);
        }
        (Blackboard, 1 | 2) => c.text(
            &f.serif,
            if i == 1 { "2 + 2" } else { "x²" },
            0.,
            0.,
            25.,
            PAPER,
            1.,
        ),
        (Blackboard, 3) => {
            tile(c, 64., 29., 0xdf975a);
            c.fill(&rounded(-27., -10., 54., 20., 3.), 0x845339, 255);
        }
        (Blackboard, _) => {
            c.line(
                &[(-28., -22.), (-28., 22.), (28., 22.), (-28., -22.)],
                8.,
                GOLD,
                245,
            );
            for j in 0..9 {
                let x = j as f32 * 5. - 22.;
                c.line(&[(x, 22.), (x, 26.)], 1., INK, 200);
            }
        }
        (Candy, 0 | 1) => {
            for side in [-1., 1.] {
                c.poly(&[(0., 0.), (side * 38., -17.), (side * 38., 17.)], col);
            }
            disk(c, 21., col);
            for x in [-9., 3.] {
                c.line(&[(x, -15.), (x + 6., 15.)], 6., PAPER, 215);
            }
        }
        (Candy, 2) => {
            tile(c, 64., 41., 0x793838);
            for x in [-20., 0., 20.] {
                for y in [-9., 9.] {
                    c.fill(&rounded(x - 9., y - 8., 17., 15., 3.), 0xb46445, 255);
                    c.line(&[(x - 6., y - 5.), (x + 5., y - 5.)], 2., GOLD, 115);
                }
            }
        }
        (Candy, _) => {
            rim(c, 2., 4., 19., 19., INK, 75);
            rim(c, 0., 0., 19., 20., 0xe0924c, 255);
            rim(c, 0., -2., 19., 16., col, 255);
            for j in 0..12 {
                let a = Vec2::from_angle(j as f32 * TAU / 12.) * 19.;
                c.line(
                    &[(a.x - 2., a.y), (a.x + 2., a.y - 4.)],
                    3.,
                    if j % 2 == 0 { GOLD } else { PAPER },
                    255,
                );
            }
        }
        (Space, 0 | 1) => {
            disk(c, 24., col);
            c.dot(-8., -6., 7., INK, 65);
            c.dot(9., 10., 5., INK, 70);
            c.line(&[(-36., 10.), (-10., 7.), (34., -10.)], 5., GOLD, 238);
        }
        (Space, 2) => {
            disk(c, 27., 0x727798);
            for (x, y, r) in [(-9., -8., 10.), (12., -3., 6.), (3., 13., 8.)] {
                c.dot(x, y + 2., r, PAPER, 80);
                c.dot(x, y, r, INK, 105);
            }
        }
        (Space, 3) => {
            c.poly(&[(-17., -8.), (-40., 0.), (-17., 8.)], GOLD);
            c.poly(&[(-22., -23.), (17., 0.), (-22., 23.)], 0xef5552);
            c.fill(&rounded(-21., -11., 49., 22., 11.), PAPER, 255);
            c.dot(10., 0., 8., INK, 255);
            c.dot(10., 0., 6., 0x59d6fa, 255);
        }
        (Space, _) => {
            for x in [-37., 13.] {
                c.fill(&rounded(x, -14., 24., 28., 2.), 0x3b73cf, 255);
                for j in 0..4 {
                    let a = x + 3. + 6. * j as f32;
                    c.line(&[(a, -14.), (a, 14.)], 1., PAPER, 185);
                }
                c.line(&[(x, 0.), (x + 24., 0.)], 1., PAPER, 185);
            }
            tile(c, 26., 36., GOLD);
            c.dot(0., 0., 9., PAPER, 255);
            c.dot(0., 0., 5., INK, 255);
        }
    }
}
