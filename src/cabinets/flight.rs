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
        let tail = self.p - self.v.normalize() * 16.;
        let col = if foe { 0xff315d } else { 0x31f6ff };
        streak(s, tail, self.p, 11., 104., color(0x201332, 0.7));
        streak(s, tail, self.p, 7., 105., color(col, 1.));
        streak(s, tail, self.p, 2.5, 106., color(0xffffff, 1.));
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
    let ink = 0x131d43;
    let body = if ferry { 0xff9938 } else { 0x34ddff };
    let shade = if ferry { 0xe74020 } else { 0x3e63ce };
    if flame {
        let end = at(0., 32. + (t * 46.).sin() * 5.);
        facet(s, [at(-7., 10.), at(7., 10.), end], 115., 0xff5e32);
        facet(s, [at(-4., 10.), at(4., 10.), at(0., 24.)], 116., 0xffed8d);
    }
    for side in [-1., 1.] {
        if ferry {
            streak(
                s,
                at(7. * side, 5.),
                at(15. * side, 16.),
                3. * k,
                118.,
                color(0xfff4d2, 1.),
            );
            streak(
                s,
                at(10. * side, 16.),
                at(20. * side, 16.),
                4. * k,
                119.,
                color(body, 1.),
            );
        } else {
            facet(
                s,
                [at(0., -15.), at(20. * side, 17.), at(0., 10.)],
                118.,
                ink,
            );
            facet(
                s,
                [at(0., -12.), at(17. * side, 14.), at(0., 8.)],
                119.,
                shade,
            );
            facet(
                s,
                [at(5. * side, 1.), at(17. * side, 14.), at(9. * side, 11.)],
                120.,
                body,
            );
        }
    }
    if ferry {
        // The rescue capsule has two oxygen tanks and a blinking beacon.
        for side in [-1., 1.] {
            let x = side * 14.;
            streak(s, at(x, -6.), at(x, 8.), 9. * k, 119., color(ink, 1.));
            streak(s, at(x, -5.), at(x, 7.), 6. * k, 120., color(0xfff2df, 1.));
            streak(s, at(x, 1.), at(x, 5.), 6. * k, 121., color(shade, 1.));
        }
        streak(s, at(0., -11.), at(0., -20.), 2. * k, 119., color(ink, 1.));
        disk(
            s,
            at(0., -20.),
            2.8 * k,
            120.,
            if (t * 6.).cos() > 0. {
                0xfff080
            } else {
                0xff4441
            },
        );
        disk(s, p, 16. * k, 120., ink);
        disk(s, p, 14. * k, 121., body);
        disk(s, at(-1., -2.), 11. * k, 122., 0xffdc77);
        streak(s, at(-7., 10.), at(7., 10.), 3. * k, 123., color(shade, 1.));
        for x in [-4., 0., 4.] {
            disk(s, at(x, 10.), 0.9 * k, 124., ink);
        }
    } else {
        facet(s, [at(-10., 11.), at(10., 11.), at(0., -24.)], 120., ink);
        facet(s, [at(-8., 9.), at(8., 9.), at(0., -21.)], 121., 0xf6fcff);
        facet(s, [at(0., 9.), at(8., 9.), at(0., -21.)], 122., body);
    }
    disk(
        s,
        at(0., -1.),
        if ferry { 9. * k } else { 6. * k },
        124.,
        ink,
    );
    disk(
        s,
        at(0., -2.),
        if ferry { 7. * k } else { 4. * k },
        125.,
        0x2285ac,
    );
    disk(s, at(-1.4, -3.5), 2.3 * k, 126., 0xe7ffff);
}
