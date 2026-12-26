pub const LIFT: f32 = 0.34;
// Shared low-poly geometry. Z is height here. The headset camera converts
// (across, along, height) to OpenXR's (right, up, back).
mod garden;
mod props;
use super::*;
use glam::{Vec3, vec3};
use std::f32::consts::TAU;
pub fn offset(n: usize) -> Vec2 {
    let row = n / 3;
    let col = if row == 1 { 2 - n % 3 } else { n % 3 };
    vec2((col as f32 - 1.) * 9., row as f32 * 16.)
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub p: [f32; 3],
    pub color: [f32; 3],
}
pub struct World {
    pub vertices: Vec<Vertex>,
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub eye: Vec2,
    pub eye_height: f32,
    marker_height: f32,
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub sky: [f32; 3],
    origin: Vec2,
}
fn rgb(c: u32) -> [f32; 3] {
    [c >> 16, (c >> 8) & 255, c & 255].map(|k| k as f32 / 255.)
}

// A travelling fold that starts at the pole and grows towards the free tip.
// Components are reach, sideways deflection and lift in metres.
pub(super) fn pennant(u: f32, time: f32) -> Vec3 {
    let breeze = 0.78 + 0.22 * (time * 1.21).sin();
    let phase = time * 3.25 - u * 6.2;
    let fold = breeze * phase.sin();
    vec3(
        0.60 - 0.035 * fold.abs(),
        0.075 * fold,
        0.042 * breeze * (phase + 0.6).sin() + 0.015 * (time * 4.7 - u * 9.).sin(),
    ) * u
}

impl World {
    // The same slow gust reaches neighbouring plants at slightly different
    // times. Flex the tops most and leave roots and trunks anchored.
    fn sway(&mut self, start: usize, p: Vec2, time: f32, height: f32, reach: f32) {
        let phase = time * 1.08 - (p + self.origin).dot(vec2(0.52, 0.31));
        let bend = vec2(0.8 * phase.sin(), 0.42 * (phase * 1.53).sin()) * reach;
        for v in &mut self.vertices[start..] {
            let weight = ((v.p[2] - 0.01) / height).clamp(0., 1.).powi(2);
            v.p[0] += bend.x * weight;
            v.p[1] += bend.y * weight;
        }
    }

    fn tri(&mut self, points: [Vec3; 3], color: u32, light: f32) {
        let color = rgb(color).map(|x| x * light);
        self.vertices.extend(points.map(|v| Vertex {
            p: (v + self.origin.extend(0.)).into(),
            color,
        }))
    }
    fn quad(&mut self, [a, b, c, d]: [Vec3; 4], color: u32, light: f32) {
        self.tri([a, b, c], color, light);
        self.tri([a, c, d], color, light)
    }
    fn strip(&mut self, a: Vec2, b: Vec2, w: f32, z: f32, c: u32) {
        let v = (b - a).normalize_or_zero().perp() * w * 0.5;
        self.quad([a - v, b - v, b + v, a + v].map(|p| p.extend(z)), c, 1.)
    }
    fn tower(&mut self, p: Vec2, base: f32, h: f32, r: [f32; 2], color: u32, sides: usize) {
        let top = p.extend(base + h);
        for i in 0..sides {
            let unit = |j: usize| Vec2::from_angle(j as f32 * TAU / sides as f32);
            let (u, v) = (unit(i), unit(i + 1));
            let a = top + (u * r[1]).extend(0.);
            let b = top + (v * r[1]).extend(0.);
            if h > 0. {
                self.quad(
                    [
                        (p + u * r[0]).extend(base),
                        (p + v * r[0]).extend(base),
                        b,
                        a,
                    ],
                    color,
                    0.72 - 0.21 * u.x,
                )
            }
            if r[1] > 0. {
                self.tri([top, a, b], color, 1.)
            }
        }
    }
    fn dot(&mut self, p: Vec2, z: f32, r: f32, c: u32) {
        self.tower(p, z, 0., [r; 2], c, 20)
    }
    fn landmark(&mut self, p: Vec2, g: &Golf) {
        let [ground, turf, trim, _] = COURSES[g.course].colors;
        let s = 0.84 + 0.18 * (p.y * 3.).cos();
        self.dot(p, 0.005, 0.68, ground);
        match g.course {
            0 | 3 => {
                let start = self.vertices.len();
                self.tower(p, 0., 1., [0.16, 0.12], 0x995039, 7);
                for j in 0..3 {
                    let t = j as f32;
                    self.tower(
                        p,
                        0.54 + t * 0.63,
                        1.43 * s,
                        [0.76 - t * 0.12, 0.],
                        if g.course == 3 {
                            0xdaffff
                        } else {
                            [0x145740, 0x248354, 0x62c764][j]
                        },
                        8,
                    )
                }
                self.sway(start, p, g.time, 1.8 + 1.43 * s, 0.065);
            }
            7 => {
                // Staggered bands of wind rotate around a tapering waterspout.
                for j in 0..7 {
                    let t = j as f32;
                    let d = Vec2::from_angle(g.time * 1.8 + t * 0.41) * 0.14;
                    let r = 0.16 + t * 0.09;
                    self.tower(
                        p + d,
                        t * 0.36,
                        0.31,
                        [r, r + 0.07],
                        if j % 2 == 0 { trim } else { 0xc29bff },
                        9,
                    );
                }
            }
            1 => {
                let start = self.vertices.len();
                self.tower(p, 0., 2., [0.19, 0.11], 0xab693a, 7);
                for i in 0..7 {
                    let d = Vec2::from_angle(i as f32 * TAU / 7.);
                    let flutter = (g.time * 1.82 + i as f32 + p.y).sin();
                    let tip = p + d * 0.91 + d.perp() * (0.024 * flutter);
                    self.quad(
                        [
                            p.extend(2.),
                            (p + d * 0.48 + d.perp() * 0.24).extend(2.26),
                            tip.extend(1.66 + 0.035 * flutter),
                            (p + d * 0.48 - d.perp() * 0.24).extend(2.26),
                        ],
                        0x71dd60,
                        1. - 0.04 * i as f32,
                    )
                }
                self.sway(start, p, g.time, 2.26, 0.048);
            }
            8 => {
                self.tower(p, 0., 1.84 * s, [0.69, 0.55], 0x624359, 8);
                self.tower(p, 1.84 * s, 0.32, [0.55, 0.72], 0x976579, 8);
                self.tower(p, 1.84 * s + 0.32, 0.08, [0.45; 2], trim, 8);
                for j in 0..6 {
                    let d = Vec2::from_angle(j as f32 * TAU / 6.);
                    self.tower(p + d * 0.58, 1.84 * s + 0.32, 0.34, [0.19; 2], 0x976579, 4);
                }
            }
            2 => {
                for j in 0..4 {
                    let y = j as f32;
                    self.tower(
                        p,
                        y * s * 0.59,
                        s * 0.59,
                        [0.76 - y * 0.1, 0.61 - y * 0.09],
                        if j % 2 == 0 { trim } else { 0xb74c32 },
                        6,
                    )
                }
            }
            6 => {
                self.tower(p, 0., 0.38, [0.81, 0.68], 0x8177bc, 6);
                self.tower(p, 0.38, 1.04, [0.54, 0.37], 0xada3de, 6);
                let z = 1.65 + 0.11 * (g.time * 2. + p.y).sin();
                self.tower(p, z, 0.57, [0., 0.58], 0x9d4dbb, 5);
                self.tower(p, z + 0.57, 0.86, [0.58, 0.], trim, 5);
            }
            5 => {
                self.tower(p, 0., 0.5, [0.49, 0.27], 0xff6e30, 8);
                self.tower(p, 0.5, 1.64, [0.36; 2], 0xe8ecfb, 8);
                self.tower(p, 1.51, 0.27, [0.37; 2], 0x4396ff, 8);
                self.tower(p, 2.14, 0.91, [0.36, 0.], 0xff455a, 8);
                for j in 0..4 {
                    let d = Vec2::from_angle(j as f32 * TAU / 4.);
                    self.tower(p + d * 0.49, 0., 1.05, [0.23, 0.], trim, 5);
                }
            }
            4 => {
                self.tower(p, 0., 2.3 * s, [0.51, 0.42], turf, 6);
                for z in [0.1, 1.92, 2.24] {
                    self.tower(p, z * s, 0.14, [0.56; 2], trim, 6)
                }
                self.tower(p, 2.38 * s, 0.16, [0.74; 2], trim, 12);
                self.dot(p, 2.38 * s + 0.17, 0.56, 0x262744);
                for i in 0..12 {
                    let d = Vec2::from_angle(i as f32 * TAU / 12. + g.time * 0.42);
                    self.tower(p + d * 0.66, 2.38 * s + 0.16, 0.23, [0.105; 2], trim, 4);
                }
                for t in [g.time * 0.54, g.time * 0.045] {
                    self.strip(
                        p,
                        p + Vec2::from_angle(t) * 0.44,
                        0.06,
                        2.38 * s + 0.18,
                        0xffffff,
                    );
                }
            }
            _ => {
                self.tower(p, 0., 1.75, [0.09; 2], trim, 8);
                self.tower(p, 1.75, 0.47, [0.17, 0.64], 0xff519b, 10);
                for i in 0..10 {
                    let a = Vec2::from_angle(i as f32 * TAU / 10. + g.time * 0.29);
                    let b = Vec2::from_angle((i + 1) as f32 * TAU / 10. + g.time * 0.29);
                    self.tri(
                        [
                            (p + a * 0.79).extend(2.22),
                            (p + b * 0.79).extend(2.22),
                            p.extend(2.96),
                        ],
                        if i % 2 == 0 { 0xff4698 } else { trim },
                        1.,
                    );
                    self.tower(p + a * 0.64, 1.92, 0.18, [0.08; 2], 0xfff9b2, 6);
                }
            }
        }
    }
    // Oblique desktop view of tall obstacles, with the base kept on
    // the exact overhead aiming plane. Show the loop from the side.
    fn projection(kind: Stunt) -> Vec2 {
        match kind {
            Stunt::Loop => vec2(-0.96, 0.04),
            Stunt::Mill | Stunt::Cottage => vec2(-0.37, 0.61),
            _ => vec2(-0.65, 0.39),
        }
    }
    fn green(&mut self, g: &Golf, h: &Hole, n: usize, vr: bool) {
        let active = g.n == n;
        let start = self.vertices.len();
        self.garden(h, g, vr, n);
        self.playfield(g, h, n, vr, active);
        // Project the same surface vertically in VR and obliquely on the map.
        for v in &mut self.vertices[start..] {
            let point = vec2(v.p[0], v.p[1]) - self.origin;
            let z = h.surface(point).0;
            if vr {
                v.p[2] += z;
            } else {
                v.p[0] -= LIFT * z;
            }
        }
        self.retaining_walls(h, g, vr);
        if vr {
            // Ease the virtual floor down towards the paths between holes.
            let floor = |p: Vec2| {
                let p = p - self.origin;
                let hgt = h.surface(p).0;
                hgt * ((4.45 - p.x.abs()) / 1.28).clamp(0., 1.)
                    * ((8. - (p.y - 6.).abs()) / 1.1).clamp(0., 1.)
            };
            self.eye_height = self.eye_height.max(floor(g.eye));
            if let Some(p) = g.teleport {
                self.marker_height = self.marker_height.max(floor(p));
            }
        }
    }
    fn playfield(&mut self, g: &Golf, h: &Hole, n: usize, vr: bool, active: bool) {
        let trim = COURSES[g.course].colors[2];
        self.dot(h.tee, 0.013, 0.25, 0x94e89f);
        for o in &h.objects {
            let p = o.at(g.time);
            let r = o.r;
            let c = if g.course == 8 && o.kind == Kind::Water {
                0xff532e
            } else {
                o.kind.color()
            };
            if o.kind.solid() {
                self.dot(p + vec2(0.055, 0.06), 0.014, r + 0.04, 0x255049);
                self.tower(p, 0.015, 0.33, [r, r * 0.93], c, 16);
                self.dot(p, 0.35, r * 0.73, 0xffefae);
                self.dot(p, 0.36, r * 0.54, c);
                if o.kind == Kind::Slider {
                    self.strip(
                        p - Vec2::X * r * 0.39,
                        p + Vec2::X * r * 0.39,
                        0.07,
                        0.37,
                        0xffffff,
                    )
                }
            } else {
                self.dot(p, 0.018, r, 0xfff1cb);
                self.dot(p, 0.02, r * 0.92, c);
                for i in -1..=1 {
                    let q = p + Vec2::Y * r * 0.35 * i as f32;
                    match o.kind {
                        Kind::Water if g.course != 8 => {
                            let phase = 2.6 * g.time + p.x + 2.1 * i as f32;
                            let center =
                                p + vec2(0.39 * i as f32 + 0.075 * phase.sin(), 0.08 * phase.cos())
                                    * r;
                            self.ripple(center, r * (0.42 + 0.1 * phase.cos()), phase, 0xacf3ff);
                        }
                        Kind::Boost => {
                            for s in [-1., 1.] {
                                self.strip(
                                    q + vec2(s * 0.38, -0.11) * r,
                                    q + Vec2::Y * 0.11 * r,
                                    0.042,
                                    0.023,
                                    0x336536,
                                )
                            }
                        }
                        Kind::Portal | Kind::Vortex | Kind::Exit => {
                            let d = Vec2::from_angle(g.time * 2. + i as f32 * TAU / 3.) * r * 0.61;
                            self.strip(p - d * 0.34, p + d, 0.06, 0.024, 0xffffff);
                            if o.kind == Kind::Exit {
                                self.strip(p - d, p + d, 0.05, 0.025, 0xffffff)
                            }
                        }
                        _ => self.strip(
                            q - Vec2::X * r * 0.35,
                            q + Vec2::X * r * 0.35,
                            0.032,
                            0.024,
                            0xffffff,
                        ),
                    }
                }
            }
        }
        for f in [Some(h.feature), h.second].into_iter().flatten() {
            let start = self.vertices.len();
            self.prop(f, g);
            if !vr {
                for v in &mut self.vertices[start..] {
                    let z = v.p[2];
                    let offset = Self::projection(f.kind) * z;
                    // A facade projects beyond its foundations on the map.
                    // Sample the slope at its foot so the roof stays straight.
                    let base = vec2(v.p[0], v.p[1]);
                    v.p[0] += offset.x + LIFT * (h.surface(base + offset).0 - h.surface(base).0);
                    v.p[1] += offset.y;
                }
            }
        }
        self.dot(h.cup, 0.025, 0.24, 0xffffff);
        self.dot(h.cup, 0.026, 0.202, 0x0a1826);
        let pole = h.cup + Vec2::Y * 0.19;
        let flag = if active { 0xff3858 } else { 0xffcb62 };
        if vr {
            // Numbered tee markers help visitors navigate the whole course.
            let marker = h.banks[0][0] - vec2(0.23, 0.24);
            self.tower(marker, 0., 0.51, [0.045; 2], trim, 6);
            let at = |x: f32, z: f32| (marker + Vec2::X * x).extend(z);
            self.quad(
                [
                    at(-0.21, 0.5),
                    at(0.21, 0.5),
                    at(0.21, 0.98),
                    at(-0.21, 0.98),
                ],
                0x182541,
                1.,
            );
            let digit = [0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f][n];
            for (i, (x, z, horizontal)) in [
                (0., 0.9, true),
                (0.09, 0.82, false),
                (0.09, 0.66, false),
                (0., 0.58, true),
                (-0.09, 0.66, false),
                (-0.09, 0.82, false),
                (0., 0.74, true),
            ]
            .into_iter()
            .enumerate()
            {
                if digit & (1 << i) == 0 {
                    continue;
                }
                let (w, h) = if horizontal {
                    (0.1, 0.019)
                } else {
                    (0.019, 0.08)
                };
                self.quad(
                    [
                        at(x - w, z - h),
                        at(x + w, z - h),
                        at(x + w, z + h),
                        at(x - w, z + h),
                    ]
                    .map(|v| v - Vec3::Y * 0.006),
                    0xffed98,
                    1.,
                );
            }
            self.tower(pole, 0., 1.68, [0.023; 2], 0xffffff, 6);
        } else {
            let tip = pole - Vec2::X * 0.91;
            self.strip(pole, tip, 0.04, 0.22, 0xffffff);
        }
        let time = g.time + n as f32 * 0.43;
        let cloth = |u: f32| {
            let wave = pennant(u, time);
            let half = 0.185 * (1. - u);
            if vr {
                let p = pole.extend(1.495) + wave;
                [p + Vec3::Z * half, p - Vec3::Z * half]
            } else {
                let p = pole + vec2(-0.725 - wave.z, wave.x * 0.82);
                [
                    (p - Vec2::X * half).extend(0.24),
                    (p + Vec2::X * half).extend(0.24),
                ]
            }
        };
        let mut edge = cloth(0.);
        for i in 1..=10 {
            let u = i as f32 / 10.;
            let next = cloth(u);
            let shade = 0.91 + 0.12 * (time * 3.25 - u * 6.2).cos();
            self.quad([edge[0], edge[1], next[1], next[0]], flag, shade);
            edge = next;
        }
        if !active {
            return;
        }
        if g.ready() {
            // Follow the aim with a putter head and shaft, behind the ball.
            let dir = g.direction();
            let side = dir.perp();
            let p = g.ball - dir * (0.21 + g.power * 0.25);
            self.strip(p - side * 0.24, p + side * 0.24, 0.11, 0.12, 0x192d48);
            self.strip(p - side * 0.22, p + side * 0.22, 0.074, 0.13, 0xdde8fa);
            self.strip(p - dir * 0.046, p + dir * 0.046, 0.028, 0.14, 0x172337);
            if vr {
                let heel = p - side * 0.18;
                self.tower(heel, 0.13, 0.73, [0.014; 2], 0xdde8fa, 7);
                self.tower(heel, 0.86, 0.28, [0.024; 2], 0x173648, 7);
            }
            for i in 1..=24 {
                let p = g.ball + g.direction() * (0.16 + i as f32 * 0.125);
                if !(0.0..12.0).contains(&p.y) {
                    break;
                }
                let [left, right] = h.bounds(p.y);
                if p.x < left || p.x > right {
                    break;
                }
                self.dot(
                    p,
                    0.06,
                    0.035,
                    if i as f32 <= g.power * 24. {
                        0xffff80
                    } else {
                        0x316453
                    },
                )
            }
        }
        if g.delay > 0. && matches!(g.phase, Phase::Sunk | Phase::Play) {
            let sunk = g.phase == Phase::Sunk;
            let t = 1. - g.delay / if sunk { 1.15 } else { 0.78 };
            let count = if sunk && g.score[g.n] == 1 { 60 } else { 26 };
            for i in 0..count {
                let a = i as f32 * 2.4;
                let spread = if sunk { 1. } else { 0.52 };
                let p = g.ball
                    + Vec2::from_angle(a) * (0.15 + t * spread * (1. + 0.35 * (a * 7.).cos()));
                let z = spread * (5.6 + (a * 4.).cos()) * t * (1. - t);
                let color = if sunk {
                    [0xffd844, 0xfd4480, 0x4affcc, 0xffffff][i % 4]
                } else if g.course == 8 {
                    0xffb024
                } else {
                    0x91ffff
                };
                let p = if vr { p } else { p - Vec2::X * z * 0.44 };
                let r = 0.047 * (1. - t * t);
                self.tower(
                    p,
                    if vr { z + 0.06 } else { 3.6 },
                    r * 1.6,
                    [r, 0.],
                    color,
                    4,
                );
            }
        }
        if g.phase != Phase::Sunk && (g.phase == Phase::Choose || !g.in_tunnel()) {
            let ball = if g.phase == Phase::Choose {
                h.tee
            } else {
                g.ball
            };
            let r = if g.phase == Phase::Play && g.delay > 0. {
                R * g.delay / 0.78
            } else {
                R
            };
            self.dot(ball + vec2(0.026, 0.025), 0.035, r * 1.13, 0x1a3543);
            let height = if g.phase == Phase::Choose {
                0.
            } else {
                g.motion.height
            };
            let mut ball = ball;
            let mut height = height;
            // Offset the centre along the inward rail normal, including
            // on the inverted section where the ball hangs below the track.
            if let Some((a, _)) = g.motion.rail
                && g.phase != Phase::Choose
            {
                ball.y -= a.sin() * r;
                height += r * (a.cos() - 1.);
            }
            if !vr {
                ball += Self::projection(h.feature.kind) * height
            }
            // Draw the visible ball above the terrain on the overhead map.
            let base = 0.035 + if vr { height } else { 3.5 };
            self.tower(ball, base, r, [0., r], 0xc2daf1, 16);
            self.tower(ball, base + r, r * 0.74, [r, r * 0.72], 0xffffff, 16);
            self.tower(
                ball,
                base + r * 1.74,
                r * 0.26,
                [r * 0.72, 0.],
                0xffffff,
                16,
            );
        }
    }
    pub fn build(g: &Golf, vr: bool) -> Self {
        let [ground, _, _, _sky] = COURSES[g.course].colors;
        let mut m = Self {
            vertices: Vec::with_capacity(if vr { 80000 } else { 6000 }),
            origin: Vec2::ZERO,
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            eye: g.eye,
            eye_height: 0.,
            marker_height: 0.,
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            sky: rgb(_sky),
        };
        if vr {
            m.quad(
                [
                    vec3(-120., -100., 0.),
                    vec3(120., -100., 0.),
                    vec3(120., 120., 0.),
                    vec3(-120., 120., 0.),
                ],
                ground,
                1.,
            );
            for i in 0..40 {
                let angle = i as f32 * TAU / 40.;
                let p = vec2(0., 21.) + Vec2::from_angle(angle) * 40.;
                m.tower(p, 0., 7. + 4. * (angle * 13.).sin(), [6., 0.], ground, 6);
            }
            for y in [-2., 14., 30., 46.] {
                m.strip(vec2(-14., y), vec2(14., y), 1.12, 0.003, 0xb79e77)
            }
            for x in [-13.5, -4.5, 4.5, 13.5] {
                m.strip(vec2(x, -2.), vec2(x, 46.), 1.12, 0.004, 0xb79e77)
            }
        }
        for n in 0..9 {
            if !vr && n != g.n {
                continue;
            }
            if vr {
                m.origin = offset(n)
            }
            if g.phase == Phase::Choose {
                m.green(g, &Hole::new(g.course, 0), n, false)
            } else if n == g.n {
                m.green(g, &g.hole, n, vr)
            } else {
                m.green(g, &Hole::new(g.course, n), n, vr)
            }
            if !vr {
                // Group the trees and props into groves around the apron.
                let mut rng = fastrand::Rng::with_seed((g.course * 113 + n * 73 + 7) as u64);
                for side in [-1., 1.] {
                    for j in 0..5 {
                        let x = (j as f32 - 2.) * 1.41 + 0.34 * (rng.f32() - 0.5);
                        let y = if side < 0. { -0.78 } else { 12.68 } + 0.43 * (rng.f32() - 0.5);
                        let p = vec2(x, y);
                        if (j + n + usize::from(side > 0.)) % 2 == 1 {
                            for _ in 0..5 {
                                let q = p + vec2(rng.f32() - 0.5, 0.91 * (rng.f32() - 0.5));
                                m.rock(q, 0.14 + rng.f32() * 0.22, 0.34, 0x918975);
                                m.plant(q + vec2(0.24, 0.17), 0.19, 0xffcf46, g.time);
                            }
                            continue;
                        }
                        let start = m.vertices.len();
                        m.landmark(p, g);
                        let scale = 0.60 + rng.f32() * 0.39;
                        for v in &mut m.vertices[start..] {
                            let q = p.extend(0.) + (Vec3::from(v.p) - p.extend(0.)) * scale;
                            v.p = q.into()
                        }
                    }
                }
                continue;
            }
            for x in [-3.8, 3.8] {
                for y in [0.4, 4.1, 8.2, 11.7] {
                    let jitter = (y * 87.0_f32 + x * 31. + n as f32).sin();
                    if matches!(g.hole.terrain,Terrain::Creek(c) if n==g.n && (c.y-y).abs()<1.45) {
                        continue;
                    }
                    let p = vec2(x, y + jitter * 0.85);
                    if jitter > -0.2 {
                        let start = m.vertices.len();
                        m.landmark(p, g);
                        let base = (p + m.origin).extend(0.);
                        for v in &mut m.vertices[start..] {
                            v.p = (base + (Vec3::from(v.p) - base) * (0.64 + 0.41 * jitter)).into();
                        }
                    } else {
                        m.rock(p, 0.42, 0.62, 0x998d77);
                        m.plant(p - Vec2::Y * 0.48, 0.37, 0xffcc57, g.time);
                    }
                }
            }
        }
        if vr {
            if let Some(p) = g.teleport {
                m.origin = Vec2::ZERO;
                let marker_start = m.vertices.len();
                for i in 0..24 {
                    let unit = |j| Vec2::from_angle(j as f32 * TAU / 24.);
                    m.strip(
                        p + unit(i) * 0.31,
                        p + unit(i + 1) * 0.31,
                        0.07,
                        0.18,
                        0x45ffff,
                    );
                }
                m.tower(p, 0.18, 0.48, [0.08, 0.], 0xffffff, 8);
                for v in &mut m.vertices[marker_start..] {
                    v.p[2] += m.marker_height;
                }
            }
            // A sign above the current green reuses the score strip on the desktop mirror.
            let mill = g.hole.feature.kind == Stunt::Mill;
            let p = offset(g.n) + if mill { vec2(-2.95, 3.7) } else { vec2(0., 8.) };
            let scale = if mill { 0.43 } else { 1. };
            let sign = |u: f32, v: f32| Vertex {
                p: [
                    p.x + (u - 0.4) * 11. * scale,
                    p.y,
                    1.48 + g.hole.elevation(g.hole.tee.y).0 + (2.12 - v * 7.33) * scale,
                ],
                color: [-1., u, v],
            };
            let a = sign(0.063, 0.01);
            let b = sign(0.74, 0.01);
            let c = sign(0.74, 0.10);
            let d = sign(0.063, 0.10);
            m.vertices.extend([a, b, c, a, c, d]);
        }
        m
    }
}
