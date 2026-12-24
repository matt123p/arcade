use super::{CELL, COLS, GOAL, Garden, ROWS, pos};
use crate::{
    cabinets::art::{disk, facet, spot},
    canvas::{Canvas, rounded},
    impact::Impact,
    model::{Model, color, streak, tint},
    render::Scene,
};
use glam::{IVec2, Mat3, Vec2, ivec2, vec2, vec3};
use std::f32::consts::{PI, TAU};

fn leaf(c: &mut Canvas, p: Vec2, d: Vec2, ink: u32) {
    let n = d.perp() * 0.27;
    let a = p + d * 0.35;
    let b = p + d * 0.68;
    c.poly(
        &[
            p.into(),
            (a + n).into(),
            (b + n * 0.8).into(),
            (p + d).into(),
            (b - n * 0.8).into(),
            (a - n).into(),
        ],
        ink,
    );
    c.line(&[p.into(), (p + d * 0.76).into()], 1.7, 0xf3ff91, 116);
}

fn bloom(c: &mut Canvas, p: Vec2, r: f32, petals: u32) {
    let sunflower = r > 20.;
    let count = if sunflower { 14 } else { 6 };
    for i in 0..count {
        let a = i as f32 * TAU / count as f32;
        let v = p + Vec2::from_angle(a) * r * 0.65;
        c.dot(v.x, v.y + 2., r * 0.36, 0x78362c, 116);
        c.dot(v.x, v.y, r * 0.36, petals, 255);
    }
    c.dot(p.x, p.y, r * 0.54, 0xf79924, 255);
    if sunflower {
        c.dot(p.x, p.y, r * 0.45, 0x763523, 255);
        for i in 0..19 {
            let q = p + Vec2::from_angle(i as f32 * 2.4) * (i as f32).sqrt() * r * 0.085;
            c.dot(q.x, q.y, r * 0.045, 0xc57532, 255);
        }
    }
}

fn apple(c: &mut Canvas, p: Vec2, k: f32) {
    c.line(
        &[p.into(), (p + vec2(-4., -25.) * k).into()],
        4. * k,
        0x663535,
        255,
    );
    leaf(c, p - Vec2::Y * 17. * k, vec2(17., -9.) * k, 0x95d239);
    for side in [-1., 1.] {
        let x = p.x + side * 6. * k;
        c.dot(x, p.y, 14. * k, 0xa82c44, 255);
        c.dot(x, p.y - 4. * k, 13. * k, 0xf44346, 255);
    }
    c.dot(p.x - 8. * k, p.y - 9. * k, 4. * k, 0xffc68a, 255);
}

fn pumpkin(c: &mut Canvas, p: Vec2, r: f32) {
    c.line(
        &[
            p.into(),
            (p + vec2(0., -r)).into(),
            (p + vec2(0.23, -1.15) * r).into(),
        ],
        r * 0.25,
        0x4b6624,
        255,
    );
    for i in [-2, 2, -1, 1, 0] {
        let x = p.x + i as f32 * r * 0.45;
        let h = r * (1. - (i as f32).abs() * 0.1);
        c.gradient(
            &rounded(x - r * 0.45, p.y - h, r * 0.9, h * 2., r * 0.45),
            p.y - h,
            p.y + h,
            &[(0., 0xffcb49), (0.48, 0xff7c15), (1., 0xb33a23)],
        );
        c.line(
            &[
                (x - r * 0.21, p.y - h * 0.51),
                (x - r * 0.27, p.y - h * 0.22),
            ],
            r * 0.09,
            0xffed8b,
            205,
        );
    }
}

fn countryside(c: &mut Canvas) {
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        84.,
        354.,
        &[(0., 0x62cfe2), (0.6, 0xffec99), (1., 0xffb659)],
    );
    c.dot(763., 151., 54., 0xffefa0, 130);
    c.dot(763., 151., 42., 0xfff7c6, 255);
    let mut rng = fastrand::Rng::with_seed(8721);
    for side in [0, 1] {
        let x = |a: f32| if side == 0 { a } else { 1200. - a };
        // Bands of field and a pale fence seen through the trees.
        for (u, y, r, tint) in [
            (40., 493., 220., 0x79b95e),
            (184., 493., 194., 0x519660),
            (35., 559., 212., 0xadd442),
        ] {
            c.dot(x(u), y + side as f32 * 25., r, tint, 255);
        }
        for i in 0..9 {
            let u = i as f32 * 25.;
            c.line(
                &[(x(86.), 368.), (x((u - 100.) * 3.), 538.)],
                9.,
                0x699e37,
                170,
            );
        }
        for y in [409., 440.] {
            c.line(&[(x(0.), y), (x(160.), y)], 12., 0xf0c77c, 255);
        }
        for i in 0..6 {
            let u = x(14. + i as f32 * 32.);
            c.poly(
                &[
                    (u - 10., 500.),
                    (u - 10., 393.),
                    (u, 382.),
                    (u + 10., 393.),
                    (u + 10., 500.),
                ],
                0xffe7a7,
            );
            c.dot(u, 409., 2.5, 0xb77e4d, 255);
        }
        c.line(
            &[(x(-20.), 485.), (x(5.), 257.), (x(32.), 165.)],
            48.,
            0x68352a,
            255,
        );
        c.line(
            &[(x(6.), 284.), (x(55.), 204.), (x(153.), 154.)],
            22.,
            0x915132,
            255,
        );
        for i in 0..19 {
            let u = i as f32 * 19.;
            let y = 232. - u * 0.54 + 18. * rng.f32();
            c.dot(x(u), y - 34., 46., 0x145942, 255);
            c.dot(x(u), y - 52., 49., 0x308347, 255);
            c.dot(x(u), y - 81., 55., 0x60ae36, 255);
        }
        for i in 0..90 {
            let u = rng.f32() * 290.;
            let y = 85. + rng.f32() * (154. - u * 0.48);
            leaf(
                c,
                vec2(x(u), y),
                vec2(x(u + 21.) - x(u), rng.f32() * 35. - 14.),
                [0xb5df35, 0x84c638, 0x389b46][i % 3],
            );
        }
        for (u, y, k) in [
            (21., 218., 0.87),
            (74., 144., 0.89),
            (105., 212., 1.),
            (163., 124., 0.72),
            (47., 261., 0.73),
        ] {
            apple(c, vec2(x(u), y + side as f32 * 9.), k);
        }
        for i in 0..14 {
            let u = i as f32 * 15.;
            c.dot(x(u), 506. + rng.f32() * 53., 54., 0x317e44, 255);
        }
        for i in 0..42 {
            let u = rng.f32() * 145.;
            let y = 490. + rng.f32() * 224.;
            leaf(
                c,
                vec2(x(u), y),
                vec2(rng.f32() * 70. - 35., -20. - rng.f32() * 42.),
                [0x4faa39, 0x81ca31, 0x1f894c][i % 3],
            );
        }
        for (u, y, r) in [(36., 491., 30.), (99., 551., 24.), (28., 598., 19.)] {
            let p = vec2(x(u), y + side as f32 * 23.);
            c.line(&[p.into(), (p + Vec2::Y * 145.).into()], 7., 0x286537, 255);
            for d in [-1., 1.] {
                leaf(
                    c,
                    p + vec2(0., r * 2.4 + d * 12.),
                    vec2(35. * d, -24.),
                    0x7cb92c,
                );
            }
            bloom(c, p, r, 0xffd22c);
        }
    }
    c.fill(&rounded(0., 670., 1200., 90., 0.), 0x195c3e, 255);
    for i in 0..96 {
        let x = i as f32 * 13.;
        let y = 702. + rng.f32() * 25.;
        c.dot(x, y, 41., 0x347a35, 255);
        leaf(
            c,
            vec2(x, y + 18.),
            vec2(rng.f32() * 60. - 30., -39. - rng.f32() * 25.),
            0x71b839,
        );
    }
    for x in [58., 1140.] {
        pumpkin(c, vec2(x, 678.), 39.);
        pumpkin(c, vec2(x + 42., 700.), 25.);
    }
    for i in 0..57 {
        let x = i as f32 * 22.;
        let y = 752. + rng.f32() * 17.;
        c.dot(x, y, 34., 0x123e35, 255);
        leaf(
            c,
            vec2(x, y),
            vec2(rng.f32() * 75. - 38., -30. - rng.f32() * 22.),
            [0x2c8c48, 0x4f9d32, 0x12674a][i % 3],
        );
        if i % 3 == 0 {
            bloom(
                c,
                vec2(x, y - 34.),
                9. + rng.f32() * 7.,
                [0xfffbdd, 0xff7592, 0xffbc45][i / 3 % 3],
            );
        }
    }
}

impl Garden {
    pub fn backdrop(&self, c: &mut Canvas, stage: u32) {
        countryside(c);
        let min = pos(IVec2::ZERO) - Vec2::splat(CELL / 2.);
        let size = vec2(COLS as f32, ROWS as f32) * CELL;
        let frame = |d: f32| {
            rounded(
                min.x - d,
                min.y - d,
                size.x + 2. * d,
                size.y + 2. * d,
                d + 2.,
            )
        };
        c.fill(&frame(20.), 0x172c20, 155);
        c.fill(&frame(16.), 0x653425, 255);
        c.fill(&frame(13.), 0xc27439, 255);
        c.stroke(&frame(11.), 3., 0xffcb68, 255);
        c.fill(&frame(5.), 0x573323, 255);
        let colors = [
            [0x226050, 0x286d54],
            [0x205568, 0x26636d],
            [0x365747, 0x3c624b],
            [0x414767, 0x484f73],
            [0x235857, 0x29635d],
        ][(stage as usize - 1) % 5];
        for y in 0..ROWS {
            for x in 0..COLS {
                let cell = ivec2(x, y);
                let p = pos(cell);
                c.fill(
                    &rounded(p.x - CELL * 0.5, p.y - CELL * 0.5, CELL, CELL, 0.),
                    colors[((x + y) % 2) as usize],
                    255,
                );
                if (x * 13 + y * 9) % 17 == 1 {
                    c.line(
                        &[(p.x - 4., p.y - 2.), (p.x, p.y + 3.), (p.x + 3., p.y - 5.)],
                        2.,
                        0xb8ed92,
                        55,
                    );
                }
            }
        }
    }

    fn walls(&self, s: &mut Scene) {
        let size = vec2(COLS as f32, ROWS as f32) * CELL + Vec2::splat(18.);
        let mut fence = Model {
            scene: s,
            origin: pos(IVec2::ZERO)
                .lerp(pos(ivec2(COLS - 1, ROWS - 1)), 0.5)
                .extend(8.),
            matrix: Mat3::IDENTITY,
        };
        for side in [-0.5, 0.5] {
            let y = size.y * side;
            fence.body([size.x * side, 0., 4.], [10., size.y, 8.], 3., 0xb46936);
            fence.body([0., y, 4.], [size.x + 10., 10., 8.], 3., 0xc27439);
            for i in 0..=8 {
                let x = size.x * (i as f32 / 8. - 0.5);
                fence.drum([x, y, 9.], 4.5, 2., glam::Vec3::Z, 0x884119);
                fence.drum([x, y - 0.7, 10.5], 3., 1., glam::Vec3::Z, 0xffd578);
            }
        }
        for &cell in &self.stones {
            let p = pos(cell);
            let mut block = Model {
                scene: s,
                origin: p.extend(25.),
                matrix: Mat3::IDENTITY,
            };
            block.body([0., 1., 2.], [26., 26., 4.], 5., 0x31304a);
            block.body([0., -0.5, 6.], [25., 25., 12.], 7., 0x9399ac);
            block.body([-1., -2., 12.], [18., 17., 2.], 4., 0xb9bfcb);
            block.drum([-4., -5., 13.], 2., 0.5, glam::Vec3::Z, 0xeae3d8);
            block.drum([4., 1., 13.], 2.6, 0.5, glam::Vec3::Z, 0x80879b);
        }
    }

    pub fn draw(&self, s: &mut Scene, t: f32, hit: Option<Impact<Vec2>>, ready: bool) {
        self.walls(s);
        wildlife(s, t);
        if ready {
            mascot(s, 600., 234., t);
            return;
        }
        let k = CELL / 34.;
        if self.eaten < GOAL {
            fruit(s, pos(self.fruit), self.eaten % 3, t, k);
        }
        if let Some((cell, life)) = self.bonus
            && (life > 1. || (t * 16.).sin() > 0.)
        {
            fruit(s, pos(cell), 3, t, k);
        }
        let mut last = None;
        for i in (0..self.body.len()).rev() {
            let cell = self.body[i];
            let to = if i == 0 {
                cell + self.dir
            } else {
                self.body[i - 1]
            };
            let mut p = pos(cell).lerp(pos(to), self.fraction);
            if let Some(h) = hit {
                let u = ((h.progress - i as f32 * 0.032) * 1.8).clamp(0., 1.);
                p += vec2((u * TAU).sin() * 5., -(u * PI).sin() * 10.);
            }
            if let Some(prev) = last {
                streak(s, prev, p, 19. * k, 68., color(0x72ad32, 1.));
            }
            last = Some(p);
            if i == 0 {
                head(
                    s,
                    p,
                    self.dir.as_vec2(),
                    t,
                    k * (1. + self.bite * 0.44),
                    hit.is_some(),
                );
            } else {
                segment(s, p, (to - cell).as_vec2(), i, t, k);
            }
        }
    }
}

fn wildlife(s: &mut Scene, t: f32) {
    // Only the strip of sky above the frame is open to the drifting clouds.
    for i in 0..4 {
        let x = 305. + (i as f32 * 151. + t * (9. + i as f32 * 1.6)).rem_euclid(590.);
        let y = 113. + (i as f32 * 3.7).sin() * 8.;
        let k = ((x - 305.).min(895. - x) / 56.).min(1.);
        for (dx, dy, r) in [
            (-22., 4., 11.),
            (-9., -3., 16.),
            (7., 1., 13.),
            (20., 5., 9.),
        ] {
            disk(s, vec2(x + dx * k, y + dy * k), r * k, 21., 0xfff9dc);
        }
    }
    for i in 0..6 {
        let a = i as f32 * 2.35 + t * (0.86 + i as f32 * 0.046);
        let x = 64. + 39. * a.sin();
        let p = vec2(
            if i % 2 == 0 { x } else { 1200. - x },
            296. + (i / 2) as f32 * 130. + 53. * (a * 1.65).cos(),
        );
        butterfly(s, p, a, 0.7 + (i % 3) as f32 * 0.21);
    }
    for i in 0..30 {
        let a = i as f32 * 3.75;
        let x = 21. + (i * 137 % 1150) as f32 + 8. * (a + t).cos();
        let y = 719. + 16. * (a + t * 1.4).sin();
        disk(
            s,
            vec2(x, y),
            1.6 + 1.15 * (a + t * 3.).sin(),
            33.,
            0xfff1a0,
        );
    }
}

fn butterfly(s: &mut Scene, p: Vec2, t: f32, k: f32) {
    let flap = 0.35 + 0.65 * (t * 8.).sin().abs();
    for side in [-1., 1.] {
        let w = side * k * flap;
        let v = p + vec2(7. * w, -4. * k);
        disk(s, v, 7. * w.abs(), 40., 0x212754);
        disk(s, v, 5.5 * w.abs(), 41., 0x50eaff);
        disk(s, v + vec2(2. * w, -2. * k), 2. * w.abs(), 42., 0xeaffde);
        disk(s, p + vec2(5. * w, 4. * k), 5. * w.abs(), 42., 0x9676ff);
    }
    streak(
        s,
        p - Vec2::Y * 6. * k,
        p + Vec2::Y * 6. * k,
        3. * k,
        43.,
        color(0x182341, 1.),
    );
}

// A lit hemisphere, with the rim on the board. Keep the painter's layer
// constant so the eyes and markings can be drawn on the curved surface.
fn dome(s: &mut Scene, p: Vec2, r: f32, z: f32, rgb: u32) {
    let sun = vec3(-0.42, -0.56, 0.71).normalize();
    let half = (sun + glam::Vec3::Z).normalize();
    let vertex = |v: Vec2, h: f32| {
        let normal = (v * (1. - h * h).sqrt()).extend(h);
        let light = 0.43 + 0.56 * normal.dot(sun).max(0.) + 0.16 * h;
        let shine = 0.61 * normal.dot(half).max(0.).powi(32);
        (
            (p + normal.truncate() * r).extend(z),
            tint(rgb, light, shine),
            h * r,
        )
    };
    let directions: [Vec2; 16] = std::array::from_fn(|i| Vec2::from_angle(TAU * i as f32 / 16.));
    let mut ring = directions.map(|d| vertex(d, 0.));
    for h in [0.45, 0.76, 0.92, 1.] {
        let next = directions.map(|d| vertex(d, h));
        for i in 0..16 {
            let j = (i + 1) % 16;
            let mut draw = |v: [(glam::Vec3, [f32; 4], f32); 3]| {
                s.relief_triangle(v.map(|a| a.0), v.map(|a| a.1), v.map(|a| a.2));
            };
            draw([ring[i], ring[j], next[i]]);
            if h < 1. {
                draw([next[i], ring[j], next[j]]);
            }
        }
        ring = next;
    }
}

fn segment(s: &mut Scene, p: Vec2, d: Vec2, i: usize, t: f32, k: f32) {
    for side in [-1., 1.] {
        let a = t * 17. - i as f32 * 1.25 + side * PI * 0.5;
        let knee = p + (d.perp() * side * 18. + d * a.sin() * 5.) * k;
        let foot = knee + (d.perp() * side * (5. + 2. * a.cos()) - d * 5.) * k;
        for (u, v) in [(p, knee), (knee, foot)] {
            streak(s, u, v, 4. * k, 65., color(0x49202a, 1.));
            streak(s, u, v, 2. * k, 66., color(0xffae37, 1.));
        }
        disk(s, foot, 2.7 * k, 67., 0xffbc42);
    }
    disk(s, p + vec2(0., 2. * k), 16. * k, 70., 0x102e34);
    dome(
        s,
        p,
        15. * k,
        72.,
        if i.is_multiple_of(2) {
            0xa5e63e
        } else {
            0xd2f655
        },
    );
    spot(s, p + vec2(4., 2.) * k, 2.6 * k, 73., 14. * k, 0x7ab52b);
}

fn head(s: &mut Scene, p: Vec2, d: Vec2, t: f32, k: f32, hurt: bool) {
    let at = |x, y| p + (d * x + d.perp() * y) * k;
    for side in [-1., 1.] {
        let end = at(
            21. + (t * 5. + side).cos() * 2.,
            side * (16. + (t * 4.).sin() * 2.),
        );
        streak(s, at(6., side * 8.), end, 2.5 * k, 76., color(0x402033, 1.));
        disk(s, end, 3.4 * k, 77., 0xffd250);
    }
    disk(s, p, 18. * k, 80., 0x482539);
    dome(s, p, 16. * k, 82., 0xff7932);
    for side in [-1., 1.] {
        let eye = at(4., side * 8.);
        spot(s, eye, 6.6 * k, 83., 13. * k, 0xfffcec);
        if hurt {
            for h in [-1., 1.] {
                let v = vec2(3., h * 3.) * k;
                streak(s, eye - v, eye + v, 2. * k, 85., color(0x16253a, 1.));
            }
        } else {
            spot(s, eye + d * 2. * k, 4. * k, 84., 13. * k, 0x193244);
            spot(
                s,
                eye + d * k - vec2(0., 1.) * k,
                1.5 * k,
                85.,
                13. * k,
                0xffffff,
            );
        }
    }
}
fn fruit(s: &mut Scene, p: Vec2, kind: usize, t: f32, k: f32) {
    let p = p + vec2(0., (t * 3.).sin() * 2.);
    let at = |x, y| p + vec2(x, y) * k;
    let (base, lit) = [
        (0xbd1948, 0xff4561),
        (0xe55818, 0xff992a),
        (0x7130c5, 0xd573ff),
        (0xee9006, 0xffea40),
    ][kind];
    disk(s, at(0., 3.), 15. * k, 57., 0x183e38);
    disk(s, p, 14. * k, 58., base);
    dome(s, p, 13.5 * k, 59., lit);
    if kind == 3 {
        disk(s, at(0., -8.), 9. * k, 59., lit);
    }
    streak(
        s,
        at(0., -10.),
        at(2., -19.),
        3. * k,
        60.,
        color(0x753622, 1.),
    );
    facet(
        s,
        [at(1., -14.), at(11., -20.), at(10., -13.)],
        61.,
        0x75ee5b,
    );
    spot(s, at(-5., -6.), 2.4 * k, 62., 11. * k, 0xfff2c5);
}

fn mascot(s: &mut Scene, x: f32, y: f32, t: f32) {
    for i in 0..5 {
        let p = vec2(
            x - 74. + i as f32 * 26.,
            y + (i as f32 * 1.12 - t * 2.).sin() * 14.,
        );
        if i == 4 {
            head(s, p, Vec2::X, t, 1.32, false);
        } else {
            segment(s, p, Vec2::X, i, t, 1.13);
        }
    }
    fruit(s, vec2(x + 73., y - 12.), 0, t, 1.25);
}

pub fn attract(s: &mut Scene, x: f32, t: f32) {
    mascot(s, x, 380., t);
    butterfly(
        s,
        vec2(x + 15. * t.sin(), 335. + 7. * (t * 2.).sin()),
        t,
        0.92,
    );
}

pub fn marquee(c: &mut Canvas, x: f32) {
    c.dot(x + 104., 224., 49., 0xfff3b2, 255);
    for i in 0..13 {
        let u = x - 192. + i as f32 * 32.;
        c.dot(u, 470. + (i as f32 * 0.4).cos() * 14., 40., 0x598e36, 255);
        leaf(c, vec2(u, 522.), vec2(23., -73.), 0x8ac836);
    }
    for side in [-1., 1.] {
        for i in 0..5 {
            let u = x + side * (189. - i as f32 * 21.);
            c.dot(u, 190. - i as f32 * 12., 42., 0x389347, 255);
        }
        apple(c, vec2(x + side * 173., 222.), 1.36);
        bloom(c, vec2(x + side * 156., 469.), 31., 0xffca26);
    }
}
