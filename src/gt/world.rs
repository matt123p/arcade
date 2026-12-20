//! Perspective meshes for the race, in metres. All longitudinal distances
//! sample the same closed spline as the cars and the course map.
pub(super) mod crowd;
use super::race::*;
use crate::{canvas::*, model::tint, render::Scene};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;
use tiny_skia::Pixmap;

const GOLD: u32 = 0xffc344;
const BLACK: u32 = 0x14172a;
const GLASS: u32 = 0x243553;
const WHITE: u32 = 0xfff8e8;
const STEEL: u32 = 0x72819b;
const AQUA: u32 = 0x52fff4;

pub fn sky(id: usize) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    let [top, mid, low, far, near, water] = [
        [0x4052ab, 0xf48998, 0xffce8c, 0xad6b92, 0x65588a, 0x3888ae],
        [0x2161aa, 0x67bbdd, 0xc2f4ef, 0x6389aa, 0x39567e, 0x36646b],
        [0x121036, 0x453188, 0xf66fa6, 0x543578, 0x292651, 0x192750],
    ][id];
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        0.,
        280.,
        &[(0., top), (0.64, mid), (1., low)],
    );
    let mut rng = fastrand::Rng::with_seed(23);
    if id == 2 {
        for _ in 0..160 {
            c.dot(
                rng.f32() * 1200.,
                rng.f32() * 225.,
                rng.f32() + 0.35,
                WHITE,
                rng.u8(88..220),
            );
        }
    }
    let x = [867., 882., 291.][id];
    let r = [67., 37., 39.][id];
    for a in [1.65, 1.28, 1.] {
        c.dot(
            x,
            171.,
            a * r,
            if id == 2 { 0xd2ffff } else { 0xffeeaa },
            if a == 1. { 255 } else { 42 },
        );
    }
    for _ in 0..23 {
        let x = rng.f32() * 1250.;
        let y = rng.f32() * 175. + 38.;
        c.line(
            &[(x - 40., y), (x + rng.f32() * 184., y)],
            rng.f32() * 6. + 1.,
            WHITE,
            if id == 2 { 16 } else { 64 },
        );
    }
    for (layer, col) in [far, near].into_iter().enumerate() {
        let mut a = vec![(0., 315.)];
        for i in 0..=24 {
            let h = if id == 1 { 154. } else { 55. };
            a.push((50. * i as f32, 248. + layer as f32 * 21. - rng.f32() * h));
        }
        a.push((1200., 316.));
        c.poly(&a, col);
        if id == 1 {
            for i in 2..25 {
                let (x, y) = a[i];
                if y < a[i - 1].1 - 33. && y < a[i + 1].1 - 33. {
                    c.poly(
                        &[
                            (x, y),
                            (x + 18., y + (a[i + 1].1 - y) * 0.36),
                            (x, y + 14.),
                            (x - 18., y + (a[i - 1].1 - y) * 0.36),
                        ],
                        0xf7fcff,
                    );
                }
            }
        }
    }
    c.gradient(
        &rounded(0., 274., 1200., 526., 0.),
        274.,
        410.,
        &[(0., water), (1., near)],
    );
    for _ in 0..240 {
        let (x, y) = (rng.f32() * 1200., 275. + rng.f32() * 82.);
        c.line(
            &[(x, y), (x + rng.f32() * 48., y)],
            1.5,
            low,
            rng.u8(18..126),
        );
    }
    c.img
}

struct World<'a> {
    scene: &'a mut Scene,
    eye: Frame,
    focal: f32,
    fog: [f32; 4],
    thumbnail: Option<Vec2>,
}
fn shade(rgb: u32, k: f32) -> u32 {
    let v = |n: u32| (((rgb >> n & 255) as f32 * k).min(255.) as u32) << n;
    v(16) | v(8) | v(0)
}
impl World<'_> {
    fn view(&self, p: Vec3) -> Vec3 {
        let d = p - self.eye.p;
        vec3(
            d.dot(self.eye.right),
            d.dot(self.eye.up),
            d.dot(self.eye.forward),
        )
    }
    fn face<const N: usize>(&mut self, points: [Vec3; N], rgb: u32) {
        let v = points.map(|p| self.view(p));
        let mut c = tint(rgb, 1., 0.);
        if let Some(at) = self.thumbnail {
            for j in 2..N {
                self.scene.triangle(
                    [v[0], v[j - 1], v[j]]
                        .map(|pt| (at + vec2(pt.x, -pt.y) * self.focal).extend(100. - pt.z * 15.)),
                    c,
                );
            }
            return;
        }
        if v.iter().all(|p| p.z < 0.32)
            || v.iter().all(|p| p.x > p.z)
            || v.iter().all(|p| p.x < -p.z)
        {
            return;
        }
        let fog = ((v[0].z - 38.) / 310.).clamp(0., 0.95);
        for (value, sky) in c[..3].iter_mut().zip(self.fog) {
            *value += (sky - *value) * fog;
        }
        for i in 2..N {
            self.scene
                .perspective([v[0], v[i - 1], v[i]], self.focal, c);
        }
    }
    fn block(&mut self, f: Frame, at: [f32; 3], size: [f32; 3], color: u32) {
        let [x, y, z] = at;
        let [a, b, h] = size.map(|v| v * 0.5);
        let ring =
            |dy| [(-a, -h), (a, -h), (a, h), (-a, h)].map(|(dx, dz)| f.at(x + dx, y + dy, z + dz));
        let base = ring(-b);
        let top = ring(b);
        self.face(top, shade(color, 1.19));
        self.face(base, shade(color, 0.47));
        for (i, br) in [0.98, 0.68, 0.82, 0.86].into_iter().enumerate() {
            let j = (i + 1) % 4;
            self.face([base[i], base[j], top[j], top[i]], shade(color, br));
        }
    }

    fn wheel(&mut self, f: Frame, d: f32, z: f32, spin: f32) {
        let rim = |i: usize, x, r| {
            let a = spin + TAU * i as f32 / 12.;
            f.at(d * x, 0.35 + r * a.cos(), z + r * a.sin())
        };
        for i in 0..12 {
            let j = i + 1;
            self.face(
                [
                    rim(i, 0.78, 0.35),
                    rim(i, 1.055, 0.35),
                    rim(j, 1.055, 0.35),
                    rim(j, 0.78, 0.35),
                ],
                0x121321,
            );
            self.face(
                [
                    rim(i, 1.055, 0.35),
                    rim(j, 1.055, 0.35),
                    f.at(d * 1.055, 0.35, z),
                ],
                0x222238,
            );
            self.face(
                [
                    rim(i, 1.061, 0.24),
                    rim(j, 1.061, 0.24),
                    f.at(d * 1.061, 0.35, z),
                ],
                if i % 2 == 0 { 0xb3beda } else { 0x434964 },
            );
        }
    }

    fn car(&mut self, f: Frame, paint: u32, spin: f32, brake: bool, boost: bool) {
        let mut part = |at, size, col| self.block(f, at, size, col);
        part([0., 0.04, 0.], [2.22, 0.018, 4.65], 0x212034);
        part([0., 0.32, 0.], [1.96, 0.34, 4.35], BLACK);
        // Bevelled body panels, angled windscreen and fastback rear glass.
        let hull = |w: f32, y: f32, back: f32, front: f32, b: f32| {
            [
                (-w + b, back),
                (w - b, back),
                (w, back + b),
                (w, front - b),
                (w - b, front),
                (-w + b, front),
                (-w, front - b),
                (-w, back + b),
            ]
            .map(|(x, z)| f.at(x, y, z))
        };
        let rings = [
            hull(1.00, 0.29, -2.17, 2.13, 0.15),
            hull(1.04, 0.64, -2.20, 2.19, 0.17),
            hull(0.98, 0.88, -2.09, 1.92, 0.16),
            hull(0.91, 0.91, -1.65, 1.35, 0.11),
            hull(0.74, 1.39, -0.77, 0.48, 0.13),
            hull(0.65, 1.44, -0.7, 0.4, 0.07),
        ];
        for (n, pair) in rings.windows(2).enumerate() {
            for i in 0..8 {
                let j = (i + 1) % 8;
                let surface = if n == 3 && i % 2 == 0 {
                    if i == 0 { 0x283656 } else { GLASS }
                } else {
                    shade(
                        paint,
                        [0.82, 1., 1.2, 0.87, 1.07][n]
                            * [0.97, 0.81, 0.72, 0.94, 1., 1.04, 0.91, 1.11][i],
                    )
                };
                self.face([pair[0][i], pair[0][j], pair[1][j], pair[1][i]], surface);
            }
        }
        for i in 2..8 {
            self.face(
                [rings[5][0], rings[5][i - 1], rings[5][i]],
                shade(paint, 1.17),
            );
        }
        self.block(f, [0., 0.656, -2.19], [1.89, 0.278, 0.09], BLACK);
        self.block(f, [0., 0.385, -2.2], [0.53, 0.175, 0.05], WHITE);
        self.block(f, [0., 0.22, -2.19], [2.06, 0.09, 0.26], BLACK);
        self.block(f, [0., 0.88, -1.96], [1.8, 0.065, 0.19], shade(paint, 0.9));
        for d in [-1., 1.] {
            for z in [REAR_AXLE, FRONT_AXLE] {
                self.wheel(f, d, z, spin);
            }
            self.block(f, [d * 1.057, 1.01, 0.62], [0.25, 0.12, 0.24], paint);
            self.block(
                f,
                [d * 0.70, 0.68, -2.249],
                [0.435, 0.135, 0.036],
                if brake { 0xff9842 } else { 0xff1045 },
            );
            self.block(
                f,
                [d * 0.69, 0.69, -2.273],
                [0.33, 0.04, 0.025],
                if brake { WHITE } else { 0xff8491 },
            );
            self.block(f, [d * 0.69, 0.63, 2.16], [0.48, 0.16, 0.08], 0xfafcd9);
            self.block(f, [d * 0.67, 0.29, -2.31], [0.30, 0.12, 0.11], STEEL);
            self.block(f, [d * 0.67, 0.29, -2.375], [0.23, 0.076, 0.035], BLACK);
            // Wing stanchions, end plates and pinstriping.
            self.block(f, [d * 0.62, 1.01, -1.94], [0.07, 0.29, 0.14], BLACK);
            self.block(f, [d * 1.05, 1.16, -1.95], [0.065, 0.21, 0.4], paint);
            self.block(f, [d * 0.135, 1.451, -0.16], [0.142, 0.012, 1.09], WHITE);
            self.block(f, [d * 0.135, 0.897, 1.65], [0.142, 0.027, 0.57], WHITE);
            if boost {
                let end = f.at(d * 0.67, 0.24, -3.3 - 0.22 * spin.sin());
                self.face(
                    [
                        f.at(d * 0.67 - 0.14, 0.35, -2.38),
                        f.at(d * 0.67 + 0.14, 0.35, -2.38),
                        end,
                    ],
                    0x2be8ff,
                );
                self.face(
                    [
                        f.at(d * 0.67 - 0.09, 0.3, -2.39),
                        f.at(d * 0.67 + 0.09, 0.3, -2.39),
                        end,
                    ],
                    0xffffff,
                );
            }
        }
        self.block(f, [0., 1.16, -1.94], [2.11, 0.064, 0.325], 0x22253d);
        self.block(f, [0., 1.19, -2.09], [2.08, 0.04, 0.04], paint);
        self.block(f, [0., 0.68, -2.261], [0.17, 0.073, 0.03], GOLD);
        for d in [-1., 1.] {
            self.block(f, [d * 0.135, 0.939, -1.8], [0.142, 0.014, 0.32], WHITE);
            self.block(f, [d * 0.135, 0.385, -2.232], [0.05, 0.09, 0.015], BLACK);
            self.block(f, [d * 0.045, 0.385, -2.232], [0.06, 0.09, 0.015], BLACK);
        }
        // Rear window heating wires follow the rake of the fastback glass.
        for i in 1..=5 {
            let t = i as f32 / 6.;
            self.block(
                f,
                [0., 0.91 + t * 0.48, -1.664 + t * 0.88],
                [1.34, 0.009, 0.013],
                0x425171,
            );
        }
    }

    // Project soft-edged puffs as concentric faded discs facing the lens.
    fn smoke(&mut self, p: Vec3, r: f32, alpha: f32) {
        let center = self.view(p);
        for layer in 0..3 {
            let radius = r * (1. - 0.26 * layer as f32);
            let a = alpha * (0.12 + 0.03 * layer as f32);
            let point = |j| center + (Vec2::from_angle(j as f32 * TAU / 12.) * radius).extend(0.);
            for i in 0..12 {
                self.scene.perspective(
                    [center, point(i), point(i + 1)],
                    self.focal,
                    [a * 0.85, a * 0.91, a, a],
                );
            }
        }
    }
    fn palm(&mut self, f: Frame, x: f32, k: f32) {
        let top = f.at(x, 8. * k, 0.);
        for i in 0..8 {
            let v = Vec3::new((i as f32 * TAU / 8.).cos(), 0., (i as f32 * TAU / 8.).sin());
            let side = Vec3::Y.cross(v);
            let bend = top + (v * 1.7 + Vec3::Y) * k;
            let tip = top + (v * 4.1 - Vec3::Y * (1. + (i % 3) as f32 * 0.48)) * k;
            for d in [-1., 1.] {
                let edge = bend + side * d * 0.75 * k;
                let col = if d < 0. { 0x146752 } else { 0x40964c };
                self.face([top, bend, edge], col);
                self.face(
                    [bend, edge, tip],
                    if i % 2 == 0 { 0x214d47 } else { 0x347d56 },
                );
            }
        }
        self.block(f, [x, 3.5 * k, 0.], [0.42, 9. * k, 0.43], 0x965345);
    }
    fn pine(&mut self, f: Frame, x: f32, k: f32) {
        let base = f.at(x, 0., 0.);
        self.block(f, [x, 1., 0.], [0.55, 5., 0.55], 0x59453a);
        for j in 0..3 {
            let y = 1. + j as f32 * 2.6;
            let v = |i: usize| {
                let a = i as f32 * TAU / 7.;
                base + k * vec3(
                    (3.5 - j as f32 * 0.6) * a.cos(),
                    y,
                    (3.5 - j as f32 * 0.6) * a.sin(),
                )
            };
            for i in 0..7 {
                self.face(
                    [v(i), v(i + 1), base + Vec3::Y * k * (y + 6.)],
                    [0x15495a, 0x266763, 0x27796d][(i + j) % 3],
                );
            }
        }
    }
    fn tower(&mut self, f: Frame, x: f32, h: f32, idx: usize, night: bool) {
        let paint = if night {
            [0x252558, 0x3c3467, 0x232547][idx % 3]
        } else {
            [0xc47d82, 0x756b92, 0x636799][idx % 3]
        };
        self.block(f, [x, h * 0.5 - 2., 0.], [13., h + 4., 13.], paint);
        let glass = if night {
            [0x8557e6, 0xff4583, 0x4accf4][idx % 3]
        } else {
            0x494c78
        };
        for j in 1..(h / 3.) as usize {
            let y = j as f32 * 3.;
            let col = if j % 4 == 0 {
                glass
            } else {
                shade(glass, 0.52)
            };
            let a = x - x.signum() * 6.53;
            self.face(
                [
                    f.at(a, y, -5.9),
                    f.at(a, y, 5.9),
                    f.at(a, y + 1.1, 5.9),
                    f.at(a, y + 1.1, -5.9),
                ],
                col,
            );
            self.face(
                [
                    f.at(x - 5.9, y, -6.53),
                    f.at(x + 5.9, y, -6.53),
                    f.at(x + 5.9, y + 1.1, -6.53),
                    f.at(x - 5.9, y + 1.1, -6.53),
                ],
                col,
            );
        }
        self.block(f, [x, h, 0.], [13.2, 0.35, 13.2], glass);
    }
    fn arrow(&mut self, f: Frame, d: f32) {
        let x = -d * 8.48;
        self.block(f, [x, 1.6, 0.], [2.35, 1.9, 0.12], BLACK);
        for sign in [-1., 1.] {
            let pt = |u: f32, v: f32| f.at(x + u * d, 1.6 + v * sign, -0.09);
            self.face(
                [pt(-0.88, 0.77), pt(-0.08, 0.77), pt(0.92, 0.), pt(0.12, 0.)],
                GOLD,
            );
        }
    }
    fn arch(&mut self, f: Frame, night: bool) {
        let stripe = if night { 0xff408b } else { 0xff4238 };
        for d in [-1., 1.] {
            self.block(f, [d * 8.53, 3.65, 0.], [0.58, 7.35, 0.8], BLACK);
            self.block(f, [d * 8.53, 3.65, -0.44], [0.26, 7.35, 0.1], stripe);
        }
        self.block(f, [0., 7., 0.], [17.75, 1.56, 0.9], BLACK);
        self.block(f, [0., 6.24, -0.47], [17.75, 0.12, 0.1], stripe);
        for i in 0..40 {
            let x = i as f32 * 0.42 - 8.19;
            for j in 0..3 {
                if (i + j) % 2 == 0 {
                    let y = 6.59 + j as f32 * 0.42;
                    self.face(
                        [
                            f.at(x - 0.21, y, -0.47),
                            f.at(x + 0.21, y, -0.47),
                            f.at(x + 0.21, y + 0.41, -0.47),
                            f.at(x - 0.21, y + 0.41, -0.47),
                        ],
                        WHITE,
                    );
                }
            }
        }
    }
    fn road(&mut self, r: &Race) {
        let track = &r.track;
        let id = track.id;
        let night = id == 2;
        let n = (track.length / 4.).round() as i32;
        let unit = track.length / n as f32;
        let start = (r.cars[0].distance / unit).floor() as i32 - 4;
        for k in start..start + 86 {
            let idx = k.rem_euclid(n) as usize;
            let dist = k as f32 * unit;
            let a = track.frame(dist);
            let b = track.frame(dist + unit);
            let mut strip = |x, h, u, v, c| {
                self.face(
                    [
                        a.at(x, h, 0.),
                        b.at(x, h, 0.),
                        b.at(u, v, 0.),
                        a.at(u, v, 0.),
                    ],
                    c,
                )
            };
            let base = if night { 0x272540 } else { 0x46465a };
            strip(
                -WIDTH,
                0.,
                WIDTH,
                0.,
                if idx.is_multiple_of(2) {
                    base
                } else {
                    shade(base, 0.96)
                },
            );
            if idx.is_multiple_of(3) {
                strip(-0.09, 0.016, 0.09, 0.016, 0xf6dda6);
            }
            for d in [-1., 1.] {
                let curb = if idx.is_multiple_of(2) {
                    WHITE
                } else if night {
                    0xff3a85
                } else {
                    0xed3933
                };
                strip(d * 7.1, 0.012, d * 7.78, 0.012, curb);
                strip(d * 6.88, 0.012, d * 7.02, 0.012, WHITE);
                if !idx.is_multiple_of(3) {
                    strip(d * 3.48, 0.017, d * 3.59, 0.017, 0xe0e2dc);
                }
                strip(
                    d * 8.,
                    0.,
                    d * 8.15,
                    0.82,
                    if night { 0x303467 } else { 0x8a909b },
                );
                strip(
                    d * 8.15,
                    0.82,
                    d * 8.5,
                    0.82,
                    if night { AQUA } else { WHITE },
                );
                strip(
                    d * 8.03,
                    0.34,
                    d * 8.06,
                    0.49,
                    if night { 0xff4897 } else { 0x34405c },
                );
                strip(
                    d * 8.,
                    -0.025,
                    d * if id == 1 { 38. } else { 16. },
                    -0.35,
                    if id == 1 {
                        0x569658
                    } else if night {
                        0x33325e
                    } else {
                        0xe59769
                    },
                );
            }
            if idx == 0 {
                if k > 0 {
                    self.arch(a, night);
                }
                for j in 0..32 {
                    let x = j as f32 * 0.5 - 8.;
                    let z = (j % 2) as f32 * 0.5;
                    self.face(
                        [
                            a.at(x, 0.03, z),
                            a.at(x + 0.5, 0.03, z),
                            a.at(x + 0.5, 0.03, z + 0.5),
                            a.at(x, 0.03, z + 0.5),
                        ],
                        WHITE,
                    );
                }
            }
            if idx.is_multiple_of(6) {
                let turn = track.curvature(dist + 14.);
                if turn.abs() > 0.006 {
                    self.arrow(a, turn.signum());
                }
            }
            if idx.is_multiple_of(8) {
                for d in [-1., 1.] {
                    self.block(a, [d * 8.8, 3.8, 0.], [0.16, 7.8, 0.16], BLACK);
                    self.block(a, [d * 7.4, 7.7, 0.], [3., 0.16, 0.22], BLACK);
                    self.block(
                        a,
                        [d * 6.5, 7.56, 0.],
                        [1.32, 0.15, 0.3],
                        if night { AQUA } else { 0xffe6a6 },
                    );
                }
            }
            let [left, right] = self.terraces(r, dist, idx, a, b);
            let size = 0.85 + ((idx * 31) % 11) as f32 * 0.035;
            match id {
                0 => {
                    if !left && idx.is_multiple_of(5) {
                        self.palm(a, -11.7, size);
                    }
                    if !right && idx.is_multiple_of(4) {
                        self.palm(a, 11., size * 1.17);
                    }
                    if idx.is_multiple_of(7) {
                        self.tower(a, 32., 18. + (idx * 17 % 25) as f32, idx, false);
                    }
                }
                1 => {
                    if idx.is_multiple_of(2) {
                        if !right {
                            self.pine(a, 13. + (idx % 5) as f32, size);
                        }
                        if !left {
                            self.pine(a, -16. - (idx % 9) as f32, size * 1.15);
                        }
                    }
                }
                _ => {
                    if idx.is_multiple_of(5) {
                        self.tower(a, 21., 24. + (idx * 13 % 49) as f32, idx, true);
                        if idx % 20 < 12 {
                            self.tower(a, -27., 18. + (idx * 19 % 33) as f32, idx + 1, true);
                        }
                    }
                }
            }
        }
    }
}

pub fn draw(s: &mut Scene, r: &Race) {
    let c = r.cars[0];
    let f = r.track.frame(c.distance);
    let mut eye = f.yaw(c.yaw * 0.19);
    eye.p = f.at(
        c.x * 0.88 - if r.phase == Phase::Menu { 1.6 } else { 0. },
        3.37 + 0.055 * r.impact * (r.time * 89.).sin(),
        -8.5,
    );
    let mut w = World {
        scene: s,
        eye,
        focal: 805. - c.speed * 0.55 - if r.boost > 0. { 48. } else { 0. },
        fog: tint([0xffb694, 0xa6dbed, 0x714281][r.track.id], 1., 0.),
        thumbnail: None,
    };
    w.road(r);
    for skid in r.skids.iter().rev() {
        for side in [-1., 1.] {
            let edge = |frame: Frame, x: f32| frame.at(side * x, 0.035, skid.axle);
            w.face(
                [
                    edge(skid.from, 0.80),
                    edge(skid.to, 0.80),
                    edge(skid.to, 1.04),
                    edge(skid.from, 1.04),
                ],
                0x171625,
            );
        }
    }
    for (i, car) in r.cars.iter().enumerate() {
        let gap = (car.distance - c.distance + r.track.length * 0.5).rem_euclid(r.track.length)
            - r.track.length * 0.5;
        if !(-3. ..290.).contains(&gap) || (i != 0 && car.distance >= r.track.length * LAPS as f32)
        {
            continue;
        }
        w.car(
            car.frame(&r.track),
            PAINT[car.paint],
            car.distance / 0.35,
            car.braking,
            i == 0 && r.boost > 0.,
        );
    }
    // Puffs start at each tyre, then spread, rise and linger in the car's
    // wake. Front-wheel spray spreads wider to clear the bonnet in chase view.
    for skid in r.skids.iter().rev() {
        let age = r.time - skid.time;
        let life = age / 0.32;
        if life >= 1. {
            continue;
        }
        let front = skid.axle == FRONT_AXLE;
        let strength = skid.intensity;
        for side in [-1., 1.] {
            let curl = (skid.time * 39. + side * 3.).sin() * 0.09;
            let width = if front {
                1.23 + life * 1.65
            } else {
                0.98 + life * 0.84
            };
            let pos = skid
                .to
                .at(side * (width + curl), 0.18 + life * 0.84, skid.axle)
                + (skid.to.p - skid.from.p) * (0.78 * age / STEP);
            let radius = (0.12 + life * 0.94 + curl * 0.34) * (0.82 + strength * 0.51);
            w.smoke(pos, radius, (0.24 + 0.52 * strength) * (1. - life).powi(2));
        }
    }
}
pub fn attract(s: &mut Scene, x: f32, t: f32) {
    let mut f = Frame {
        p: Vec3::ZERO,
        right: Vec3::X,
        up: Vec3::Y,
        forward: Vec3::Z,
    };
    let angle = 0.33_f32;
    let eye = Frame {
        p: Vec3::ZERO,
        right: Vec3::X,
        up: vec3(0., angle.cos(), angle.sin()),
        forward: vec3(0., -angle.sin(), angle.cos()),
    };
    f = f.yaw(0.79 + 0.14 * (t * 1.3).sin());
    let mut w = World {
        scene: s,
        eye,
        focal: 28.,
        fog: [0.; 4],
        thumbnail: Some(vec2(x, 418.)),
    };
    w.car(f, 0xff3442, t, false, false);
}
