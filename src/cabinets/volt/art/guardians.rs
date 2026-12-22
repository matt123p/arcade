// Animated silhouettes around the same vulnerable central reactor.
use super::*;

impl HullArt<'_> {
    fn lamp(&mut self, x: f32, y: f32, r: f32, col: u32) {
        let p = self.p + vec2(x, y) * self.scale;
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

    pub(super) fn crab(&mut self, t: f32, tint: u32) {
        for i in 0..3 {
            let y = 22. * i as f32;
            let foot = 108. + 13. * (t * 5. + i as f32).sin();
            let leg = [(32., y), (100. - y * 0.6, 23. + y), (foot - y, 65. + y)];
            self.strip(INK, 16., &leg);
            self.strip(0xf54758, 8., &leg);
        }
        let pinch = 14. * (t * 4.).sin();
        self.strip(INK, 28., &[(51., 11.), (132., -9.), (144., -64.)]);
        self.plate(
            0xbd224d,
            &[
                (108., -47.),
                (137., -89.),
                (179., -82.),
                (184., -38.),
                (143., -17.),
            ],
        );
        self.plate(
            0xff6750,
            &[
                (111., -47.),
                (85. + pinch, -115.),
                (134., -92.),
                (145., -51.),
            ],
        );
        self.plate(
            tint,
            &[
                (144., -54.),
                (175., -128. + pinch),
                (189., -79.),
                (183., -40.),
            ],
        );
        self.lamp(146., -48., 12., GOLD);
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

    pub(super) fn moth(&mut self, t: f32, tint: u32) {
        let wing = 159. + 28. * (t * 5.).sin();
        for sign in [-1., 1.] {
            let x = if sign < 0. { wing } else { wing * 0.74 };
            self.plate(
                INK,
                &[
                    (9., 0.),
                    (x * 0.47, sign * 92.),
                    (x, sign * 124.),
                    (x * 0.86, sign * 25.),
                    (48., -sign * 10.),
                ],
            );
            self.plate(
                0x742fbd,
                &[
                    (17., 0.),
                    (x * 0.5, sign * 86.),
                    (x - 8., sign * 114.),
                    (x * 0.79, sign * 28.),
                ],
            );
            self.plate(
                0xc84ac4,
                &[
                    (17., 0.),
                    (x * 0.7, sign * 66.),
                    (x - 8., sign * 114.),
                    (x * 0.79, sign * 28.),
                ],
            );
            self.strip(
                tint,
                4.,
                &[(20., 0.), (x * 0.52, sign * 84.), (x - 7., sign * 114.)],
            );
            self.lamp(x * 0.64, sign * 53., 20., tint);
        }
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
        for i in 0..5 {
            let x = 12. + i as f32 * 22.;
            let mut last = (x, 10.);
            for j in 1..=9 {
                let u = j as f32 / 9.;
                let next = (
                    x + u * 23. * (t * 4. + i as f32 - u * 6.).sin(),
                    10. + u * (146. - i as f32 * 12.),
                );
                self.strip(
                    if i % 2 == 0 { tint } else { 0x7087ff },
                    7. - 4. * u,
                    &[last, next],
                );
                last = next;
            }
            self.lamp(last.0, last.1, 6., tint);
        }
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

    pub(super) fn raptor(&mut self, t: f32, tint: u32) {
        let lift = 34. * (t * 3.).sin();
        for i in 0..5 {
            let n = i as f32;
            let tip = (201. - n * 25., -71. + lift + n * 43.);
            self.plate(
                INK,
                &[
                    (17., -18.),
                    (tip.0 - 56., tip.1 - 14.),
                    tip,
                    (tip.0 - 54., tip.1 + 43.),
                    (18., 43.),
                ],
            );
            self.plate(
                0xbc441c,
                &[
                    (23., 5.),
                    (tip.0 - 57., tip.1 - 9.),
                    tip,
                    (tip.0 - 58., tip.1 + 32.),
                ],
            );
            self.strip(tint, 4., &[(31., 5.), (tip.0 - 55., tip.1 - 8.), tip]);
        }
        self.plate(INK, &[(0., -58.), (79., -85.), (52., 22.), (0., 98.)]);
        self.plate(WHITE, &[(0., -57.), (89., -94.), (56., -25.), (0., -2.)]);
        self.strip(tint, 5., &[(9., -10.), (43., -22.), (66., -50.)]);
        self.plate(0xff7619, &[(0., -2.), (28., 32.), (0., 96.)]);
        self.plate(GOLD, &[(0., -2.), (28., 32.), (0., 42.)]);
    }

    pub(super) fn spider(&mut self, t: f32, tint: u32) {
        for i in 0..4 {
            let n = i as f32;
            let knee = (100. + 42. * (n * 1.05).sin(), -96. + n * 63.);
            let leg = [
                (44., n * 16. - 27.),
                knee,
                (knee.0 + 27., knee.1 + 21.),
                (knee.0 + 14. * (4. * t + n).sin(), knee.1 + 62.),
            ];
            self.strip(INK, 17., &leg);
            self.strip(0x9475ef, 7., &leg);
            self.lamp(knee.0, knee.1, 10., tint);
        }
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
pub(super) fn rotor(s: &mut Scene, p: Vec2, t: f32, stage: u32, tint: u32) {
    let sun = stage == 7;
    let count = if sun { 12 } else { 3 + (stage - 10) % 7 };
    let orbit = if sun {
        0.55
    } else if stage.is_multiple_of(2) {
        -0.31
    } else {
        0.38
    };
    let phase = t * orbit;
    for i in 0..count {
        let d = Vec2::from_angle(phase + i as f32 * TAU / count as f32);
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
    disk(s, p, 75., 125., INK);
    disk(s, p, 65., 125., if sun { 0xd13b25 } else { 0x364297 });
    disk(s, p, 47., 125., INK);
    ring(s, p, Vec2::splat(56.), 126., color(tint, 1.));
    for i in 0..6 {
        let a = p + Vec2::from_angle(i as f32 * TAU / 6. - phase * 2.) * 56.;
        disk(s, a, 6., 126., WHITE);
    }
}
