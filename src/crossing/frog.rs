//! Waiting poses are local to the model, so a shiver never moves the hitbox.
use super::{game::Game, weather::Weather};
use crate::{
    launcher::{GOLD, MINT, PAPER},
    model::Model,
    render::Scene,
};
use Weather::*;
use glam::{Mat3, Vec2, Vec3, vec2};

const INK: u32 = 0x112239;
const LIME: u32 = 0xadf75f;
const RED: u32 = 0xf14d48;

#[derive(Clone, Copy)]
pub struct Frog {
    weather: Weather,
    time: f32,
    idle: f32,
    nervous: bool,
    snow: f32,
}

impl Frog {
    pub fn resting(weather: Weather, time: f32) -> Self {
        Self {
            weather,
            time,
            idle: 0.,
            nervous: false,
            snow: 0.,
        }
    }
    pub fn player(g: &Game) -> Self {
        Self {
            weather: g.weather(),
            time: g.time,
            idle: g.idle,
            nervous: g.nervous(),
            snow: g.snow,
        }
    }

    pub fn draw(self, s: &mut Scene, p: Vec2, k: f32, h: f32, angle: f32) {
        let t = self.time;
        let cold = matches!(self.weather, Cold | Ice | Snow);
        // Ease each gesture in and out, then vary what the frog does next.
        let beat = self.idle % 10.8;
        let gesture = |start: f32, duration: f32| {
            let u = ((beat - start) / duration).clamp(0., 1.);
            (u * std::f32::consts::PI).sin().max(0.)
        };
        let react = gesture(0.45, 3.3) + gesture(6.4, 2.3);
        let fear = if self.nervous {
            (self.idle * 5.).min(1.)
        } else if self.weather == Storm {
            react
        } else {
            0.
        };
        let shiver = if cold { react * (1. - fear) } else { 0. };
        let wipe = if self.weather == Sun {
            react * (1. - fear)
        } else {
            0.
        };
        let yawn = gesture(3.75, 2.65) * (1. - fear);
        let tap = gesture(8.7, 2.)
            + if matches!(self.weather, Rain | Wind) {
                react
            } else {
                0.
            };
        let shake = (t * 39.).sin() * (shiver * 2.1 + fear);
        let sway = 0.045 * tap * (t * 5.).sin() + shake * 0.018;
        let breath = (t * 3.1).sin() * (self.idle * 2.).min(1.);
        let mut m = Model {
            scene: s,
            origin: (p + vec2(shake, breath + 3. * fear)).extend(215.),
            matrix: Mat3::from_rotation_z(angle + sway) * Mat3::from_rotation_x(-0.23) * k,
        };
        let blink = if (t + 0.9).rem_euclid(3.6) < 0.085 {
            1.5
        } else {
            10. + fear * 2. - yawn * 8. - shiver * 3.
        };
        let coat = match self.weather {
            Rain => 0xffbf21,
            Sun => 0x24cdd7,
            Wind => 0xbd4922,
            Cold => 0x4556b9,
            Snow => 0xcc315d,
            Ice => 0x8b46db,
            Storm => 0x294a6e,
        };
        for d in [-1., 1.] {
            let foot = if d > 0. {
                tap * 5. * (t * 16.).sin()
            } else {
                0.
            };
            m.body([d * 15., 9. + h * 6., 0.], [13., 13., 10.], 5., 0x44ab43);
            m.body(
                [d * 16., 14. + h * 9. + foot, 4.],
                [13., 7., 6.],
                3.,
                if cold { INK } else { LIME },
            );
        }
        m.body([0., 6., 5.], [30., 23., 12.], 9., coat);
        m.body(
            [0., 10., 12.],
            [20., 8., 4.],
            3.,
            if self.weather == Storm { GOLD } else { PAPER },
        );
        m.body([0., -5., 10.], [37., 23., 13.], 8., 0x85de44);
        for d in [-1., 1.] {
            let look = tap * 2.3 * (t * 3.).sin() + fear * 1.7;
            m.body([d * 10., -14., 11.], [16., 16., 11.], 7., 0x57b735);
            m.body([d * 10., -14., 17.], [12., blink + 2., 6.], 5., PAPER);
            m.body(
                [d * 10. + look, -14., 21.],
                [7. - fear * 2., blink, 4.],
                3.,
                INK,
            );
            if blink > 2. {
                m.body([d * 10. - 1. + look, -16., 23.], [2.7, 2.7, 1.], 1., PAPER);
            }
            m.body([d * 12., -4., 17.], [6., 3., 2.], 1., 0xff9579);
            m.body([d * 5., -4., 17.], [2., 2., 2.], 0.8, INK);
        }
        let gasp = yawn + fear;
        m.body(
            [0., 0., 17.],
            [10. - 3. * gasp, 2. + 6. * gasp, 3.],
            1. + 2. * gasp,
            INK,
        );
        self.outfit(&mut m, coat);
        // The near hand wipes the brow, covers a yawn or hugs the scarf.
        for d in [-1., 1.] {
            let hand = if d > 0. { wipe } else { 0. };
            let cover = if d < 0. { yawn } else { 0. };
            let x = d * (18. - hand * 15. - cover * 12. - shiver * 11. + fear * 4.);
            let y = -2. - h * 5. - hand * 20. + cover * 5. + shiver * 11. - fear * 9.;
            let a = vec2(d * 14., 7.);
            let b = vec2(x, y);
            let arm = b - a;
            let center = (a + b) * 0.5;
            let rot = m.matrix;
            let origin = m.origin;
            m.origin += rot * center.extend(13.);
            m.matrix *= Mat3::from_rotation_z(arm.to_angle());
            m.body([0.; 3], [arm.length() + 4., 7., 6.], 3., coat);
            m.matrix = rot;
            m.origin = origin;
            m.body(
                [x, y, 18. + hand * 10. + cover * 4.],
                [9., 9., 8.],
                4.,
                if cold { GOLD } else { LIME },
            );
        }
        if wipe > 0. {
            let u = (t * 1.25).fract();
            let r = 3.5 * wipe * (1. - u);
            m.body(
                [-22., -14. + u * 24., 21.],
                [r * 2., r * 3., 3.],
                r,
                0x56e8ff,
            );
        }
        if shiver > 0. {
            let u = (t * 0.9).fract();
            let r = (u * std::f32::consts::PI).sin() * shiver;
            for i in [0., 1., 2.] {
                m.body(
                    [6. + i * 4. + u * 18., -u * 15. + i * 2., 25.],
                    [9. * r, 7. * r, 4. * r],
                    3.,
                    0xd2f5ff,
                );
            }
        }
    }

    fn outfit(self, m: &mut Model, coat: u32) {
        match self.weather {
            Rain => {
                m.body([0., -12., 4.], [45., 29., 13.], 10., coat);
                m.body([0., -24., 13.], [31., 10., 12.], 5., coat);
                m.body([0., -21., 19.], [45., 5., 7.], 2., 0xffdc48);
                for x in [-5., 5.] {
                    m.body([x, 10., 15.], [3., 3., 2.], 1., INK);
                }
            }
            Sun => {
                m.body([0., -24., 10.], [32., 10., 14.], 5., RED);
                m.body([4., -21., 17.], [39., 5., 6.], 2., 0xff7252);
                for x in [-8., 0., 8.] {
                    m.body([x, 10., 15.], [4., 6., 2.], 1., coat);
                }
            }
            Wind | Cold => {
                let scarf = if self.weather == Cold { 0xff754a } else { GOLD };
                m.body([0., 6., 16.], [35., 6., 5.], 2., scarf);
                m.body([-9., 12., 16.], [7., 13., 4.], 2., scarf);
                if self.weather == Wind {
                    m.body([0., -23., 9.], [35., 8., 11.], 4., 0xba562d);
                    for x in [-9., 9.] {
                        m.drum([x, -24., 18.], 6., 3., Vec3::Z, INK);
                        m.drum([x, -24., 20.], 4., 3., Vec3::Z, MINT);
                    }
                } else {
                    m.body([0., -21., 7.], [39., 7., 6.], 3., INK);
                    for d in [-1., 1.] {
                        m.body([d * 20., -13., 13.], [9., 16., 11.], 4., RED);
                    }
                }
            }
            Snow => {
                m.body([0., -24., 12.], [31., 12., 14.], 6., coat);
                m.body([0., -21., 18.], [39., 6., 8.], 2., 0xff939c);
                m.body([3., -30., 13.], [10., 10., 10.], 4., GOLD);
                for i in 0..7 {
                    let amount = (self.snow * 7. - i as f32).clamp(0., 1.);
                    if amount > 0. {
                        let x = ((i * 3) % 7) as f32 * 5. - 15.;
                        m.body(
                            [x, -26. - (3. - x.abs() / 5.) * 1.4, 22.],
                            [9., 10. * amount, 7.],
                            3.,
                            PAPER,
                        );
                    }
                }
            }
            Ice => {
                m.body([0., -17., 5.], [41., 24., 15.], 9., coat);
                m.body([0., -22., 14.], [39., 6., 9.], 3., MINT);
                m.body([0., -25., 15.], [7., 9., 11.], 3., PAPER);
                for d in [-1., 1.] {
                    m.body([d * 17., 19., 4.], [14., 3., 5.], 1., 0xd8f7ff);
                }
            }
            Storm => {
                m.body([0., -12., 4.], [45., 30., 13.], 10., coat);
                m.body([0., -22., 15.], [40., 6., 7.], 3., GOLD);
                m.drum([0., -23., 20.], 7., 5., Vec3::Z, INK);
                m.drum([0., -23., 23.], 5., 4., Vec3::Z, PAPER);
            }
        }
    }
}
