// Landscaping follows the playable boundary. Keep the putting surface
// continuous across mesh strips and the stonework outside the rebound line.
use super::*;
use crate::golf::terrain::Crossing;

fn stone(course: usize) -> u32 {
    [
        0xb7b1a1, 0xffd299, 0xe79062, 0xccecff, 0xc29277, 0x968ead, 0xa997c5, 0x76a9b5, 0x88515b,
        0xc588ae,
    ][course]
}

impl World {
    pub(super) fn rock(&mut self, p: Vec2, r: f32, h: f32, c: u32) {
        let seed = p.x * 45. + p.y * 87.;
        let corner = |i: usize| {
            let a = TAU * (i % 6) as f32 / 6. + seed;
            let v = Vec2::from_angle(a) * r * (0.94 + 0.13 * (seed + 3. * a).sin());
            (
                (p + v).extend(0.004),
                (p + v * 0.72).extend(h * (0.71 + 0.14 * a.sin())),
            )
        };
        let peak = (p + vec2(-0.25, -0.17) * r).extend(h);
        for i in 0..6 {
            let (a, b) = corner(i);
            let (d, c1) = corner(i + 1);
            let sun = 0.14 * (seed + i as f32 * TAU / 6. + 0.45).cos();
            self.quad([a, b, c1, d], c, 0.56 - sun);
            self.tri([b, peak, c1], c, 0.91 - sun);
        }
    }

    pub(super) fn plant(&mut self, p: Vec2, r: f32, accent: u32, time: f32) {
        let start = self.vertices.len();
        let seed = p.y * 31. + p.x;
        for i in 0..9 {
            let a = seed + i as f32 * 2.4;
            let d = Vec2::from_angle(a) * r;
            let tip =
                (p + d * (0.79 + 0.2 * a.cos())).extend(0.04 + r * (0.72 + 0.52 * (a * 4.).sin()));
            let mid = (p + d * 0.44).extend(0.04 + r * 0.39);
            let root = p.extend(0.01);
            for s in [-1., 1.] {
                let side = mid + (d.perp() * s * 0.19).extend(-0.02);
                self.tri(
                    [root, side, tip],
                    if i % 3 == 0 { 0xb8da51 } else { 0x44b567 },
                    0.76 + s * 0.19,
                )
            }
        }
        for i in 0..3 {
            let q = p + Vec2::from_angle(seed + i as f32 * 2.1) * r * 0.44;
            self.tower(q, r * 0.66, 0.08, [0.012, 0.068], accent, 5);
        }
        self.sway(start, p, time, r + 0.04, r * 0.12);
    }

    // Taper a curved reflection at both ends. Keep it below the bridge decks.
    pub(super) fn ripple(&mut self, p: Vec2, radius: f32, phase: f32, color: u32) {
        let point = |u: f32| {
            let bend = 0.22 * (1. - u * u) + 0.09 * (phase + 4. * u).sin();
            let center = (p + vec2(bend, u) * radius).extend(0.031);
            let width = Vec3::X * (0.017 * (1. - u * u));
            [center - width, center + width]
        };
        let mut edge = point(-1.);
        for i in 1..=6 {
            let next = point(i as f32 / 3. - 1.);
            self.quad([edge[0], edge[1], next[1], next[0]], color, 1.);
            edge = next;
        }
    }

    fn river(&mut self, c: Crossing, g: &Golf, vr: bool, detail: bool) {
        let lava = g.course == 8;
        let [deep, light, foam] = if lava {
            [0xd43312, 0xff752a, 0xffdc76]
        } else {
            [0x0986aa, 0x22c3cc, 0xc1ffff]
        };
        let end = 3.49;
        let at = |x: f32, t: f32| vec2(x, c.channel(x) + t * c.span);
        // Two crossing wave trains. Fade the displacement out at the banks
        // so the visible edge always matches the water hazard.
        let wave = |x: f32, t: f32| {
            if lava {
                return 0.;
            }
            (x * 6. + 1.8 * t - g.time * 2.3).sin() + 0.4 * (x * 11. - 3. * t - g.time * 3.1).sin()
        };
        let surface = |x: f32, t: f32| {
            let swell = wave(x, t) * (1. - t * t);
            at(x, t + 0.08 * swell).extend(0.021 + 0.005 * swell)
        };
        for i in 0..40 {
            let x = -end + i as f32 * end / 20.;
            let b = x + end / 20.;
            let mut edge = [surface(x, -1.), surface(b, -1.)];
            for (t, color) in [
                (-0.87, light),
                (-0.3, deep),
                (0.24, deep),
                (0.79, deep),
                (1., light),
            ] {
                let next = [surface(x, t), surface(b, t)];
                let shade = 1. + 0.055 * wave(x, t);
                self.quad([edge[0], edge[1], next[1], next[0]], color, shade);
                edge = next;
            }
            if detail && !lava {
                let seed = i as f32 * 2.4;
                let phase = g.time * 2.3 + seed;
                let x = x * 0.93 + 0.14 * phase.sin();
                let across = 0.52 * (seed + 0.18 * phase.cos()).sin();
                let radius = c.span * (0.22 + 0.095 * phase.cos());
                self.ripple(
                    at(x, across),
                    radius,
                    phase,
                    if i % 3 == 0 { foam } else { light },
                );
            } else if detail {
                let u = (i as f32 * 0.377 + g.time * 0.045).fract();
                let t = 0.78 * (i as f32 * 35.).sin();
                let x = (2. * u - 1.) * (end - 0.24);
                self.strip(
                    at(x, t),
                    at(x + 0.09 + u * 0.14, t),
                    0.018,
                    0.024,
                    if i % 3 == 0 { foam } else { light },
                );
            }
        }
        // A rock-lined plunge pool closes the stream beside the footpath.
        for i in 0..16 {
            let a = i as f32 * TAU / 32.;
            let edge = |t: f32| {
                vec2(
                    end + 0.29 * t.sin(),
                    c.channel(end) + (c.span + 0.08) * t.cos(),
                )
            };
            self.tri(
                [vec2(end, c.channel(end)), edge(a), edge(a + TAU / 32.)].map(|p| p.extend(0.022)),
                deep,
                1.,
            );
            if i % 2 == 0 {
                self.rock(edge(a), 0.13 + 0.05 * a.cos(), 0.21, stone(g.course));
            }
        }
        for (x, w) in c.decks {
            let a = c.y - c.half_length();
            let length = 2. * (c.y - a);
            let boards = (length / 0.16).round() as usize;
            for i in 0..boards {
                let y = a + length * (i as f32 + 0.5) / boards as f32;
                let p = vec2(x, y);
                let wood = [0xc88549, 0xe5a863, 0xc98c4f, 0xd19758][i % 4];
                self.strip(
                    p - Vec2::X * w,
                    p + Vec2::X * w,
                    length / boards as f32 - 0.009,
                    0.037,
                    wood,
                );
            }
            for s in [-1., 1.] {
                let edge = x + w * s;
                self.strip(vec2(edge, a), vec2(edge, a + length), 0.045, 0.04, 0x743b26);
                for y in [a, a + length] {
                    self.tower(vec2(edge, y), 0.02, 0.18, [0.057; 2], 0x764531, 6);
                    self.dot(vec2(edge, y), 0.204, 0.043, 0xffcc77)
                }
            }
        }
        if c.gated {
            let (x, w) = c.decks[0];
            let z = c.gate_height(g.time);
            let lamp = if z < 0.035 + 2. * R {
                0xff2334
            } else {
                0x44ff80
            };
            for side in [-1., 1.] {
                let base = vec2(x + side * w, c.y);
                self.tower(base, 0.04, 1., [0.063; 2], 0x333857, 8);
                self.tower(base, 1.04, 0.12, [0.085, 0.06], lamp, 8);
            }
            for i in 0..7 {
                let a = x - w + i as f32 * 2. * w / 7.;
                let b = a + 2. * w / 7.;
                let color = if i % 2 == 0 { 0xe73543 } else { 0xfff7cd };
                for side in [-1., 1.] {
                    let y = c.y + side * 0.055;
                    self.quad(
                        [
                            vec3(a, y, z),
                            vec3(b, y, z),
                            vec3(b, y, z + 0.14),
                            vec3(a, y, z + 0.14),
                        ],
                        color,
                        1.,
                    );
                }
                let top = if vr || i % 2 != 0 { color } else { lamp };
                self.strip(vec2(a, c.y), vec2(b, c.y), 0.11, z + 0.14, top);
            }
        }
        // Spring-fed cascade at one end, with foam and moving streaks.
        let x = -3.45;
        let z = if vr { 1.52 } else { 0.54 };
        for s in [-1., 1.] {
            for j in 0..3 {
                let p = vec2(x + j as f32 * 0.19, c.y + s * (0.53 + j as f32 * 0.087));
                self.rock(p, 0.29, z * (1.04 - 0.27 * j as f32), stone(g.course));
            }
        }
        for i in 0..7 {
            let y = c.y - 0.42 + i as f32 * 0.12;
            let fall = |t: f32, d: f32| vec3(x - 0.07 + 0.48 * t, y + d, 0.03 + z * (1. - t * t));
            self.quad(
                [fall(0., 0.), fall(0., 0.124), fall(1., 0.124), fall(1., 0.)],
                if i % 2 == 0 { light } else { foam },
                0.94,
            );
            if detail {
                let t = (g.time * 1.46 + i as f32 * 0.312).fract() * 0.8;
                let a = vec3(0.016, 0., 0.01);
                self.quad(
                    [
                        fall(t, 0.02),
                        fall(t, 0.06),
                        fall(t + 0.17, 0.06),
                        fall(t + 0.17, 0.02),
                    ]
                    .map(|p| p + a),
                    foam,
                    1.,
                );
                self.dot(
                    vec2(x + 0.48 + 0.06 * (g.time * 5. + i as f32).cos(), y + 0.06),
                    0.044,
                    0.084,
                    foam,
                );
            }
        }
    }

    pub(super) fn retaining_walls(&mut self, h: &Hole, g: &Golf, vr: bool) {
        let stone = stone(g.course);
        let mut wall = |a: Vec2, b: Vec2, i: usize| {
            let (za, zb) = (h.surface(a).0, h.surface(b).0);
            if za.max(zb) < 0.01 {
                return;
            }
            let point = |p: Vec2, z: f32| {
                if vr {
                    p.extend(z)
                } else {
                    (p - Vec2::X * LIFT * z).extend(-0.015 + 0.01 * z)
                }
            };
            // Courses of masonry follow the edge all the way to ground level.
            for j in 0..3 {
                let t = j as f32 / 3.;
                let u = (j + 1) as f32 / 3.;
                self.quad(
                    [
                        point(a, t * za),
                        point(b, t * zb),
                        point(b, u * zb),
                        point(a, u * za),
                    ],
                    stone,
                    0.37 + j as f32 * 0.14 + ((i + 3 * j) % 5) as f32 * 0.032,
                );
            }
        };
        for (i, pair) in h.banks.windows(2).enumerate() {
            for side in 0..2 {
                let shift = if vr {
                    Vec2::X * (side as f32 - 0.5) * 0.94
                } else {
                    Vec2::ZERO
                };
                wall(pair[0][side] + shift, pair[1][side] + shift, i)
            }
        }
        for [a, b] in [h.banks[0], h.banks[terrain::ROWS - 1]] {
            let shift = if vr { Vec2::X * 0.47 } else { Vec2::ZERO };
            wall(a - shift, b + shift, 0)
        }
    }
    pub(super) fn garden(&mut self, h: &Hole, g: &Golf, vr: bool, n: usize) {
        let [_, turf, trim, _] = COURSES[g.course].colors;
        let detail = !vr || g.eye.distance(self.origin + vec2(0., 6.)) < 13.;
        let mut rng = fastrand::Rng::with_seed((g.course * 99 + n + 113) as u64);
        let dark = matches!(g.course, 5 | 6 | 8 | 9);
        let stone = stone(g.course);
        let water = |p: Vec2| matches!(h.terrain,Terrain::Creek(c) if (p.y-c.channel(p.x)).abs()<c.span+0.2);
        // Interpolate the green between rail samples. A subtle diagonal
        // checker and a dark fringe distinguish short turf from rough.
        let cols = if matches!(h.terrain, Terrain::Ridge(_)) {
            12
        } else {
            4
        };
        for (i, row) in h.banks.windows(2).enumerate() {
            let [a, b] = row[0];
            let [d, c] = row[1];
            for j in 0..cols {
                let t = j as f32 / cols as f32;
                let u = (j + 1) as f32 / cols as f32;
                let corners = [a.lerp(b, t), a.lerp(b, u), d.lerp(c, u), d.lerp(c, t)];
                let mid = (corners[0] + corners[2]) * 0.5;
                let (_, slope) = h.surface(mid);
                let light =
                    0.93 + 0.038 * ((i / 4 + j) % 2) as f32 + 0.69 * slope.dot(vec2(-0.74, 0.86));
                self.quad(corners.map(|p| p.extend(0.01)), turf, light);
            }
            let y = (a.y + d.y) * 0.5;
            if let Some(lane) = h.fairway(y) {
                for side in 0..2 {
                    let [p, q] = [[a, d], [b, c]][side];
                    let inner = |p: Vec2| vec2(h.fairway(p.y).unwrap_or(lane)[side], p.y);
                    let l = inner(p);
                    let r = inner(q);
                    self.quad(
                        [p, l, r, q].map(|v| v.extend(0.016)),
                        0xf5bd68,
                        0.96 + 0.04 * (i % 2) as f32,
                    );
                    if lane[0] < lane[1] {
                        self.strip(l, r, 0.045, 0.02, 0xffedbd);
                    }
                    if detail {
                        let mut dots = fastrand::Rng::with_seed((i * 47 + side) as u64);
                        for _ in 0..6 {
                            let t = dots.f32();
                            let center = p.lerp(q, t).lerp(l.lerp(r, t), dots.f32());
                            self.strip(center, center + vec2(0.04, 0.01), 0.021, 0.019, 0xc88646);
                        }
                    }
                }
            }
            // Paired chevrons point uphill on the steep part of each ramp.
            let slope = h.elevation(y).1;
            if slope.abs() > 0.22 && i % 2 == 0 && !water(vec2(0., y)) {
                for (p, q) in [(a, b), (b, a)] {
                    let tip = p.lerp(q, 0.15) + Vec2::Y * (0.1 + slope.signum() * 0.1);
                    for sign in [-1., 1.] {
                        self.strip(
                            tip,
                            tip + vec2(sign * 0.095, -0.12 * slope.signum()),
                            0.035,
                            0.017,
                            0xd9ffa8,
                        );
                    }
                }
            }
            for side in 0..2 {
                let s = if side == 0 { -1. } else { 1. };
                let (a, b) = (row[0][side], row[1][side]);
                let p = (a + b) * 0.5;
                let normal = (b - a).perp().normalize() * -s;
                let rough = Vec2::X * s * 0.165;
                self.quad(
                    [a, b, b - rough, a - rough].map(|p| p.extend(0.012)),
                    turf,
                    0.6,
                );
                if vr {
                    let outside = Vec2::X * s * 0.47;
                    self.quad(
                        [a, b, b + outside, a + outside].map(|v| v.extend(0.003)),
                        stone,
                        0.57,
                    );
                }
                if water(p) {
                    continue;
                }
                self.strip(a, b, 0.085, 0.086, if dark { trim } else { 0xcdb48c });
                self.quad(
                    [
                        a.extend(0.01),
                        b.extend(0.01),
                        b.extend(0.087),
                        a.extend(0.087),
                    ],
                    stone,
                    0.51,
                );
                let r = 0.103 + 0.08 * rng.f32();
                if detail || i % 2 == 0 {
                    self.rock(
                        p + normal * (r + 0.035),
                        r,
                        r * (0.65 + 0.66 * rng.f32()),
                        stone,
                    );
                }
                if i % 5 == n % 5 && detail {
                    let q = p + normal * 0.44;
                    if q.x.abs() < 3.39 && !water(q) {
                        self.plant(
                            q,
                            0.17 + 0.12 * rng.f32(),
                            [0xff6d7c, 0xffdc74, 0xfff4df][i % 3],
                            g.time,
                        );
                    }
                }
                if dark && i % 6 == 1 {
                    let q = p + normal * 0.25;
                    self.tower(q, 0., 0.31, [0.038; 2], 0x372445, 5);
                    let lamp = self.vertices.len();
                    self.tower(q, 0.31, 0.09, [0.079; 2], 0xffec96, 6);
                    let warmth = 0.95 + 0.05 * (g.time * 1.6 + q.y * 2.3 + q.x).sin();
                    for v in &mut self.vertices[lamp..] {
                        v.color[1] *= warmth;
                        v.color[2] *= warmth * warmth;
                    }
                }
            }
        }
        for [a, b] in [h.banks[0], h.banks[terrain::ROWS - 1]] {
            self.strip(a, b, 0.12, 0.09, stone);
        }
        match h.terrain {
            Terrain::Creek(c) => self.river(c, g, vr, detail),
            Terrain::Garden(p) => {
                self.dot(p, 0.019, 0.78, 0x233f36);
                for i in 0..7 {
                    let d = Vec2::from_angle(TAU * i as f32 / 7.);
                    self.rock(p + d * 0.54, 0.24, 0.25 + 0.24 * rng.f32(), stone);
                    if i % 2 == 0 {
                        self.plant(p + d * 0.33, 0.32, trim, g.time)
                    }
                }
                self.rock(p, 0.36, 0.72, stone);
            }
            Terrain::Ridge(p) => {
                for j in 0..3 {
                    let d = vec2(1.35, 1.12) * (1. - j as f32 * 0.27);
                    for i in 0..24 {
                        let arc = |u: f32| p + Vec2::from_angle(TAU * u / 24.) * d;
                        self.strip(arc(i as f32), arc(i as f32 + 0.55), 0.022, 0.021, 0xc3efb2)
                    }
                }
            }
        }
    }
}
