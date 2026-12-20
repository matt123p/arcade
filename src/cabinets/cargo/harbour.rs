use super::{CELL, COLS, Harbour, ROWS, pos};
use crate::{
    cabinets::art::{disk, facet},
    canvas::{Canvas, rounded},
    impact::Impact,
    model::{color, streak},
    render::Scene,
};
use glam::{Vec2, vec2};
use std::f32::consts::{PI, TAU};

const NAVY: u32 = 0x102d46;
const FOAM: u32 = 0xc9fffa;

impl Harbour {
    pub fn backdrop(&self, c: &mut Canvas, stage: u32) {
        let (shallow, deep) = [
            (0x1b9da8, 0x11648a),
            (0x3e8ab8, 0x214786),
            (0x7369af, 0x2f447c),
            (0x288d92, 0x154f67),
            (0x356486, 0x16294a),
        ][(stage as usize - 1) % 5];
        c.gradient(
            &rounded(0., 0., 1200., 800., 0.),
            100.,
            730.,
            &[(0., shallow), (1., deep)],
        );
        // The dock ends exactly half a cell from the outermost navigable lane.
        let min = pos(glam::IVec2::ZERO) - Vec2::splat(CELL / 2.);
        let max = min + vec2(COLS as f32, ROWS as f32) * CELL;
        for x in 1..COLS {
            let x = min.x + x as f32 * CELL;
            c.line(&[(x, min.y), (x, max.y)], 1., FOAM, 24);
        }
        for y in 1..ROWS {
            let y = min.y + y as f32 * CELL;
            c.line(&[(min.x, y), (max.x, y)], 1., FOAM, 24);
        }
        let sea = rounded(min.x, min.y, max.x - min.x, max.y - min.y, 4.);
        for (w, a) in [(28., 33), (16., 48), (7., 75)] {
            c.stroke(&sea, w, NAVY, a);
        }
        for x in [0., max.x] {
            for j in 0..28 {
                plank(c, x, 82. + j as f32 * 24., min.x, 24.);
            }
        }
        for y in [min.y - 28., max.y] {
            for j in 0..COLS {
                plank(c, min.x + CELL * j as f32, y, CELL, 28.);
            }
            for i in 0..9 {
                post(c, min.x + i as f32 * 136., y + 14.);
            }
        }
        for x in [26., 1174.] {
            for i in 0..7 {
                let y = 142. + 92. * i as f32;
                if i % 3 == 1 {
                    c.dot(x, y + 3., 17., NAVY, 155);
                    let ring = tiny_skia::PathBuilder::from_circle(x, y, 13.).unwrap();
                    c.stroke(&ring, 8., 0xfff8de, 255);
                    for d in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
                        let p = vec2(x, y);
                        c.line(
                            &[(p + d * 11.).into(), (p + d * 15.).into()],
                            6.,
                            0xf24d3e,
                            255,
                        );
                    }
                } else {
                    post(c, x, y);
                }
            }
        }
        for &cell in &self.piers {
            let p = pos(cell);
            c.fill(&rounded(p.x - 17., p.y - 14., 34., 34., 6.), NAVY, 162);
            plank(c, p.x - 17., p.y - 17., 34., 34.);
            post(c, p.x, p.y);
        }
    }

    pub fn draw(&self, s: &mut Scene, t: f32, hit: Option<Impact<Vec2>>) {
        crab(s, vec2(27., 372.), t);
        crab(s, vec2(1172., 556.), t + 3.);
        // Schools stay in the open shipping lanes, below the reflections.
        for (y, side) in [(161., 1.), (671., -1.)] {
            for i in 0..5 {
                let n = i as f32;
                let u = (t * 0.033 + 0.27 * side - 0.022 * n).rem_euclid(1.);
                let p = vec2(
                    600. + side * (u - 0.5) * 988.,
                    y + (u * TAU * 3.).sin() * 9. + (n * 2.3).sin() * 11.,
                );
                let alpha = (u.min(1. - u) * 15.).min(1.) * 0.36;
                let ink = color(NAVY, alpha);
                let tail = p - vec2(side * 7., 0.);
                let fin = tail - vec2(side * 5., 2. * (t * 7. + n).sin());
                for tri in [
                    [tail, p - Vec2::Y * 3., p + Vec2::X * side * 5.],
                    [tail, p + Vec2::Y * 3., p + Vec2::X * side * 5.],
                    [tail, fin - Vec2::Y * 3., fin + Vec2::Y * 3.],
                ] {
                    s.triangle(tri.map(|pt| pt.extend(26.)), ink);
                }
            }
        }
        // Light travels in short streaks across the water between moorings.
        for i in 0..95 {
            let u = t * 1.65 + i as f32 * 2.39;
            let p = vec2(
                81. + (i * 251 % 1034) as f32 + 6. * u.sin(),
                132. + (i * 149 % 571) as f32 + 2. * u.cos(),
            );
            if self
                .piers
                .iter()
                .any(|&cell| (pos(cell) - p).abs().max_element() < 28.)
            {
                continue;
            }
            let shine = 0.5 + 0.5 * u.cos();
            streak(
                s,
                p,
                p + Vec2::X * (4. + 10. * shine),
                1.6,
                30.,
                color(FOAM, 0.38 * shine),
            );
            let q = p + vec2(-3., 4.);
            streak(s, q, q + Vec2::X * 5., 1., 30., color(FOAM, 0.23 * shine));
        }
        if self.loaded < super::GOAL {
            pickup(s, pos(self.cargo), t, 1., false);
        }
        if let Some((p, life)) = self.bonus
            && (life > 1. || (t * 16.).sin() > 0.)
        {
            pickup(s, pos(p), t, 1., true);
        }
        let mut front: Option<Vec2> = None;
        for (i, &cell) in self.body.iter().enumerate() {
            let to = if i == 0 {
                cell + self.dir
            } else {
                self.body[i - 1]
            };
            let mut p = pos(cell).lerp(pos(to), self.fraction);
            if let Some(h) = hit {
                // The shock travels down the towline, starting at the tug.
                let u = ((h.progress - i as f32 * 0.032) * 1.8).clamp(0., 1.);
                p += vec2((u * TAU).sin() * 6., -(u * PI).sin() * 11.);
            }
            if let Some(prev) = front {
                let d = (prev - p).normalize_or_zero();
                rope(s, prev, p, 1.);
                barge(s, p, d, i, 1.);
            } else {
                tug(
                    s,
                    p,
                    self.dir.as_vec2(),
                    t,
                    1. + self.pickup * 0.34,
                    hit.is_some(),
                );
            }
            front = Some(p);
        }
        if let Some(h) = hit {
            let u = h.progress;
            for i in 0..20 {
                let dir = Vec2::from_angle(i as f32 * 2.4);
                let p = h.cause + dir * (11. + u * (28. + (i % 4) as f32 * 9.))
                    - Vec2::Y * (u * PI).sin() * 20.;
                disk(
                    s,
                    p,
                    (1. - u) * 4.,
                    140.,
                    if i % 2 == 0 { FOAM } else { 0x57cdec },
                );
            }
        }
    }
}

fn crab(s: &mut Scene, center: Vec2, t: f32) {
    let p = center + vec2(3. * (t * 1.5).cos(), 18. * (t * 0.9).sin());
    for side in [-1., 1.] {
        for i in 0..3 {
            let y = i as f32 * 4.;
            let foot = p + vec2(13. * side, y + (t * 10. + y).sin() * 2.);
            streak(
                s,
                p + vec2(4. * side, y - 4.),
                foot,
                2.4,
                32.,
                color(0xa23232, 1.),
            );
        }
        let claw = p + vec2(12. * side, -7. + side * (t * 4.).sin() * 2.);
        streak(s, p, claw, 3., 33., color(0xaa302d, 1.));
        disk(s, claw, 4.2, 34., 0xe33632);
        let eye = p + vec2(4. * side, -5.);
        disk(s, eye, 3.1, 38., 0xfff3d2);
        disk(s, eye, 1.8, 39., NAVY);
    }
    disk(s, p, 8.5, 35., 0x9f2830);
    disk(s, p - Vec2::Y, 7.7, 36., 0xff5339);
}

fn plank(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
    c.fill(&rounded(x, y, w, h, 0.), 0x633b39, 255);
    c.fill(&rounded(x + 1., y + 1., w - 2., h - 3., 2.), 0xbd7146, 255);
    c.fill(&rounded(x + 1., y + 1., w - 2., h - 6., 2.), 0xe59a59, 255);
    c.line(&[(x + 4., y + 3.), (x + w - 4., y + 3.)], 2., 0xffcf83, 255);
    c.line(
        &[(x + 6., y + h * 0.65), (x + w * 0.61, y + h * 0.65)],
        1.5,
        0xae5735,
        132,
    );
    for u in [x + 5., x + w - 5.] {
        c.dot(u, y + 8., 1.5, 0x693e38, 220);
    }
}

fn post(c: &mut Canvas, x: f32, y: f32) {
    c.dot(x, y + 2., 11., NAVY, 230);
    c.dot(x, y, 10., 0x623d38, 255);
    c.dot(x, y - 2., 8., 0xffcf8b, 255);
    c.dot(x, y - 2., 5., 0xc07848, 255);
    c.dot(x, y - 2., 3., 0xe9a462, 255);
}

// A local drawing frame keeps each boat's fittings aligned through corners.
struct Boat {
    p: Vec2,
    d: Vec2,
    k: f32,
}
impl Boat {
    fn at(&self, x: f32, y: f32) -> Vec2 {
        self.p + self.d.rotate(vec2(x, y)) * self.k
    }
    fn panel(&self, s: &mut Scene, bounds: [f32; 4], z: f32, col: u32) {
        let [left, top, right, bottom] = bounds;
        let [a, b, c, d] = [(left, top), (right, top), (right, bottom), (left, bottom)]
            .map(|(x, y)| self.at(x, y));
        facet(s, [a, b, c], z, col);
        facet(s, [a, c, d], z, col);
    }
}

fn rope(s: &mut Scene, a: Vec2, b: Vec2, k: f32) {
    streak(s, a, b, 5. * k, 60., color(NAVY, 1.));
    streak(s, a, b, 2.5 * k, 61., color(0xffda98, 1.));
}

fn barge(s: &mut Scene, p: Vec2, d: Vec2, i: usize, k: f32) {
    let b = Boat { p, d, k };
    let (base, lit) = [
        (0xd84e37, 0xff7651),
        (0x267bbb, 0x59bfff),
        (0x674aac, 0xb095ff),
        (0x04868b, 0x29d3bd),
    ][(i - 1) % 4];
    for (w, h, z, col) in [
        (14., 12., 66., NAVY),
        (12., 10., 67., 0x99b7c6),
        (10., 9., 68., base),
        (10., 7., 69., lit),
    ] {
        b.panel(s, [-w, -h, w, h], z, col);
    }
    for x in [-6., -2., 2., 6.] {
        b.panel(s, [x - 0.7, -6., x + 0.7, 6.], 70., base);
    }
    b.panel(s, [-10., -9., 10., -7.5], 71., 0xffefbe);
    for side in [-1., 1.] {
        disk(s, b.at(-11., side * 9.), 1.1 * k, 72., FOAM);
    }
}

fn tug(s: &mut Scene, p: Vec2, d: Vec2, t: f32, k: f32, hurt: bool) {
    let b = Boat { p, d, k };
    for side in [-1., 1.] {
        for i in 0..5 {
            let u = (t * 1.9 + i as f32 * 0.2).fract();
            let q = b.at(9. - 35. * u, side * (13. + u * 6.));
            streak(
                s,
                q,
                q + d * 5. * k,
                2.6 * k,
                54.,
                color(FOAM, 0.98 - u * 0.95),
            );
        }
    }
    for (r, z, col) in [(14., 80., NAVY), (12., 81., 0xf83e33), (9.5, 82., 0xffb038)] {
        let bow = b.at(4., 0.);
        disk(s, bow, r * k, z, col);
        b.panel(s, [-r, -r, 4., r], z, col);
    }
    for side in [-1., 1.] {
        for x in [-8., 4.] {
            disk(s, b.at(x, side * 12.), 3.3 * k, 83., NAVY);
            disk(s, b.at(x, side * 12.), 1.35 * k, 84., 0x7898a5);
        }
    }
    b.panel(s, [-4., -9., 10., 9.], 85., NAVY);
    b.panel(s, [-3., -8., 9., 8.], 86., 0xfff3d2);
    b.panel(s, [4., -7., 8., 7.], 87., 0x13577a);
    b.panel(s, [5., -6., 7., -1.], 88., 0x71eaff);
    b.panel(s, [5., 1., 7., 6.], 88., 0x71eaff);
    disk(s, b.at(-8., 0.), 4. * k, 89., NAVY);
    disk(s, b.at(-8., 0.), 2.5 * k, 90., 0xfb5d3d);
    let beacon = if hurt || (t * 8.).sin() > 0. {
        0xff3939
    } else {
        0xffae34
    };
    disk(s, b.at(0., 0.), 2.4 * k, 91., beacon);
    facet(
        s,
        [b.at(16., 0.), b.at(11., -3.), b.at(11., 3.)],
        92.,
        0xfff9d8,
    );
}

fn pickup(s: &mut Scene, center: Vec2, t: f32, k: f32, bonus: bool) {
    let p = center + Vec2::Y * (t * 3.).sin() * 2. * k;
    let b = Boat {
        p,
        d: Vec2::from_angle(0.09 * (t * 2.).sin()),
        k,
    };
    let u = (t * 0.8).fract();
    crate::model::ring(
        s,
        center,
        vec2(1., 0.72) * (16. + u * 10.) * k,
        48.,
        color(FOAM, 1. - u),
    );
    if bonus {
        for (r, z, col) in [
            (18., 56., 0x98422b),
            (16., 57., 0xffdb35),
            (10., 58., 0xffffab),
        ] {
            for i in 0..10 {
                let v = |j: usize| {
                    let a = TAU * j as f32 / 10. - PI / 2.;
                    p + Vec2::from_angle(a) * r * k * if j.is_multiple_of(2) { 1. } else { 0.52 }
                };
                facet(s, [p, v(i), v(i + 1)], z, col);
            }
        }
    } else {
        for (r, z, col) in [
            (14., 55., 0xfff4aa),
            (12., 56., 0x844226),
            (10., 57., 0xffbd36),
            (8., 58., 0xb45924),
        ] {
            b.panel(s, [-r, -r, r, r], z, col);
        }
        for d in [-1., 1.] {
            streak(
                s,
                b.at(-8., d * 8.),
                b.at(8., -d * 8.),
                3.2 * k,
                59.,
                color(0xffdf68, 1.),
            );
        }
    }
}

pub fn attract(s: &mut Scene, x: f32, t: f32) {
    let p = vec2(x + 5., 380. + 4. * (t * 2.).sin());
    let d = Vec2::from_angle(-0.54 + 0.07 * t.sin());
    let q = p - d * 58.;
    rope(s, p, q, 1.7);
    barge(s, q, d, 1, 1.55);
    tug(s, p, d, t, 2.05, false);
    pickup(s, vec2(x + 64., 341.), t, 1.25, false);
}
