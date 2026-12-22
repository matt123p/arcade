// Animated silhouettes around the same vulnerable central reactor.
use super::*;

// The same geometry is animated on the hull and in free fall. Freeze its
// local animation at impact and spin it around its own centre of mass.
struct Pose {
    origin: Vec2,
    time: f32,
    age: f32,
}

impl Pose {
    fn section(flight: &Flight, slot: usize) -> Option<Self> {
        if let Some(hit) = flight.detached[slot] {
            let age = flight.time - hit.time;
            return (age < 1.1).then_some(Self {
                origin: hit.origin,
                time: hit.time,
                age,
            });
        }
        Some(Self {
            origin: flight.guardian.as_ref()?.p,
            time: flight.time,
            age: 0.,
        })
    }

    fn transform(&self, s: &mut Scene, pivot: Vec2) -> (Vec2, Vec2) {
        let age = self.age;
        if age == 0. {
            return (self.origin, Vec2::X);
        }
        let side = pivot.x.signum();
        let spin = Vec2::from_angle(side * age * (4.6 + pivot.y * 0.014));
        let travel = vec2(side * 185., 1100. * age - 130.) * age;
        let u = age / 0.27;
        if u < 1. {
            let joint = self.origin + pivot * 0.6;
            for i in 0..7 {
                let dir = Vec2::from_angle(i as f32 * TAU / 7.);
                let spark = joint + dir * (u * 68.);
                streak(s, spark, spark + dir * 13., 3., 140., color(GOLD, 1. - u));
            }
        }
        (self.origin + travel + pivot - spin.rotate(pivot), spin)
    }
}

pub(super) fn limbs(s: &mut Scene, flight: &Flight, tint: u32, porcelain: u32) {
    for (slot, side) in [-1., 1., 1., -1.].into_iter().enumerate() {
        let Some(pose) = Pose::section(flight, slot) else {
            continue;
        };
        let pair = slot / 2;
        let stage = flight.stage;
        let (x, y) = match stage {
            1 => [(67., -70.), (59., 40.)],
            2 => [(35., 90.), (100., 0.)],
            3 => [(87., -71.), (30., 63.)],
            4 => [(77., 54.), (135., -48.)],
            5 => [(67., 56.), (88., -60.)],
            6 => [(90., 70.), (34., 82.)],
            8 => [(110., -30.), (85., 53.)],
            _ => [(105., -22.), (105., 42.)],
        }[pair];
        let (p, rotation) = pose.transform(s, vec2(side * x, y));
        let mut h = HullArt {
            scene: s,
            p,
            rotation,
            scale: vec2(side, 1.),
            z: 124.,
        };
        let t = pose.time;
        match (stage, pair) {
            (1, 0) => {
                let ear = 99. + 7. * (t * 3.).sin();
                h.plate(INK, &[(20., -46.), (ear, -137.), (82., -4.), (45., 20.)]);
                h.plate(porcelain, &[(24., -47.), (ear, -137.), (75., -12.)]);
                h.plate(0xb22068, &[(40., -47.), (ear - 9., -110.), (66., -20.)]);
                h.strip(PINK, 3., &[(40., -47.), (ear - 9., -110.), (66., -20.)]);
            }
            (1, 1) => {
                // Cheek armour sits over the face and under the snout.
                h.z = 126.;
                h.plate(porcelain, &[(0., 81.), (25., 23.), (104., 7.), (48., 61.)]);
                h.plate(0xe22960, &[(40., 28.), (103., 8.), (50., 40.)]);
                h.strip(PINK, 3., &[(60., 46.), (116., 28.)]);
                h.strip(PINK, 2., &[(48., 58.), (104., 54.)]);
            }
            (2, 0) => {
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
            }
            (2, 1) => {
                let tip = -33. + 37. * (t * 3.).sin();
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
            }
            (3, 0) => {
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
            }
            (3, 1) => {
                h.z = 126.;
                let jaw = 7. * (t * 5.).sin();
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
            (4, 0) => {
                for i in 0..3 {
                    let y = 22. * i as f32;
                    let foot = 108. + 13. * (t * 5. + i as f32).sin();
                    let leg = [(32., y), (100. - y * 0.6, 23. + y), (foot - y, 65. + y)];
                    h.strip(INK, 16., &leg);
                    h.strip(0xf54758, 8., &leg);
                }
            }
            (4, 1) => {
                let pinch = 14. * (t * 4.).sin();
                h.strip(INK, 28., &[(51., 11.), (132., -9.), (144., -64.)]);
                h.plate(
                    0xbd224d,
                    &[
                        (108., -47.),
                        (137., -89.),
                        (179., -82.),
                        (184., -38.),
                        (143., -17.),
                    ],
                );
                h.plate(
                    0xff6750,
                    &[
                        (111., -47.),
                        (85. + pinch, -115.),
                        (134., -92.),
                        (145., -51.),
                    ],
                );
                h.plate(
                    tint,
                    &[
                        (144., -54.),
                        (175., -128. + pinch),
                        (189., -79.),
                        (183., -40.),
                    ],
                );
                h.lamp(146., -48., 12., GOLD);
            }
            (5, _) => {
                let wing = 159. + 28. * (t * 5.).sin();
                let sign = if pair == 0 { 1. } else { -1. };
                let x = if sign < 0. { wing } else { wing * 0.74 };
                h.plate(
                    INK,
                    &[
                        (9., 0.),
                        (x * 0.47, sign * 92.),
                        (x, sign * 124.),
                        (x * 0.86, sign * 25.),
                        (48., -sign * 10.),
                    ],
                );
                h.plate(
                    0x742fbd,
                    &[
                        (17., 0.),
                        (x * 0.5, sign * 86.),
                        (x - 8., sign * 114.),
                        (x * 0.79, sign * 28.),
                    ],
                );
                h.plate(
                    0xc84ac4,
                    &[
                        (17., 0.),
                        (x * 0.7, sign * 66.),
                        (x - 8., sign * 114.),
                        (x * 0.79, sign * 28.),
                    ],
                );
                h.strip(
                    tint,
                    4.,
                    &[(20., 0.), (x * 0.52, sign * 84.), (x - 7., sign * 114.)],
                );
                h.lamp(x * 0.64, sign * 53., 20., tint);
            }
            (6, _) => {
                for i in if pair == 0 { 3..5 } else { 0..3 } {
                    let x = 12. + i as f32 * 22.;
                    let mut last = (x, 10.);
                    for j in 1..=9 {
                        let u = j as f32 / 9.;
                        let next = (
                            x + u * 23. * (t * 4. + i as f32 - u * 6.).sin(),
                            10. + u * (146. - i as f32 * 12.),
                        );
                        h.strip(
                            if i % 2 == 0 { tint } else { 0x7087ff },
                            7. - 4. * u,
                            &[last, next],
                        );
                        last = next;
                    }
                    h.lamp(last.0, last.1, 6., tint);
                }
            }
            (8, _) => {
                let lift = 34. * (t * 3.).sin();
                for i in if pair == 0 { 0..2 } else { 2..5 } {
                    let n = i as f32;
                    let tip = (201. - n * 25., -71. + lift + n * 43.);
                    h.plate(
                        INK,
                        &[
                            (17., -18.),
                            (tip.0 - 56., tip.1 - 14.),
                            tip,
                            (tip.0 - 54., tip.1 + 43.),
                            (18., 43.),
                        ],
                    );
                    h.plate(
                        0xbc441c,
                        &[
                            (23., 5.),
                            (tip.0 - 57., tip.1 - 9.),
                            tip,
                            (tip.0 - 58., tip.1 + 32.),
                        ],
                    );
                    h.strip(tint, 4., &[(31., 5.), (tip.0 - 55., tip.1 - 8.), tip]);
                }
            }
            (9, _) => {
                for i in (pair..4).step_by(2) {
                    let n = i as f32;
                    let knee = (100. + 42. * (n * 1.05).sin(), -96. + n * 63.);
                    let leg = [
                        (44., n * 16. - 27.),
                        knee,
                        (knee.0 + 27., knee.1 + 21.),
                        (knee.0 + 14. * (4. * t + n).sin(), knee.1 + 62.),
                    ];
                    h.strip(INK, 17., &leg);
                    h.strip(0x9475ef, 7., &leg);
                    h.lamp(knee.0, knee.1, 10., tint);
                }
            }

            _ => unreachable!(),
        }
    }
}

impl HullArt<'_> {
    fn lamp(&mut self, x: f32, y: f32, r: f32, col: u32) {
        let p = self.p + self.rotation.rotate(vec2(x, y) * self.scale);
        disk(self.scene, p, r, self.z, INK);
        disk(self.scene, p, r * 0.68, self.z, col);
        disk(
            self.scene,
            p - vec2(r * 0.13, r * 0.18),
            r * 0.28,
            self.z,
            WHITE,
        );
    }

    pub(super) fn crab(&mut self, tint: u32) {
        self.plate(
            INK,
            &[(0., -64.), (64., -48.), (95., -2.), (53., 64.), (0., 75.)],
        );
        self.plate(0xf74456, &[(0., -57.), (56., -43.), (85., -6.), (0., 13.)]);
        self.plate(0xab1548, &[(0., 15.), (83., -3.), (44., 52.), (0., 67.)]);
        self.strip(tint, 5., &[(5., -49.), (52., -36.), (71., -15.)]);
        self.strip(INK, 12., &[(35., -40.), (47., -77.)]);
        self.lamp(47., -78., 15., GOLD);
    }

    pub(super) fn moth(&mut self, tint: u32) {
        self.strip(tint, 3., &[(8., -39.), (30., -107.), (61., -128.)]);
        self.lamp(61., -128., 7., PINK);
        self.plate(INK, &[(0., -72.), (35., -35.), (28., 44.), (0., 116.)]);
        self.plate(0x6254da, &[(0., -67.), (27., -30.), (0., 98.)]);
        for i in 0..3 {
            let y = 42. + i as f32 * 14.;
            self.strip(tint, 4., &[(0., y), (21. - i as f32 * 5., y - 8.)]);
        }
    }

    pub(super) fn jelly(&mut self, t: f32, tint: u32) {
        let rim = 120. + 10. * (t * 3.).sin();
        self.plate(
            INK,
            &[
                (0., -111.),
                (63., -92.),
                (100., -53.),
                (rim, 21.),
                (0., 50.),
            ],
        );
        self.plate(
            0x3159b8,
            &[
                (0., -101.),
                (61., -86.),
                (95., -47.),
                (rim - 8., 10.),
                (0., -5.),
            ],
        );
        self.plate(0x20afb6, &[(0., -101.), (45., -70.), (66., -5.), (0., -9.)]);
        self.strip(
            tint,
            5.,
            &[(0., -105.), (61., -88.), (96., -49.), (rim, 14.), (0., -4.)],
        );
        for i in 1..4 {
            self.lamp(i as f32 * 30., 17., 9., tint);
        }
    }

    pub(super) fn raptor(&mut self, tint: u32) {
        self.plate(INK, &[(0., -58.), (79., -85.), (52., 22.), (0., 98.)]);
        self.plate(WHITE, &[(0., -57.), (89., -94.), (56., -25.), (0., -2.)]);
        self.strip(tint, 5., &[(9., -10.), (43., -22.), (66., -50.)]);
        self.plate(0xff7619, &[(0., -2.), (28., 32.), (0., 96.)]);
        self.plate(GOLD, &[(0., -2.), (28., 32.), (0., 42.)]);
    }

    pub(super) fn spider(&mut self, tint: u32) {
        self.plate(
            INK,
            &[(0., -106.), (55., -72.), (77., -9.), (47., 55.), (0., 76.)],
        );
        self.plate(
            0x503085,
            &[(0., -96.), (51., -63.), (60., -15.), (0., -38.)],
        );
        self.strip(tint, 5., &[(0., -90.), (36., -67.), (0., -44.)]);
        for (x, y, r) in [(17., -24., 10.), (42., -15., 14.), (58., 4., 8.)] {
            self.lamp(x, y, r, tint);
        }
        self.plate(WHITE, &[(18., 43.), (44., 31.), (40., 77.), (15., 99.)]);
    }
}

// Later stations vary their spoke layout, panel pitch and orbit.
pub(super) fn rotor(s: &mut Scene, flight: &Flight, tint: u32) {
    let stage = flight.stage;
    let sun = stage == 7;
    let count = if sun { 12 } else { 3 + (stage - 10) % 7 };
    let orbit = if sun {
        0.55
    } else if stage.is_multiple_of(2) {
        -0.31
    } else {
        0.38
    };

    for i in 0..count {
        let Some(pose) = Pose::section(flight, i as usize % 4) else {
            continue;
        };
        let t = pose.time;
        let d = Vec2::from_angle(t * orbit + i as f32 * TAU / count as f32);
        let (p, spin) = pose.transform(s, d * 93.);
        let d = spin.rotate(d);
        let w = d.perp();
        if sun {
            let tip = p + d * (125. + 11. * (t * 3. + i as f32).sin()) + w * 34.;
            facet(
                s,
                [p + d * 43. - w * 21., tip, p + d * 86. + w * 15.],
                124.,
                0xfd4527,
            );
            facet(s, [p + d * 50., tip, p + d * 90. - w * 4.], 124., GOLD);
        } else {
            let reach = 108. + 12. * (t * 2. + i as f32).sin();
            let hub = p + d * reach;
            let pitch = ((stage / 7) % 5) as f32 * 0.24 - 0.24;
            let w = w.rotate(Vec2::from_angle(pitch));
            let d = -w.perp();
            let span = if count < 6 { 48. } else { 30. };
            s.beam(p, hub, 17., 124., INK);
            s.beam(p, hub, 5., 124., tint);
            s.beam(hub - w * span, hub + w * span, 37., 124., INK);
            for j in -2..=2 {
                let a = hub + w * span * j as f32 * 0.4;
                s.beam(a - d * 14., a + d * 14., span * 0.32, 124., 0x5167c6);
            }
            disk(s, hub, 13., 125., INK);
            disk(s, hub, 8., 125., tint);
        }
    }
    let Some(g) = &flight.guardian else { return };
    let p = g.p;
    let phase = flight.time * orbit;
    disk(s, p, 75., 125., INK);
    disk(s, p, 65., 125., if sun { 0xd13b25 } else { 0x364297 });
    disk(s, p, 47., 125., INK);
    ring(s, p, Vec2::splat(56.), 126., color(tint, 1.));
    for i in 0..6 {
        let a = p + Vec2::from_angle(i as f32 * TAU / 6. - phase * 2.) * 56.;
        disk(s, a, 6., 126., WHITE);
    }
}
