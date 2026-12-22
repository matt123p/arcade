use super::{ARRIVAL, BREAK_TIME, FULL, Flight, GUN_TIME, Guardian, Power};
use crate::{
    cabinets::art::{disk, facet, trace},
    canvas::{Canvas, Fonts, rounded},
    model::{color, ring, streak},
    render::Scene,
};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

const ICE: u32 = 0x44fffb;
const PINK: u32 = 0xff3289;
const WHITE: u32 = 0xfffbea;
const GOLD: u32 = 0xffb535;
const INK: u32 = 0x110e32;

pub fn marquee(c: &mut Canvas, x: f32) {
    c.dot(x + 109., 246., 91., 0xff687e, 255);
    for i in 0..8 {
        let y = 247. + i as f32 * 11.;
        c.line(
            &[(x + 18., y), (x + 200., y)],
            2. + i as f32 * 0.7,
            0x79228d,
            170,
        );
    }
    for i in 0..15 {
        let a = x - 240. + i as f32 * 32.;
        let h = 70. + (i * 87 % 146) as f32;
        c.fill(&rounded(a, 525. - h, 32., h, 0.), INK, 255);
        c.line(
            &[(a + 6., 533. - h), (a + 6., 511.)],
            3.,
            if i % 3 == 0 { ICE } else { PINK },
            185,
        );
    }
}

pub fn attract(s: &mut Scene, x: f32, t: f32) {
    jet(s, vec2(x + 14., 378. + 9. * (t * 2.).sin()), 1., 1.59, t);
}

fn jet(s: &mut Scene, p: Vec2, dir: f32, k: f32, t: f32) {
    let at = |x: f32, y: f32| p + vec2(dir * x, y) * k;
    for j in -1..=1 {
        let y = j as f32 * 8.;
        let end = at(-58. - 7. * (t * 33. + y).sin(), y * 1.6);
        s.beam(
            at(-15., y),
            end,
            5. * k,
            155.,
            if j == 0 { ICE } else { PINK },
        );
        s.beam(at(-15., y), at(-42., y * 1.3), 2. * k, 156., WHITE);
    }
    for d in [-1., 1.] {
        facet(
            s,
            [at(-34., d * 28.), at(18., 0.), at(-13., 0.)],
            158.,
            0x491a61,
        );
        facet(
            s,
            [at(-34., d * 28.), at(9., d * 7.), at(-21., d * 13.)],
            159.,
            PINK,
        );
        trace(
            s,
            &[at(-34., d * 28.), at(-10., d * 12.), at(18., d * 7.)],
            1.6 * k,
            160.,
            0xff9aa8,
        );
        facet(
            s,
            [at(-24., 0.), at(-8., d * 15.), at(36., 0.)],
            161.,
            if d < 0. { WHITE } else { 0xff752a },
        );
        facet(
            s,
            [at(-21., d * 3.), at(28., 0.), at(-9., d * 10.)],
            162.,
            0xe63653,
        );
        facet(s, [at(-5., d * 9.), at(18., 0.), at(-12., 0.)], 163., INK);
        s.beam(at(2., d * 5.), at(10., d * 2.), 2.3 * k, 164., ICE);
    }
    disk(s, p, 4. * k, 165., WHITE);
}

// Local hull coordinates keep the wings and armour mirrored as they animate.
struct HullArt<'a> {
    scene: &'a mut Scene,
    p: Vec2,
    scale: Vec2,
    z: f32,
}

impl HullArt<'_> {
    fn plate(&mut self, col: u32, points: &[(f32, f32)]) {
        let at = |&(x, y): &(f32, f32)| self.p + vec2(x, y) * self.scale;
        for edge in points[1..].windows(2) {
            facet(
                self.scene,
                [at(&points[0]), at(&edge[0]), at(&edge[1])],
                self.z,
                col,
            );
        }
    }

    fn strip(&mut self, col: u32, width: f32, points: &[(f32, f32)]) {
        let at = |&(x, y): &(f32, f32)| self.p + vec2(x, y) * self.scale;
        for pair in points.windows(2) {
            self.scene
                .beam(at(&pair[0]), at(&pair[1]), width, self.z, col);
        }
    }
}

pub fn lineup(s: &mut Scene, t: f32) {
    use super::Hull::*;
    for (i, hull) in [Dart, Wasp, Squid, Tank, Cruiser].into_iter().enumerate() {
        let p = vec2(
            300. + i as f32 * 150.,
            213. + (t * 2.5 + i as f32 * 1.5).sin() * 9.,
        );
        drone(s, p, hull, 1.55, t);
    }
}

fn drone(s: &mut Scene, p: Vec2, hull: super::Hull, scale: f32, t: f32) {
    use super::Hull::*;
    for side in [-1., 1.] {
        let mut h = HullArt {
            scene: s,
            p,
            scale: vec2(scale, side * scale.abs()),
            z: 134.,
        };
        match hull {
            Dart => {
                // A swept paper-plane scout with twin tail fins.
                h.plate(INK, &[(-32., 0.), (23., 20.), (13., 0.)]);
                h.plate(0x4782e9, &[(-30., 0.), (23., 20.), (8., 6.)]);
                h.plate(0xb7eeff, &[(-30., 0.), (8., 6.), (18., 0.)]);
                h.plate(0x342460, &[(-16., 0.), (5., 4.), (10., 0.)]);
                h.strip(ICE, 2., &[(-26., 2.), (22., 20.)]);
                h.strip(0x658aff, 3., &[(13., 4.), (26. + 3. * (t * 24.).sin(), 6.)]);
            }
            Wasp => {
                let flap = 27. + 6. * (t * 17. + p.x * 0.01).sin();
                h.plate(
                    0x602170,
                    &[(-8., 5.), (-2., flap), (23., flap - 5.), (11., 3.)],
                );
                h.plate(0xff78bf, &[(-8., 5.), (-2., flap), (6., flap - 9.)]);
                h.strip(PINK, 2., &[(-8., 5.), (-2., flap), (23., flap - 5.)]);
                h.plate(INK, &[(-25., 0.), (-12., 12.), (9., 10.), (28., 0.)]);
                h.plate(0xe73586, &[(-7., 0.), (0., 9.), (8., 8.), (23., 0.)]);
                h.strip(WHITE, 2., &[(-17., 3.), (-10., 7.), (-6., 6.)]);
                h.strip(GOLD, 2., &[(5., 0.), (9., 7.)]);
            }
            Squid => {
                for i in 0..2 {
                    let y = 4. + i as f32 * 8.;
                    let dy = 6. * (8. * t + i as f32 * 3.).sin();
                    h.strip(
                        0xba74ff,
                        4.,
                        &[(5., y), (17., y + dy), (26., y - dy), (35., y)],
                    );
                }
                h.plate(0x482186, &[(-27., 0.), (-18., 17.), (3., 23.), (13., 0.)]);
                h.plate(0x9a5aff, &[(-27., 0.), (-18., 17.), (-1., 20.), (-7., 0.)]);
                h.plate(INK, &[(-13., 0.), (-6., 14.), (9., 16.), (13., 0.)]);
                h.strip(0xd8adff, 2., &[(-26., 0.), (-18., 17.), (3., 23.)]);
                h.strip(0x7affd5, 4., &[(-4., 5.), (3., 8.)]);
            }
            Cruiser => {
                h.plate(INK, &[(-44., 0.), (-19., 34.), (25., 33.), (44., 0.)]);
                h.plate(0x156976, &[(-38., 0.), (-18., 29.), (19., 30.), (37., 0.)]);
                h.plate(0x45e6ac, &[(-35., 6.), (-15., 32.), (26., 30.), (10., 17.)]);
                h.plate(INK, &[(-22., 0.), (0., 13.), (17., 0.)]);
                h.strip(WHITE, 2., &[(-33., 6.), (-15., 30.), (19., 29.)]);
                h.strip(ICE, 4., &[(-41., 16.), (-19., 16.)]);
                h.strip(GOLD, 4., &[(-12., 2.), (1., 7.)]);
                for x in [9., 17., 25.] {
                    h.strip(INK, 3., &[(x, 15.), (x - 6., 24.)]);
                }
            }
            Escort | Shard => {
                let tint = if hull == Escort { 0x9aff4e } else { 0xff572d };
                let reach = if hull == Escort { 21. } else { 29. };
                h.plate(INK, &[(-24., 0.), (1., 20.), (reach, 12.), (10., 0.)]);
                h.plate(tint, &[(-21., 0.), (1., 17.), (reach, 12.), (0., 9.)]);
                h.strip(WHITE, 2., &[(-20., 0.), (0., 17.)]);
                h.plate(GOLD, &[(-10., 0.), (0., 6.), (8., 0.)]);
                h.strip(tint, 2., &[(12., 6.), (reach + 5. * (t * 22.).sin(), 4.)]);
            }
            Tank => {
                h.plate(INK, &[(-24., 0.), (-24., 18.), (15., 24.), (29., 0.)]);
                h.plate(
                    0x964324,
                    &[
                        (-19., 6.),
                        (-27., 24.),
                        (-15., 30.),
                        (23., 27.),
                        (29., 13.),
                        (18., 6.),
                    ],
                );
                h.plate(
                    0xff9227,
                    &[(-26., 22.), (-14., 29.), (22., 25.), (26., 17.)],
                );
                h.plate(0x38243e, &[(-37., 9.), (-37., 17.), (7., 17.), (7., 9.)]);
                h.strip(GOLD, 3., &[(-36., 10.), (-36., 16.)]);
                h.strip(WHITE, 2., &[(-22., 2.), (-13., 5.), (-6., 2.)]);
                for x in [0., 7., 14.] {
                    h.strip(GOLD, 2., &[(x, 10.), (x + 3., 15.)]);
                }
            }
        }
    }
}

mod guardians;

fn guardian(s: &mut Scene, g: &Guardian, stage: u32, t: f32) {
    let p = g.p;
    let tint = match stage {
        1 => PINK,
        2 => 0x9670ff,
        3 => 0xff6532,
        4 => 0xffb83e,
        5 => 0x69ffb9,
        6 => ICE,
        7 => 0xffdf55,
        8 => GOLD,
        9 => 0xff4292,
        _ => 0x808080 | (stage.wrapping_mul(0x9e3779) & 0x7f7f7f),
    };
    if stage == 7 || stage >= 10 {
        guardians::rotor(s, g.p, t, stage, tint);
    }
    let porcelain = if g.flash > 0. { WHITE } else { 0xcfd6ff };
    for side in [-1., 1.] {
        let mut h = HullArt {
            scene: s,
            p,
            scale: vec2(side, 1.),
            z: 125.,
        };
        match stage {
            1 => {
                // Kitsune. Hinged ears, lacquer cheek plates and a long snout.
                let ear = 99. + 7. * (t * 3.).sin();
                h.plate(INK, &[(20., -46.), (ear, -137.), (82., -4.), (45., 20.)]);
                h.plate(porcelain, &[(24., -47.), (ear, -137.), (75., -12.)]);
                h.plate(0xb22068, &[(40., -47.), (ear - 9., -110.), (66., -20.)]);
                h.strip(PINK, 3., &[(40., -47.), (ear - 9., -110.), (66., -20.)]);
                h.plate(0x3b2159, &[(0., -79.), (87., -28.), (78., 36.), (0., 98.)]);
                h.plate(porcelain, &[(0., -79.), (88., -26.), (23., 10.), (0., 0.)]);
                h.plate(0x8a86ca, &[(0., -78.), (18., -40.), (0., -10.)]);
                h.plate(INK, &[(12., 4.), (86., -27.), (63., 12.), (26., 24.)]);
                h.strip(GOLD, 5., &[(24., 9.), (42., 7.), (63., -7.)]);
                h.plate(porcelain, &[(0., 81.), (25., 23.), (104., 7.), (48., 61.)]);
                h.plate(0xe22960, &[(40., 28.), (103., 8.), (50., 40.)]);
                h.plate(0x7770b3, &[(0., 5.), (26., 27.), (17., 68.), (0., 76.)]);
                h.plate(INK, &[(0., 53.), (17., 55.), (0., 69.)]);
                h.strip(PINK, 3., &[(60., 46.), (116., 28.)]);
                h.strip(PINK, 2., &[(48., 58.), (104., 54.)]);
            }
            2 => {
                // Tidal. Broad articulated fins and trailing fibre-optic tails.
                let tip = -33. + 37. * (t * 3.).sin();
                for j in 0..2 {
                    let x = 14. + j as f32 * 22.;
                    h.strip(
                        0x976aff,
                        4.,
                        &[
                            (x, 26.),
                            (x + 12., 81.),
                            (x + 15. * (t * 4.).sin(), 118.),
                            (x + 22., 148. - j as f32 * 21.),
                        ],
                    );
                }
                h.plate(
                    INK,
                    &[
                        (9., -53.),
                        (100., -63.),
                        (197., tip),
                        (119., 63.),
                        (39., 47.),
                    ],
                );
                h.plate(
                    0x5241bb,
                    &[(32., -29.), (100., -63.), (197., tip), (94., 7.)],
                );
                h.plate(0x246acc, &[(94., 7.), (197., tip), (119., 63.)]);
                h.plate(0x673eae, &[(49., 16.), (94., 7.), (119., 63.), (32., 33.)]);
                h.strip(ICE, 3., &[(40., -46.), (100., -63.), (197., tip)]);
                for i in 0..3 {
                    let x = 82. + i as f32 * 18.;
                    h.strip(0xc98aff, 4., &[(x, -23.), (x + 12., 8. + tip * 0.28)]);
                }
                h.plate(0x15386d, &[(0., -87.), (52., -51.), (67., 0.), (0., 92.)]);
                h.plate(
                    0x469fe8,
                    &[(0., -86.), (52., -51.), (37., -20.), (0., -39.)],
                );
                h.plate(0x090f38, &[(0., -40.), (44., -21.), (35., 30.), (0., 59.)]);
                h.strip(ICE, 5., &[(9., -23.), (37., -11.), (53., -21.)]);
                h.strip(0x9b6bff, 3., &[(0., 76.), (37., 34.), (56., 9.)]);
            }
            3 => {
                // Inferno. Curved horns, angular eye sockets and moving jaws.
                let jaw = 7. * (t * 5.).sin();
                h.plate(
                    0x9a2c39,
                    &[
                        (40., -19.),
                        (77., -25.),
                        (130., -61.),
                        (108., -90.),
                        (62., -67.),
                    ],
                );
                h.plate(
                    0xff762c,
                    &[
                        (77., -49.),
                        (130., -61.),
                        (114., -114.),
                        (94., -142.),
                        (101., -92.),
                    ],
                );
                h.strip(
                    GOLD,
                    3.,
                    &[(60., -28.), (130., -61.), (114., -114.), (94., -142.)],
                );
                h.plate(
                    INK,
                    &[(0., -92.), (72., -64.), (94., 4.), (55., 45.), (0., 41.)],
                );
                h.plate(
                    0x992742,
                    &[(0., -92.), (66., -64.), (85., -29.), (0., -52.)],
                );
                h.plate(
                    0xff5b24,
                    &[(0., -48.), (89., -68.), (59., -34.), (12., -22.)],
                );
                h.plate(0x981b4b, &[(19., 13.), (93., -5.), (65., 33.), (31., 39.)]);
                h.strip(GOLD, 6., &[(16., -13.), (48., -19.), (64., -30.)]);
                h.plate(
                    INK,
                    &[(0., 37.), (59., 23.), (54., 78. + jaw), (0., 99. + jaw)],
                );
                h.plate(
                    0xd13924,
                    &[
                        (0., 79. + jaw),
                        (60., 59. + jaw),
                        (45., 92. + jaw),
                        (0., 103. + jaw),
                    ],
                );
                h.plate(porcelain, &[(30., 39.), (55., 31.), (41., 74.)]);
                for x in [3., 16.] {
                    h.plate(GOLD, &[(x, 41.), (x + 10., 40.), (x + 5., 57.)]);
                    h.plate(
                        porcelain,
                        &[(x, 74. + jaw), (x + 10., 72. + jaw), (x + 5., 57. + jaw)],
                    );
                }
            }
            4 => h.crab(t, tint),
            5 => h.moth(t, tint),
            6 => h.jelly(t, tint),
            8 => h.raptor(t, tint),
            9 => h.spider(t, tint),
            _ => h.z = 127.,
        }
        let y = if stage == 1 { -27. } else { 9. };
        h.plate(INK, &[(0., y - 24.), (19., y), (0., y + 24.)]);
        h.strip(tint, 3., &[(0., y - 24.), (19., y), (0., y + 24.)]);
        h.plate(
            if g.flash > 0. { WHITE } else { tint },
            &[(0., y - 15.), (11., y), (0., y + 15.)],
        );
    }
    let a = p - vec2(81., 157.);
    streak(s, a, a + Vec2::X * 162., 11., 141., color(INK, 1.));
    streak(
        s,
        a,
        a + Vec2::X * 162. * g.hp as f32 / g.max as f32,
        6.,
        142.,
        color(tint, 1.),
    );
}

fn badge(s: &mut Scene, p: Vec2, power: Power, size: f32) {
    let tint = match power {
        Power::Spread => 0x87ff65,
        Power::Rapid => GOLD,
    };
    let at = |x, y| p + vec2(x, y) * size;
    disk(s, p, 22. * size, 191., INK);
    let hex =
        std::array::from_fn::<_, 7, _>(|i| p + Vec2::from_angle(TAU * i as f32 / 6.) * 21. * size);
    trace(s, &hex, 2.5 * size, 192., tint);
    match power {
        Power::Spread => {
            for y in [-10., 0., 10.] {
                s.beam(at(-9., 0.), at(9., y), 3. * size, 193., tint);
            }
        }
        Power::Rapid => trace(
            s,
            &[at(4., -12.), at(-6., 1.), at(6., -1.), at(-4., 12.)],
            4. * size,
            193.,
            tint,
        ),
    }
}

// Keep the blast behind the jet, pickups and both kinds of ammunition.
pub fn explosion(s: &mut Scene, p: Vec2, u: f32) {
    const Z: f32 = 90.;
    let phase = p.x * 0.13 + p.y * 0.31;
    let shock = u.sqrt() * 131.;
    ring(s, p, Vec2::splat(shock), Z, color(GOLD, (1. - u).powi(2)));
    for i in 0..32 {
        let d = Vec2::from_angle(phase + i as f32 * 2.4);
        let a = p + d * shock * (0.65 + (i % 5) as f32 * 0.24) + Vec2::Y * u * u * 62.;
        streak(
            s,
            a,
            a + d * 39. * (1. - u),
            5. * (1. - u),
            Z,
            color([PINK, GOLD, WHITE][i % 3], 1. - u),
        );
    }

    // Stagger ignition so secondary fireballs bloom through the first flash.
    for i in 0..15 {
        let delay = (i % 5) as f32 * 0.048;
        let age = (u - delay) / (1. - delay);
        if age <= 0. {
            continue;
        }
        let d = Vec2::from_angle(phase + i as f32 * 2.4);
        let travel = 60. + (i % 4) as f32 * 24.;
        let center = p + d * travel * (1. - (1. - age).powi(3)) - Vec2::Y * age * age * 34.;
        let radius = (30. + (i % 3) as f32 * 6.) * (age * 8.).min(1.) * (1. - age);
        let tail = center - d * radius * 1.8;
        facet(
            s,
            [
                tail,
                center + d.perp() * radius * 0.82,
                center - d.perp() * radius * 0.82,
            ],
            Z,
            0xe92b33,
        );
        disk(s, center, radius, Z, 0xe92b33);
        disk(s, center - d * radius * 0.14, radius * 0.81, Z, 0xff711f);
        disk(s, center - d * radius * 0.27, radius * 0.58, Z, GOLD);
        disk(
            s,
            center - d * radius * 0.36,
            radius * 0.37 * (1. - age),
            Z,
            WHITE,
        );
    }
    let core = 50. * (1. - u).powi(2);
    disk(s, p, core, Z, GOLD);
    disk(s, p, core * 0.71, Z, WHITE);
    if u < 0.48 {
        s.beam(
            p - Vec2::X * shock,
            p + Vec2::X * shock,
            7. * (1. - u / 0.48).max(0.02),
            Z,
            GOLD,
        );
    }
}

impl Flight {
    pub fn backdrop(&self, c: &mut Canvas, f: &Fonts) {
        let (sky, mid, glow, sign, name) = [
            (0x0f0b38, 0x5d1d88, 0xfc457f, ICE, "KITSUNE"),
            (0x071636, 0x114b7b, 0x33d8c6, PINK, "TIDAL"),
            (0x220938, 0x902454, 0xff7438, GOLD, "INFERNO"),
        ][self.district];
        c.gradient(
            &rounded(0., 0., 1200., 800., 0.),
            80.,
            700.,
            &[(0., sky), (0.53, mid), (0.85, glow), (1., sky)],
        );
        let mut rng = fastrand::Rng::with_seed(37 + self.district as u64);
        for _ in 0..150 {
            c.dot(rng.f32() * 1200., 80. + rng.f32() * 340., 1.3, WHITE, 143);
        }
        let x = [865., 370., 625.][self.district];
        for i in 0..16 {
            c.dot(x, 331., 227. - i as f32 * 5., glow, 8);
        }
        c.dot(x, 331., 139., glow, 255);
        for j in -13..=13 {
            let y = j as f32 * 10.;
            let dx = (139. * 139. - y * y).sqrt();
            c.line(
                &[(x - dx, 331. + y), (x + dx, 331. + y)],
                if j < 0 { 8. } else { 5. },
                if j < 0 { WHITE } else { mid },
                if j < 0 { (-j * 9) as u8 } else { 168 },
            );
        }
        for layer in 0..3 {
            let mut x = 0.;
            while x < 1200. {
                let w = 36. + rng.f32() * 75.;
                let y = 322. + layer as f32 * 95. + rng.f32() * 218.;
                let col = [0x421956, 0x211747, 0x100e2b][layer];
                c.fill(&rounded(x, y, w, 800. - y, 1.), col, 218);
                c.line(&[(x + 9., y), (x + 9., y - 56.)], 2., col, 240);
                c.dot(x + 9., y - 56., 2., PINK, 255);
                for row in 0..13 {
                    for k in 0..(w / 13.) as usize {
                        if rng.f32() < 0.55 {
                            continue;
                        }
                        let a = x + k as f32 * 13. + 5.;
                        let b = y + 12. + row as f32 * 13.;
                        c.line(
                            &[(a, b), (a + 6., b)],
                            3.,
                            if row % 4 == 0 { sign } else { glow },
                            145,
                        );
                    }
                }
                x += w;
            }
        }
        for (x, h, label) in [(48., 305., name), (1064., 398., "ARCADE")] {
            c.fill(&rounded(x - 18., h - 28., 121., 550., 0.), INK, 255);
            let rect = rounded(x, h, 64., 262., 6.);
            c.fill(&rect, mid, 255);
            c.stroke(&rect, 3., sign, 240);
            for (i, ch) in label.chars().enumerate() {
                c.text(
                    &f.sans,
                    &ch.to_string(),
                    x + 32.,
                    h + 25. + i as f32 * 35.,
                    28.,
                    sign,
                    0.,
                );
            }
        }
    }

    pub fn draw(&self, s: &mut Scene, t: f32, dead: bool) {
        // Three speeds keep the skyline moving behind the combat plane.
        for i in 0..58 {
            let x = (i as f32 * 197. - t * (52. + (i % 3) as f32 * 66.)).rem_euclid(1260.) - 30.;
            let p = vec2(x, 128. + (i * 277 % 565) as f32);
            streak(s, p, p + vec2(13., -2.), 1.5, 66., color(0xffbcff, 0.53));
        }
        for layer in 0..2 {
            for i in 0..16 {
                let x = (i as f32 * 90. - t * (66. + layer as f32 * 100.)).rem_euclid(1440.) - 100.;
                let y = 561. + layer as f32 * 96. + (i * 73 % 97) as f32;
                let z = 71. + layer as f32 * 5.;
                streak(
                    s,
                    vec2(x, y),
                    vec2(x, 760.),
                    86.,
                    z,
                    color(if layer == 0 { 0x201840 } else { INK }, 1.),
                );
                for j in 0..4 {
                    let a = vec2(x - 36., y + 10. + j as f32 * 12.);
                    streak(
                        s,
                        a,
                        a + vec2(49., 0.),
                        3.,
                        z + 1.,
                        color(if i % 2 == 0 { PINK } else { ICE }, 0.55),
                    );
                }
            }
        }
        let bar = vec2(24., 103.);
        let progress = (self.time / ARRIVAL).min(1.);
        streak(s, bar, bar + Vec2::X * 1152., 5., 100., color(INK, 1.));
        streak(
            s,
            bar,
            bar + Vec2::X * 1152. * progress,
            3.,
            101.,
            color(
                if self.guardian.is_some() || self.split {
                    PINK
                } else {
                    ICE
                },
                1.,
            ),
        );
        for d in &self.drones {
            if let super::Path::Lane(lane) = d.path
                && d.p.x < 0.
                && d.speed > 0.
            {
                for x in [10., 22.] {
                    let p = vec2(x, lane);
                    trace(
                        s,
                        &[p - vec2(0., 10.), p + vec2(8., 0.), p + vec2(0., 10.)],
                        3.,
                        135.,
                        GOLD,
                    );
                }
            }
            drone(s, d.p, d.hull, -d.speed.signum(), t);
            if d.hull.hp() >= 6 {
                let left = d.p - vec2(20., d.hull.radius() + 6.);
                streak(s, left, left + Vec2::X * 40., 6., 144., color(INK, 1.));
                streak(
                    s,
                    left,
                    left + Vec2::X * 40. * d.hp as f32 / d.hull.hp() as f32,
                    3.,
                    145.,
                    color(GOLD, 1.),
                );
            }
        }
        if let Some(g) = &self.guardian {
            guardian(s, g, self.stage, t);
        }
        for pickup in &self.pickups {
            badge(s, pickup.p, pickup.power, 1. + 0.08 * (t * 9.).sin());
        }
        for b in &self.shots {
            let a = b.p - b.velocity * 0.036;
            let tint = if b.velocity.y.abs() > 100. || (self.spread > 0. && self.rapid <= 0.) {
                0x87ff65
            } else if self.rapid > 0. {
                GOLD
            } else {
                ICE
            };
            s.beam(a, b.p, 5., 148., tint);
            s.beam(a, b.p, 1.8, 149., WHITE);
        }
        if let Some(hit) = &self.gun_break {
            let u = hit.age / BREAK_TIME;
            for (active, tint, offset) in [(hit.spread, 0x87ff65, 18.), (hit.rapid, GOLD, 10.)] {
                if !active {
                    continue;
                }
                for side in [-1., 1.] {
                    let p = hit.origin
                        + vec2(
                            (offset - 14.) * 18. * u,
                            side * (offset + 104. * u) + 65. * u * u,
                        );
                    let axis = Vec2::from_angle(side * u * 12.) * 17. * (1. - u);
                    streak(s, p - axis, p + axis, 7., 168., color(tint, 1. - u));
                    streak(s, p - axis, p + axis, 2., 169., color(WHITE, 1. - u));
                    for j in 0..8 {
                        let dir = Vec2::from_angle(j as f32 * TAU / 8. + offset);
                        let spark = p + dir * 52. * u;
                        streak(s, spark, spark + dir * 10., 2., 169., color(GOLD, 1. - u));
                    }
                }
            }
        }
        if !dead {
            let scale = self.jet_scale();
            jet(s, self.jet, self.facing, scale, t);
            for side in [-1., 1.] {
                let mut h = HullArt {
                    scene: s,
                    p: self.jet,
                    scale: vec2(self.facing, side) * scale,
                    z: 166.,
                };
                for (active, y, tint) in [
                    (self.spread > 0., 18., 0x87ff65),
                    (self.rapid > 0., 10., GOLD),
                ] {
                    if active {
                        h.plate(
                            INK,
                            &[
                                (-22., y),
                                (-13., y + 5.),
                                (11., y + 4.),
                                (22., y),
                                (11., y - 4.),
                                (-13., y - 5.),
                            ],
                        );
                        h.strip(
                            tint,
                            3.,
                            &[(-17., y), (-9., y + 3.), (8., y + 3.), (14., y), (22., y)],
                        );
                        h.strip(WHITE, 1.7, &[(-8., y), (20., y)]);
                    }
                }
            }
            for (i, (power, remaining)) in [
                (Power::Spread, self.spread / GUN_TIME),
                (Power::Rapid, self.rapid / GUN_TIME),
            ]
            .into_iter()
            .enumerate()
            {
                if remaining <= 0. {
                    continue;
                }
                let left = if self.jet.y < 185. && self.jet.x < 355. {
                    944.
                } else {
                    44.
                };
                let p = vec2(left + i as f32 * 94., 133.);
                badge(s, p, power, 0.7);
                let a = p + vec2(18., 0.);
                streak(s, a, a + Vec2::X * 52., 8., 191., color(INK, 1.));
                streak(
                    s,
                    a,
                    a + Vec2::X * 52. * remaining,
                    4.,
                    192.,
                    color(WHITE, 1.),
                );
            }
            if self.grace > 0. {
                // Short launch and respawn protection.
                for i in 0..8 {
                    let angle = t * 3. + TAU * i as f32 / 8.;
                    let r = 41. * scale;
                    s.beam(
                        self.jet + Vec2::from_angle(angle) * r,
                        self.jet + Vec2::from_angle(angle + 0.32) * r,
                        2.,
                        169.,
                        ICE,
                    );
                }
            }
            if self.charge == FULL {
                for i in 0..6 {
                    disk(
                        s,
                        self.jet + Vec2::from_angle(t * 3. + TAU * i as f32 / 6.) * (35. * scale),
                        3.,
                        170.,
                        GOLD,
                    );
                }
            }
            if self.pulse > 0. {
                let r = (0.5 - self.pulse) * 2250.;
                for dr in [0., 12., 25.] {
                    ring(s, self.jet, Vec2::splat(r + dr), 190., color(ICE, 1.));
                }
            }
        }
        for b in &self.hostile {
            disk(s, b.p, 10., 201., INK);
            disk(s, b.p, 8., 202., PINK);
            disk(s, b.p, 5., 203., WHITE);
        }
    }
}
