use super::*;
use crate::golf::stunts::*;
use Stunt::*;

const CREAM: u32 = 0xffefc2;
const GOLD: u32 = 0xffc448;
const TIMBER: u32 = 0x783e32;
const RED: u32 = 0xe6374d;
const INK: u32 = 0x192641;

impl World {
    fn block(&mut self, p: Vec3, size: Vec3, color: u32) {
        let [x, y, z] = size.to_array().map(|v| v * 0.5);
        let base = [
            vec3(-x, -y, -z),
            vec3(x, -y, -z),
            vec3(x, y, -z),
            vec3(-x, y, -z),
        ]
        .map(|v| v + p);
        let top = base.map(|v| v + Vec3::Z * 2. * z);
        self.quad(top, color, 1.);
        self.quad(base, color, 0.47);
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.quad(
                [base[i], base[j], top[j], top[i]],
                color,
                [0.91, 0.67, 0.73, 0.8][i],
            )
        }
    }
    // Faceted ellipsoids for the moving characters.
    fn oval(&mut self, p: Vec3, r: Vec3, c: u32) {
        let point = |i: usize, j: usize| {
            let a = i as f32 * TAU / 10.;
            let b = (j as f32 / 6. - 0.5) * TAU / 2.;
            p + vec3(a.cos() * b.cos(), a.sin() * b.cos(), b.sin()) * r
        };
        for i in 0..10 {
            for j in 0..6 {
                let a = point(i, j);
                let b = point(i + 1, j);
                let d = point(i, j + 1);
                let light = 0.77
                    + 0.22
                        * ((a + b + d) / 3. - p)
                            .normalize_or_zero()
                            .dot(vec3(-0.4, -0.5, 0.76));
                self.quad([a, b, point(i + 1, j + 1), d], c, light)
            }
        }
    }
    fn crossing(&mut self, f: Feature, t: f32) {
        for i in 0..2 {
            let (p, h, face) = f.animal_pose(t, i);
            self.dot(p, 0.025, 0.36 - h * 0.19, 0x23483f);
            let at = |x: f32, y: f32, z: f32| p.extend(h) + vec3(x * face, y, z);
            let rabbit = f.kind == Rabbit;
            let bird = f.kind == Penguin;
            let coat = if rabbit {
                if i == 0 { 0xfff2de } else { 0xcc9667 }
            } else if bird {
                INK
            } else {
                0xffdc37
            };
            let head = if bird { 0.06 } else { 0.21 };
            self.oval(
                at(0., 0., 0.32),
                if bird {
                    vec3(0.31, 0.3, 0.41)
                } else {
                    vec3(0.38, 0.31, 0.27)
                },
                coat,
            );
            self.oval(at(head, 0., 0.62), Vec3::splat(0.255), coat);
            if bird {
                self.oval(at(0.13, -0.08, 0.35), vec3(0.23, 0.235, 0.32), 0xffffff)
            } else {
                self.oval(at(-0.36, 0., 0.41), Vec3::splat(0.13), CREAM)
            }
            for side in [-1., 1.] {
                let step = side * (t * 11.).sin() * 0.075;
                self.oval(
                    at(step, side * 0.16, 0.085),
                    vec3(0.19, 0.103, 0.074),
                    if rabbit { coat } else { 0xff842e },
                );
                if rabbit {
                    self.oval(
                        at(0.15, side * 0.127, 0.984),
                        vec3(0.103, 0.089, 0.28),
                        coat,
                    );
                    self.oval(
                        at(0.195, side * 0.155, 1.),
                        vec3(0.065, 0.056, 0.215),
                        0xff8b99,
                    );
                } else {
                    self.oval(
                        at(-0.07, side * 0.27, 0.38 + step),
                        vec3(0.22, 0.09, 0.145),
                        if bird { 0x394d73 } else { 0xffae24 },
                    )
                }
                let eye = at(head + 0.161, side * 0.167, 0.686);
                self.oval(eye, Vec3::splat(0.064), 0xffffff);
                self.oval(
                    eye + vec3(face * 0.023, side * 0.033, 0.),
                    Vec3::splat(0.044),
                    INK,
                );
            }
            self.oval(
                at(head + 0.25, 0., 0.578),
                if rabbit {
                    Vec3::splat(0.06)
                } else {
                    vec3(0.153, 0.15, 0.064)
                },
                if rabbit { 0xff6587 } else { 0xff8126 },
            );
        }
    }
    fn house(&mut self, f: Feature, t: f32, trim: u32) {
        let mill = f.kind == Mill;
        let p = f.p;
        let at = |x: f32, y: f32, z: f32| p.extend(0.) + vec3(x, y, z);
        let roof = if mill { RED } else { 0x264876 };
        let plaster = if mill { CREAM } else { 0xffa550 };
        self.strip(
            p - Vec2::Y * 1.21,
            p + Vec2::Y * 1.18,
            0.91,
            0.016,
            0x274241,
        );
        for side in [-1., 1.] {
            let (center, half) = f.pier(side);
            self.block(
                center.extend(0.54),
                vec3(half.x * 2., half.y * 2., 1.08),
                plaster,
            );
            self.block(
                center.extend(0.1),
                vec3(half.x * 2. + 0.035, half.y * 2. + 0.05, 0.19),
                TIMBER,
            );
            for y in [-FRONT, FRONT] {
                let wy = y * 1.035;
                self.block(at(side * 0.815, wy, 0.64), vec3(0.452, 0.057, 0.56), TIMBER);
                self.block(
                    at(side * 0.815, wy * 1.04, 0.64),
                    vec3(0.359, 0.045, 0.45),
                    0x65dafa,
                );
                self.block(
                    at(side * 0.815, wy * 1.076, 0.64),
                    vec3(0.042, 0.025, 0.46),
                    CREAM,
                );
                self.block(
                    at(side * 0.815, wy * 1.08, 0.64),
                    vec3(0.37, 0.027, 0.04),
                    CREAM,
                );
                self.block(
                    at(side * 0.815, wy * 1.066, 0.36),
                    vec3(0.51, 0.15, 0.08),
                    RED,
                );
                self.block(at(side * 0.499, y, 0.42), vec3(0.081, 0.14, 0.84), TIMBER);
            }
        }
        self.block(at(0., 0., 1.12), vec3(2. * SPAN, 2. * FRONT, 0.62), plaster);
        self.block(at(0., 0., 1.42), vec3(2.43, 1.73, 0.12), TIMBER);
        for y in [-FRONT, FRONT] {
            self.tri(
                [at(-SPAN, y, 1.46), at(SPAN, y, 1.46), at(0., y, 2.42)],
                plaster,
                0.95,
            );
            for k in 0..10 {
                let arch = |j: usize, r: f32| {
                    let a = TAU * j as f32 / 20.;
                    at(r * a.cos(), y * 1.07, 0.49 + 0.75 * r * a.sin())
                };
                self.quad(
                    [
                        arch(k, 0.46),
                        arch(k + 1, 0.46),
                        arch(k + 1, 0.56),
                        arch(k, 0.56),
                    ],
                    TIMBER,
                    1.,
                );
            }
        }
        for s in [-1., 1.] {
            for j in 0..6 {
                let tile = |k: usize, y: f32| {
                    let a = k as f32 / 6.;
                    at(s * a * 1.36, y, 2.46 - 1.09 * a)
                };
                self.quad(
                    [
                        tile(j, -0.99),
                        tile(j + 1, -0.99),
                        tile(j + 1, 0.99),
                        tile(j, 0.99),
                    ],
                    roof,
                    if j % 2 == 0 { 1. } else { 0.84 },
                );
                for y in [-0.99, 0.99] {
                    let a = tile(j, y);
                    let b = tile(j + 1, y);
                    self.quad([a, b, b - Vec3::Z * 0.09, a - Vec3::Z * 0.09], CREAM, 1.);
                }
            }
        }
        self.block(at(0., 0., 2.45), vec3(0.1, 2.06, 0.1), roof);
        if !mill {
            self.block(at(0.74, 0.35, 2.19), vec3(0.32, 0.36, 1.04), 0xc14839);
            self.block(at(0.74, 0.35, 2.72), vec3(0.41, 0.44, 0.14), CREAM);
            self.oval(at(0., -0.84, 1.84), vec3(0.226, 0.052, 0.226), TIMBER);
            self.oval(at(0., -0.88, 1.84), vec3(0.17, 0.046, 0.17), trim);
            return;
        }
        let hub = at(0., -FRONT - 0.16, HUB);
        for i in 0..4 {
            let d = f.blade(t, i);
            let v = |along: f32, across: f32| {
                let q = d * along + d.perp() * across;
                hub + vec3(q.x, 0., q.y)
            };
            let plank = |a, b, w: f32| [v(a, -w), v(b, -w), v(b, w), v(a, w)];
            self.quad(plank(0., 1.56, 0.055), TIMBER, 1.);
            for j in 0..6 {
                let a = 0.48 + 0.18 * j as f32;
                self.quad(
                    plank(a, a + 0.18, 0.17).map(|p| p - Vec3::Y * 0.018),
                    if j == 5 {
                        RED
                    } else if j % 2 == 0 {
                        GOLD
                    } else {
                        CREAM
                    },
                    1.,
                );
            }
            for s in [-0.15, 0.15] {
                self.quad(
                    [
                        v(0.48, s),
                        v(1.56, s),
                        v(1.56, s + 0.025),
                        v(0.48, s + 0.025),
                    ]
                    .map(|p| p - Vec3::Y * 0.021),
                    TIMBER,
                    1.,
                );
            }
        }
        self.oval(hub, Vec3::splat(0.21), TIMBER);
        self.oval(hub - Vec3::Y * 0.15, Vec3::splat(0.13), GOLD);
    }
    fn ramp(&mut self, f: Feature) {
        let at = |x: f32, u: f32| (f.p + vec2(x, (u - 1.) * RUN)).extend(0.02 + u * LIP);
        for s in [-1., 1.] {
            let a = at(s * 0.68, 0.);
            let b = at(s * 0.68, 1.);
            self.tri([a, b, b - Vec3::Z * LIP], RED, 0.84);
            self.quad([a, b, at(s * 0.59, 1.), at(s * 0.59, 0.)], GOLD, 1.);
        }
        self.quad(
            [at(-0.59, 0.), at(0.59, 0.), at(0.59, 1.), at(-0.59, 1.)],
            0xde3349,
            1.,
        );
        for i in 0..3 {
            let t = 0.1 + i as f32 * 0.28;
            for s in [-1., 1.] {
                self.quad(
                    [
                        at(0., t + 0.12),
                        at(s * 0.45, t),
                        at(s * 0.45, t + 0.09),
                        at(0., t + 0.21),
                    ]
                    .map(|v| v + Vec3::Z * 0.008),
                    CREAM,
                    1.,
                )
            }
        }
    }
    fn loop_track(&mut self, f: Feature) {
        let entry = f.track(0.).0;
        self.strip(entry - Vec2::Y * 0.79, entry, 0.72, 0.028, GOLD);
        for i in 0..3 {
            let p = entry - Vec2::Y * (0.18 + i as f32 * 0.215);
            for s in [-1., 1.] {
                self.strip(
                    p + vec2(0., 0.08),
                    p + vec2(s * 0.24, -0.04),
                    0.055,
                    0.035,
                    INK,
                )
            }
        }
        for i in 0..56 {
            let section = |j: usize, x: f32, h: f32| {
                let a = j as f32 * TAU / 56.;
                let (p, z) = f.track(a);
                (p + vec2(x, -a.sin() * h)).extend(z + 0.02 + a.cos() * h)
            };
            for side in [-1., 1.] {
                // An open ladder of ties makes the ball visible through the rails.
                for (lo, hi, c) in [(0.055, 0.11, CREAM), (0.255, 0.34, RED)] {
                    self.quad(
                        [
                            section(i, lo * side, 0.),
                            section(i, hi * side, 0.),
                            section(i + 1, hi * side, 0.),
                            section(i + 1, lo * side, 0.),
                        ],
                        c,
                        1.,
                    );
                }
                let x = 0.34 * side;
                self.quad(
                    [
                        section(i, x, 0.),
                        section(i, x, 0.095),
                        section(i + 1, x, 0.095),
                        section(i + 1, x, 0.),
                    ],
                    GOLD,
                    1.,
                );
            }
            if i % 4 == 0 {
                self.quad(
                    [
                        section(i, -0.33, -0.01),
                        section(i, 0.33, -0.01),
                        section(i + 1, 0.33, -0.01),
                        section(i + 1, -0.33, -0.01),
                    ],
                    0x486587,
                    1.,
                )
            }
        }
    }
    fn tunnel(&mut self, f: Feature, g: &Golf) {
        let trim = COURSES[g.course].colors[2];
        for i in 0..16 {
            let at = |k: usize, j: usize, r: f32| {
                let a = j as f32 * TAU / 20.;
                let p = f.bend(k as f32 / 16.);
                (p + Vec2::X * (r * a.cos())).extend(0.025 + r * a.sin() * 1.32)
            };
            let rib = i % 3 == 0;
            let r = if rib { 0.63 } else { 0.55 };
            for j in 0..10 {
                let color = if rib {
                    trim
                } else if j % 2 == 0 {
                    0x254787
                } else {
                    0x3669ad
                };
                self.quad(
                    [
                        at(i, j, r),
                        at(i + 1, j, r),
                        at(i + 1, j + 1, r),
                        at(i, j + 1, r),
                    ],
                    color,
                    0.7 + 0.29 * (j as f32 * TAU / 20.).sin(),
                );
                if rib {
                    for k in [i, i + 1] {
                        self.quad(
                            [
                                at(k, j, 0.51),
                                at(k, j, r),
                                at(k, j + 1, r),
                                at(k, j + 1, 0.51),
                            ],
                            0x71ffff,
                            1.,
                        );
                    }
                }
            }
            self.strip(
                f.bend(i as f32 / 16.),
                f.bend((i + 1) as f32 / 16.),
                1.08,
                0.017,
                INK,
            );
        }
    }
    pub(super) fn prop(&mut self, f: Feature, g: &Golf) {
        match f.kind {
            Tunnel => self.tunnel(f, g),
            Mill | Cottage => self.house(f, g.time, COURSES[g.course].colors[2]),
            Jump => self.ramp(f),
            Loop => self.loop_track(f),
            _ => self.crossing(f, g.time),
        }
    }
}
