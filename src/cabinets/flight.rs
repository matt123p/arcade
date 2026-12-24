use super::{Events, Input, STEP, art::*};
use crate::{
    model::{color, streak},
    render::Scene,
};
use glam::{Vec2, vec2};
use std::f32::consts::FRAC_PI_2;

pub const SKY: Vec2 = vec2(1200., 666.);
pub fn wrap(p: Vec2) -> Vec2 {
    let offset = vec2(0., 84.);
    (p - offset).rem_euclid(SKY) + offset
}
pub fn distance(a: Vec2, b: Vec2) -> f32 {
    let d = (a - b).abs();
    d.min((SKY - d).abs()).length()
}
pub struct Bolt {
    pub p: Vec2,
    pub v: Vec2,
    pub life: f32,
}
impl Bolt {
    pub fn draw(&self, s: &mut Scene, foe: bool) {
        let tail = self.p - self.v.normalize_or_zero() * 16.;
        let col = if foe { 0xff274c } else { 0x33eaff };
        s.beam(tail, self.p, 3.6, 105., col);
        s.beam(
            tail,
            self.p,
            1.2,
            106.,
            if foe { 0xffb649 } else { 0xf3ffff },
        );
    }
}
pub struct Pilot {
    pub p: Vec2,
    pub v: Vec2,
    pub angle: f32,
    pub bolts: Vec<Bolt>,
    pub grace: f32,
    thrust: bool,
    cooldown: f32,
}
impl Pilot {
    pub fn new(p: Vec2) -> Self {
        Self {
            p,
            v: Vec2::ZERO,
            angle: -FRAC_PI_2,
            bolts: vec![],
            grace: 2.,
            thrust: false,
            cooldown: 0.,
        }
    }
    pub fn advance(&mut self, input: &Input, events: &mut Events, gravity: f32) {
        let ferry = gravity > 0.;
        self.grace = (self.grace - STEP).max(0.);
        self.cooldown -= STEP;
        let turn = (input.right as i8 - input.left as i8) as f32;
        if ferry {
            // The rescue pod self-levels when the pilot lets go.
            let desired = -FRAC_PI_2 + turn * 1.08;
            self.angle += (desired - self.angle).clamp(-4. * STEP, 4. * STEP);
        } else {
            self.angle += turn * 4.35 * STEP;
        }
        let dir = Vec2::from_angle(self.angle);
        if input.up && !self.thrust {
            events.tones.push((92., 158., 0.12));
        }
        self.thrust = input.up;
        if self.thrust {
            self.v += dir * STEP * if ferry { 423. } else { 338. };
        }
        self.v.y += gravity * STEP;
        self.v *= 1.
            - STEP
                * if input.down {
                    4.1
                } else if ferry {
                    0.48
                } else {
                    0.13
                };
        self.v = self.v.clamp_length_max(if ferry { 305. } else { 390. });
        self.p += self.v * STEP;
        if !ferry {
            self.p = wrap(self.p);
        }
        self.bolts.retain_mut(|b| {
            b.life -= STEP;
            b.p += b.v * STEP;
            if !ferry {
                b.p = wrap(b.p);
            }
            b.life > 0. && (0. ..=1200.).contains(&b.p.x) && (84. ..=750.).contains(&b.p.y)
        });
        if input.fire && self.cooldown <= 0. {
            // Ferry cannons hang below the cabin and swivel with the helm.
            let aim = if ferry {
                vec2(turn * 1.5, 1.).normalize()
            } else {
                dir
            };
            self.bolts.push(Bolt {
                p: self.p + aim * 20.,
                v: aim * 645. + self.v * 0.42,
                life: if ferry { 1.2 } else { 0.82 },
            });
            self.cooldown = 0.155;
            events.tones.push((880., 224., 0.077));
        }
    }
    pub fn draw(&self, s: &mut Scene, t: f32, ferry: bool, dead: bool) {
        for b in &self.bolts {
            b.draw(s, false);
        }
        if dead {
            return;
        }
        if self.grace > 0. {
            for i in 0..14 {
                let a = t * 1.6 + i as f32 * std::f32::consts::TAU / 14.;
                streak(
                    s,
                    self.p + Vec2::from_angle(a) * 30.,
                    self.p + Vec2::from_angle(a + 0.27) * 30.,
                    2.,
                    110.,
                    color(0xaaffff, self.grace.min(1.) * 0.9),
                );
            }
        }
        ship(s, self.p, self.angle, t, self.thrust, ferry, 1.);
    }
}

pub fn ship(s: &mut Scene, p: Vec2, angle: f32, t: f32, flame: bool, ferry: bool, k: f32) {
    let rot = Vec2::from_angle(angle + FRAC_PI_2);
    let at = |x, y| p + rot.rotate(vec2(x, y)) * k;
    let outline = if ferry { 0xffba48 } else { 0x64faff };
    if flame {
        let tip = at(0., 30. + (t * 46.).sin() * 5.);
        trace(
            s,
            &[at(-5., 10.), tip, at(5., 10.)],
            1.9 * k,
            115.,
            0xff6429,
        );
        s.beam(at(0., 11.), at(0., 18.), 2.2 * k, 116., 0xffed91);
    }
    if ferry {
        // A pressure cabin with a wraparound window and folding landing legs.
        let cabin = [
            (-7., -13.),
            (7., -13.),
            (14., -5.),
            (14., 4.),
            (8., 10.),
            (-8., 10.),
            (-14., 4.),
            (-14., -5.),
            (-7., -13.),
        ]
        .map(|(x, y)| at(x, y));
        hull(s, &cabin, p, 11. * k, 117., 0xbd562c);
        trace(s, &cabin, 2.1 * k, 118., outline);
        let glass =
            [(-9., -2.), (-5., -7.), (5., -7.), (9., -2.), (-9., -2.)].map(|(x, y)| at(x, y));
        trace(s, &glass, 1.5 * k, 119., 0x71faff);
        for d in [-1., 1.] {
            trace(
                s,
                &[at(11. * d, 7.), at(16. * d, 16.), at(20. * d, 16.)],
                1.9 * k,
                120.,
                0xffedbc,
            );
            s.beam(at(11. * d, 16.), at(16. * d, 16.), 1.9 * k, 120., 0xffedbc);
        }
        s.beam(at(0., -13.), at(0., -18.), 1.3 * k, 121., outline);
        let lamp = if (t * 6.).cos() > 0. {
            0xfff5a0
        } else {
            0xff4c24
        };
        s.beam(at(0., -19.), at(0., -19.), 3.5 * k, 122., lamp);
    } else {
        let wing = [
            at(0., -22.),
            at(17., 15.),
            at(0., 9.),
            at(-17., 15.),
            at(0., -22.),
        ];
        hull(s, &wing, p, 11. * k, 117., 0x287bb7);
        trace(s, &wing, 2.1 * k, 118., outline);
        trace(
            s,
            &[at(-5., 4.), at(0., -6.), at(5., 4.)],
            1.45 * k,
            119.,
            0xebffff,
        );
    }
}
