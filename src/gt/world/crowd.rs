//! Trackside terraces share the same lap coordinates as the road and sound.
use super::*;

struct Stand {
    offset: f32,
    half_length: f32,
    side: f32, // Zero for stands on both sides.
}

// The main grandstand straddles the timing line. Smaller terraces alternate
// sides, leaving open stretches for the circuit's own scenery.
fn stand(track: &Track, distance: f32) -> Stand {
    let spacing = track.length / 12.;
    let s = (distance - 12.).rem_euclid(track.length);
    let index = (s / spacing).round() as usize;
    let main = index.is_multiple_of(12);
    Stand {
        offset: s - index as f32 * spacing,
        half_length: if main { 54. } else { 28. },
        side: if main {
            0.
        } else if (index + track.id).is_multiple_of(2) {
            1.
        } else {
            -1.
        },
    }
}

pub(in crate::gt) fn volume(r: &Race) -> f32 {
    if !matches!(r.phase, Phase::Grid | Phase::Race) {
        return 0.;
    }
    let group = stand(&r.track, r.cars[0].distance);
    // Fade to silence before switching to the next group, even beside the
    // longer start/finish stands on the shortest circuit.
    let fade = (r.track.length / 24. - group.half_length).min(42.);
    let falloff = ((group.offset.abs() - group.half_length) / fade).clamp(0., 1.);
    let level = if r.grid > 0. {
        0.32 + 0.15 * (3. - r.grid)
    } else if r.boost > 0. || r.drifting || group.side == 0. {
        1.
    } else {
        0.72
    };
    level * (1. - falloff).powi(2)
}

impl World<'_> {
    pub(super) fn terraces(
        &mut self,
        r: &Race,
        dist: f32,
        idx: usize,
        a: Frame,
        b: Frame,
    ) -> [bool; 2] {
        let stand = stand(&r.track, dist + 2.);
        let mut occupied = [false; 2];
        if stand.offset.abs() > stand.half_length {
            return occupied;
        }
        let gap = dist - r.cars[0].distance;
        let t = r.time - r.grid;
        let id = r.track.id;
        let accents = [[0xff5144, 0x17dbc9], [0x296dff, GOLD], [0xff348f, AQUA]][id];
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            if stand.side != 0. && side != stand.side {
                continue;
            }
            occupied[i] = true;
            let stripe = accents[(idx / 3 + i) % 2];
            let strip = |world: &mut Self, x, y, u, v, rgb| {
                world.face(
                    [
                        a.at(side * x, y, 0.),
                        b.at(side * x, y, 0.),
                        b.at(side * u, v, 0.),
                        a.at(side * u, v, 0.),
                    ],
                    rgb,
                );
            };
            // Front fascia and safety rail above the track barrier.
            strip(self, 9.15, -0.5, 9.15, 1.34, GLASS);
            strip(self, 9.14, 0.84, 9.14, 1.25, stripe);
            strip(self, 9.14, 1.25, 9.14, 1.34, WHITE);
            strip(self, 9.14, 1.74, 9.14, 1.82, STEEL);
            self.block(a, [side * 9.15, 1.54, 0.], [0.09, 0.56, 0.09], STEEL);
            let mut rng = fastrand::Rng::with_seed((idx * 17 + i * 313 + id) as u64);
            for row in 0..3 {
                let x = 9.15 + row as f32 * 1.03;
                let y = 0.9 + row as f32 * 0.83;
                strip(self, x, y, x + 1.03, y, STEEL);
                strip(self, x + 1.03, y, x + 1.03, y + 0.83, GLASS);
                // Close the ends of the steps, including on elevated bends.
                for edge in [a, b] {
                    self.face(
                        [
                            edge.at(side * x, -0.5, 0.),
                            edge.at(side * (x + 1.03), -0.5, 0.),
                            edge.at(side * (x + 1.03), y, 0.),
                            edge.at(side * x, y, 0.),
                        ],
                        GLASS,
                    );
                }
                for seat in 0..4 {
                    let u = (seat as f32 + 0.42 + rng.f32() * 0.16) * 0.25;
                    let base = a
                        .at(side * (x + 0.5), y, 0.)
                        .lerp(b.at(side * (x + 0.5), y, 0.), u);
                    let seed = rng.u32(..);
                    let flag = row == 2 && seat == 2 && idx % 4 == i;
                    let view = self.view(base);
                    if view.z < 0. || view.x.abs() > view.z + 2. {
                        continue;
                    }
                    // Track the approaching car with a turn of the upper body.
                    let ahead = gap + 4. * u;
                    let forward =
                        (-a.right * side - a.forward * (ahead / 12.).clamp(-0.8, 1.1)).normalize();
                    let pose = Frame {
                        p: base,
                        forward,
                        right: a.up.cross(forward),
                        up: a.up,
                    };
                    let excitement = (1. - (ahead - 10.).abs() / 52.).clamp(0., 1.);
                    self.fan(
                        pose,
                        seed,
                        t,
                        excitement,
                        if flag { Some(stripe) } else { None },
                    );
                }
            }
        }
        occupied
    }

    fn fan(&mut self, mut f: Frame, seed: u32, t: f32, cheer: f32, flag: Option<u32>) {
        let skin = [0xffc189, 0xb56b46, 0xffdbb8, 0x844435, 0xe39761][seed as usize % 5];
        let shirt = PAINT[(seed >> 5) as usize % PAINT.len()];
        let hair = [BLACK, 0x5c3025, 0xf5b355, 0x352237][(seed >> 10 & 3) as usize];
        let phase = (seed >> 12 & 255) as f32 * (TAU / 256.);
        let beat = t * (7. + (seed >> 20 & 7) as f32 * 0.57) + phase;
        let bounce = beat.sin().max(0.).powi(2) * cheer * 0.22;
        let height = 1.47 + (seed >> 24 & 15) as f32 * 0.022;
        let depth = self.view(f.p).z;
        let near = depth < 52.;
        f.p += f.up * (height + bounce);
        let pt = |x, y, z| f.at(x, y, z);
        let mut panel = |x: f32, y: f32, w: f32, h: f32, z, c| {
            self.face(
                [
                    pt(x - w, y, z),
                    pt(x + w, y, z),
                    pt(x + w, y + h, z),
                    pt(x - w, y + h, z),
                ],
                c,
            );
        };
        if depth > 110. {
            panel(0., -0.99, 0.32, 0.89, 0., shirt);
            panel(0., -0.14, 0.17, 0.30, 0.03, skin);
            return;
        }
        if near {
            for d in [-1., 1.] {
                panel(d * 0.125, -height, 0.091, height - 0.86, 0., BLACK);
                panel(d * 0.125, -height, 0.104, 0.10, 0.035, WHITE);
            }
        } else {
            panel(0., -height, 0.19, height - 0.86, 0., BLACK);
        }
        panel(0., -0.86, 0.245, 0.68, 0., shirt);
        panel(0., -0.21, 0.163, 0.36, 0.03, skin);
        panel(0., 0.065, 0.18, 0.115, 0.05, hair);
        if near {
            if seed & 2 == 0 {
                panel(0., -0.74, 0.244, 0.068, 0.008, WHITE);
            } else if seed & 4 == 0 {
                panel(0., -0.52, 0.244, 0.12, 0.008, shade(shirt, 0.68));
            }
            panel(0., -0.24, 0.105, 0.055, 0.015, shade(shirt, 0.55));
            if seed & 1 == 0 {
                panel(0., 0.09, 0.181, 0.112, 0.06, shirt);
                panel(0.018, 0.052, 0.205, 0.046, 0.085, shade(shirt, 1.35));
            }
            for d in [-1., 1.] {
                panel(d * 0.067, -0.043, 0.021, 0.054, 0.039, BLACK);
            }
            panel(0., -0.149, 0.043, 0.03 + 0.038 * cheer, 0.039, 0x682537);
        }
        if near {
            // A little depth on the shirts and caps keeps the silhouettes
            // readable from the far lane at the exit of a bend.
            for d in [-1., 1.] {
                self.face(
                    [
                        pt(d * 0.245, -0.86, 0.),
                        pt(d * 0.245, -0.18, 0.),
                        pt(d * 0.22, -0.18, -0.19),
                        pt(d * 0.22, -0.86, -0.19),
                    ],
                    shade(shirt, 0.7),
                );
                self.face(
                    [
                        pt(d * 0.163, -0.21, 0.03),
                        pt(d * 0.163, 0.15, 0.03),
                        pt(d * 0.15, 0.15, -0.15),
                        pt(d * 0.15, -0.16, -0.15),
                    ],
                    shade(skin, 0.74),
                );
            }
            self.face(
                [
                    pt(-0.18, 0.18, 0.05),
                    pt(0.18, 0.18, 0.05),
                    pt(0.16, 0.18, -0.15),
                    pt(-0.16, 0.18, -0.15),
                ],
                if seed & 1 == 0 { shirt } else { hair },
            );
        }
        let clap = flag.is_none() && (seed >> 21).is_multiple_of(3);
        for d in [-1., 1.] {
            let shoulder = pt(d * 0.206, -0.31, 0.);
            let wave = (beat + d * 0.82).sin();
            let (elbow, hand) = if clap {
                (
                    pt(d * 0.31, -0.51, 0.17),
                    pt(
                        d * (0.063 + 0.14 * beat.sin().abs()),
                        -0.28 + 0.13 * cheer,
                        0.34,
                    ),
                )
            } else {
                let lift = 0.22 * cheer + 0.06 * wave;
                (
                    pt(d * 0.37, -0.27 + lift, 0.055),
                    pt(d * (0.39 + 0.14 * wave), 0.03 + lift, 0.11),
                )
            };
            let mut limb = |a: Vec3, b: Vec3, r: f32, col| {
                let w = (b - a).cross(f.forward).normalize_or_zero() * r;
                self.face([a - w, a + w, b + w, b - w], col);
            };
            limb(shoulder, elbow, 0.084, shade(shirt, 0.8));
            limb(elbow, hand, 0.055, skin);
            if near {
                let gx = f.right * 0.074;
                let gy = f.up * 0.076;
                self.face(
                    [
                        hand - gx - gy,
                        hand + gx - gy,
                        hand + gx + gy,
                        hand - gx + gy,
                    ],
                    skin,
                );
            }
            if d > 0.
                && let Some(col) = flag
            {
                self.pennant(f, hand, t, phase, col);
            }
        }
    }

    fn pennant(&mut self, f: Frame, hand: Vec3, t: f32, phase: f32, col: u32) {
        let sway = 0.28 * (t * 4.6 + phase).sin();
        let top = hand + f.up * 1.28 + f.right * sway;
        let w = f.right * 0.024;
        self.face([hand - w, hand + w, top + w, top - w], WHITE);
        let cloth = |i: usize, v: f32| {
            let u = i as f32 / 4.;
            let ripple = (u * 6. - t * 7. + phase).sin() * u;
            top + f.right * (1.02 * u)
                + f.up * (0.09 * ripple - v * (1. - u * 0.35))
                + f.forward * (0.18 * ripple)
        };
        for i in 0..4 {
            for (lo, hi, c) in [(0., 0.34, col), (0.34, 0.49, WHITE), (0.49, 0.68, col)] {
                self.face(
                    [
                        cloth(i, lo),
                        cloth(i + 1, lo),
                        cloth(i + 1, hi),
                        cloth(i, hi),
                    ],
                    c,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cheers_follow_the_stands_and_stop_on_pause() {
        for id in 0..NAMES.len() {
            let mut r = Race::new(id, 0);
            assert_eq!(volume(&r), 0.);
            r.start();
            let countdown = volume(&r);
            assert!(countdown > 0.);
            while r.phase == Phase::Grid {
                r.step();
            }
            assert!(volume(&r) > countdown);
            let first = volume(&r);
            r.cars[0].distance = r.track.length;
            assert_eq!(volume(&r), first);
            for i in 1..12 {
                r.cars[0].distance = 12. + i as f32 * r.track.length / 12.;
                assert!(volume(&r) > 0.);
                r.pause();
                assert_eq!(volume(&r), 0.);
                r.resume();
                r.cars[0].distance += r.track.length / 24.;
                assert!(volume(&r) < 0.02);
            }
        }
    }

    #[test]
    fn grandstands_and_entire_field_fit_the_render_buffer() {
        for id in 0..NAMES.len() {
            let mut r = Race::new(id, 0);
            for i in 0..48 {
                let pos = i as f32 * r.track.length / 48.;
                for (j, car) in r.cars.iter_mut().enumerate() {
                    car.distance = pos + j as f32 * 5.;
                }
                let mut s = Scene::drive(1200, 800);
                super::super::draw(&mut s, &r);
                assert!(s.fits_vertex_buffer(), "track {id}, distance {pos}");
            }
        }
    }
}
