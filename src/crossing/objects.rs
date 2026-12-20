use super::{game::*, weather::Weather};
use crate::{
    launcher::{GOLD, PAPER},
    model::{Model, color},
    render::Scene,
};
use Weather::*;
use glam::{Mat3, Vec2, Vec3, vec2};
use std::f32::consts::TAU;
const INK: u32 = 0x111d38;

pub fn draw(s: &mut Scene, g: &Game) {
    for lane in g.lanes {
        for obj in lane.objects(g.clock) {
            let p = vec2(obj.x, y(lane.row));
            let dir = lane.speed.signum();
            if lane.row >= 7 {
                log(s, g, p, obj, dir);
            } else {
                let fleet = match g.weather() {
                    Rain => [0xff5459, 0xffa327, 0x39b3ed, 0x5ccd9d],
                    Sun => [0xf34179, 0x13bfbf, 0xffc52e, 0x745ee0],
                    Wind => [0xe46126, 0xf2ad35, 0x408778, 0x479ee0],
                    Cold => [0x316199, 0x9662cf, 0x399da0, 0xe15139],
                    Snow => [0xc33739, 0x268293, 0xf89625, 0x35518a],
                    Ice => [0x5d4ad1, 0x206ccb, 0xee5396, 0x2c9587],
                    Storm => [0xf69e1a, 0x326cb0, 0xad3f63, 0x078d89],
                };
                let paint = fleet[(lane.row + obj.variant) % 4];
                vehicle(s, p, obj.length, dir, paint, Some(g.weather()), g.clock);
            }
        }
    }
    for i in 0..4 {
        let dir = g.train_direction();
        let x = 600. + (g.train_front() - 80. - 160. * i as f32 - 600.) * dir;
        if (-90. ..1290.).contains(&x) {
            vehicle(
                s,
                vec2(x, y(5)),
                155.,
                dir,
                if i == 0 { 0xfd563b } else { 0xffa723 },
                None,
                g.clock,
            );
        }
    }
}

fn log(s: &mut Scene, g: &Game, p: Vec2, obj: Object, dir: f32) {
    let w = obj.length;
    let mut m = Model {
        scene: s,
        origin: p.extend(92.),
        matrix: Mat3::from_rotation_x(0.2)
            * Mat3::from_rotation_z(if dir < 0. { TAU / 2. } else { 0. }),
    };
    let weather = g.weather();
    let (bark, wood) = match weather {
        Rain => (0x763d2e, 0xc17843),
        Sun => (0xae6037, 0xf7bf68),
        Wind => (0x873f29, 0xcf6729),
        Cold => (0x534052, 0xae8982),
        Snow => (0x624136, 0xae7551),
        Ice => (0x456687, 0x81c5cc),
        Storm => (0x51374a, 0xaf7147),
    };
    m.body([0., 3., -7.], [w + 2., 42., 6.], 7., 0x103b50);
    if obj.variant == 1 {
        // A bundle of three slim poles tied at both ends.
        for j in [-1., 0., 1.] {
            m.body([0., j * 14., 2.], [w, 14., 14.], 5., bark);
            m.body([0., j * 14. - 1., 9.], [w - 6., 9., 5.], 3., wood);
            for x in [-0.23, 0.14] {
                m.body([w * x, j * 14., 12.], [4., 12., 3.], 1., bark);
            }
        }
    } else {
        m.body([0., 0., 0.], [w, 42., 13.], 8., bark);
        let face = if obj.variant == 3 { 0xd5b081 } else { wood };
        m.body([0., -3., 7.], [w - 2., 32., 5.], 5., face);
        for d in [-1., 1.] {
            m.body([w * 0.16 * d, 7. * d, 11.], [w * 0.30, 3., 1.], 1., bark);
            m.body(
                [w * 0.09 * d, -11. * d, 11.],
                [w * 0.18, 2., 1.],
                1.,
                0xfec373,
            );
        }
        if obj.variant == 3 {
            for i in -3..=3 {
                let v = if i % 2 == 0 { 1. } else { -1. };
                m.body([i as f32 * w * 0.097, 8. * v, 12.], [7., 10., 3.], 2., bark);
            }
        }
        if obj.variant == 0 {
            m.drum([-w * 0.21, 0., 11.], 10., 5., Vec3::Z, bark);
            m.drum([-w * 0.21, 0., 14.], 6., 3., Vec3::Z, 0xe7a461);
        }
    }
    for d in [-1., 1.] {
        m.body([d * (w * 0.5 - 18.), 0., 13.], [8., 43., 7.], 3., 0x62352e);
        m.body([d * (w * 0.5 - 18.), -2., 17.], [3., 37., 3.], 1., GOLD);
    }
    match weather {
        Snow | Ice | Cold => {
            let snow = weather == Snow;
            for i in -3..=3 {
                let x = i as f32 * w * 0.105;
                let depth = if snow {
                    14. + (i as f32 * 2.1 + w).cos() * 4.
                } else {
                    6.
                };
                m.body(
                    [x, -14. * dir, 15.],
                    [w * 0.117, depth, 6.],
                    3.,
                    if snow { PAPER } else { 0xc2eefe },
                );
                if weather == Ice {
                    m.body([x, 15. * dir, 14.], [w * 0.085, 5., 4.], 2., 0x8af7ff);
                    m.body([x, 19. * dir, 13.], [4., 10., 3.], 2., PAPER);
                }
            }
        }
        Wind | Sun => {
            for i in [0., 1., 2.] {
                let x = -w * 0.28 + 14. * i;
                m.body(
                    [x, -8. + i * 3., 16.],
                    [16., 8., 3.],
                    3.,
                    if weather == Wind { 0xfca924 } else { 0x719739 },
                );
            }
        }
        Rain | Storm => {
            m.body([-w * 0.17, -11., 15.], [w * 0.19, 3., 2.], 1., 0x92dbef);
            m.body([w * 0.23, 3., 15.], [w * 0.11, 2., 2.], 1., PAPER);
        }
    }
    if obj.croc {
        // Bark down the spine hides the back. The eyes mark the start of
        // the bite zone, which is always the leading 55 units.
        let x = w * 0.5;
        let near = (p.y - g.pos.y).abs() < 84. && (g.pos.x - p.x - dir * (x - 25.)).abs() < 98.;
        let snap = if near {
            let snap_time = if g.effect == Some(Effect::Splash) {
                g.time
            } else {
                g.clock
            };
            0.6 + 0.4 * (snap_time * 13.).cos()
        } else {
            (g.clock * 2.7).cos().max(0.).powi(6)
        };
        // Little feet only break the surface when the frog approaches.
        if near {
            for d in [-1., 1.] {
                for foot in [-w * 0.28, w * 0.14] {
                    let reach = (g.clock * 5. + foot).sin() * 3.;
                    m.body([foot + reach, d * 20., 9.], [17., 12., 8.], 4., 0x66872a);
                }
            }
        }
        for j in -2..=1 {
            m.body([w * j as f32 * 0.12, 0., 16.], [15., 11., 7.], 4., 0x567533);
        }
        m.body([x - 27., 0., 19.], [55., 40., 9.], 8., 0x526a34);
        m.body([x - 18., 0., 24.], [35., 4. + 9. * snap, 4.], 2., 0x531d32);
        for d in [-1., 1.] {
            m.body(
                [x - 19., d * (8. + 4. * snap), 26.],
                [37., 12., 7.],
                4.,
                0x86a242,
            );
            for j in 0..3 {
                m.body(
                    [x - 6. - j as f32 * 11., d * (3. + 3. * snap), 30.],
                    [4., 5., 3.],
                    1.,
                    PAPER,
                );
            }
            m.body([x - 44., d * 11., 25.], [18., 17., 8.], 5., 0x748f37);
            m.drum([x - 44., d * 11., 30.], 6., 3., Vec3::Z, 0xffde37);
            m.body([x - 43., d * 11., 33.], [3., 10., 3.], 1., INK);
        }
    }
}

fn vehicle(s: &mut Scene, p: Vec2, w: f32, dir: f32, paint: u32, weather: Option<Weather>, t: f32) {
    let mut m = Model {
        scene: s,
        origin: p.extend(125.),
        matrix: Mat3::from_rotation_x(0.27)
            * Mat3::from_rotation_z(if dir < 0. { TAU / 2. } else { 0. }),
    };
    let half = w / 2.;
    let glass = 0x162d4f;
    m.body([0., 3., -9.], [w + 3., 44., 6.], 8., INK);
    m.body([0., 0., 0.], [w, 41., 16.], 8., paint);
    match weather {
        None => {
            m.body([0., 0., 8.], [w - 6., 32., 7.], 6., 0xffe3ae);
            for i in 0..7 {
                m.body([i as f32 * 20. - 60., 0., 12.], [13., 29., 5.], 3., glass);
            }
            m.body([0., 0., 15.], [w - 16., 17., 6.], 3., paint);
        }
        Some(Sun) => {
            // Open cabin, cream bucket seats, windscreen and racing stripes.
            m.body([-5., 0., 9.], [w * 0.52, 34., 5.], 6., INK);
            for d in [-1., 1.] {
                m.body([-11., d * 8., 13.], [18., 14., 5.], 4., 0xffd488);
                m.body([-18., d * 8., 16.], [6., 12., 4.], 2., PAPER);
                m.body([half - 10., d * 4., 9.], [18., 4., 3.], 1., PAPER);
            }
            m.drum([0., -8., 17.], 6., 4., Vec3::Z, 0x423553);
            m.body([w * 0.17, 0., 14.], [10., 33., 7.], 3., 0x7eddff);
        }
        Some(Snow) => {
            let bed = w * 0.44;
            m.body([-half + bed * 0.5 + 5., 0., 9.], [bed, 34., 5.], 3., INK);
            for i in -2..=2 {
                m.body(
                    [-half + bed * 0.5 + 4., i as f32 * 6., 12.],
                    [bed - 5., 3., 2.],
                    1.,
                    0x566279,
                );
            }
            m.body([-half + 12., -5., 15.], [17., 22., 9.], 4., PAPER);
            m.body([14., 0., 12.], [39., 36., 10.], 5., glass);
            m.body([10., 0., 19.], [21., 35., 9.], 4., paint);
            m.body([8., -10., 24.], [17., 14., 5.], 3., PAPER);
        }
        Some(wth) => {
            let truck = w > 112.;
            let cab = if truck { half - 25. } else { -3. };
            if truck {
                m.body([-21., 0., 12.], [w - 48., 40., 15.], 4., 0xd1eaf2);
                for i in 0..5 {
                    m.body(
                        [-half + 12. + (w - 65.) * 0.25 * i as f32, 0., 20.],
                        [3., 33., 2.],
                        1.,
                        0x8fb5c7,
                    );
                }
            }
            m.body(
                [cab, 0., 9.],
                [if truck { 34. } else { 56. }, 35., 9.],
                7.,
                glass,
            );
            m.body(
                [cab - 2., 0., 15.],
                [if truck { 17. } else { 31. }, 31., 7.],
                5.,
                paint,
            );
            match wth {
                Wind | Cold => {
                    for d in [-1., 1.] {
                        m.body([d * 16., 0., 21.], [5., 36., 5.], 2., INK);
                    }
                    if wth == Wind {
                        m.body([-4., 0., 25.], [44., 23., 11.], 4., 0x9b572b);
                        for x in [-16., 8.] {
                            m.body([x, 0., 31.], [4., 23., 2.], 1., GOLD);
                        }
                    } else {
                        for d in [-1., 1.] {
                            m.body([-4., d * 6., 25.], [w * 0.84, 7., 6.], 3., 0xabe8ff);
                        }
                    }
                }
                Storm => {
                    m.body([cab, 0., 22.], [10., 29., 6.], 2., INK);
                    let side = if (t * 4.).sin() > 0. { 1. } else { -1. };
                    m.body([cab, 9. * side, 26.], [8., 11., 5.], 2., GOLD);
                }
                Ice => {
                    for d in [-1., 1.] {
                        m.body([0., d * 5., 21.], [w * 0.75, 4., 2.], 1., PAPER);
                    }
                }
                _ => {}
            }
        }
    }
    for d in [-1., 1.] {
        if weather.is_some() {
            for side in [-1., 1.] {
                let tyre = if weather == Some(Snow) { 22. } else { 16. };
                m.body(
                    [d * half * 0.63, side * 19., -3.],
                    [tyre, 9., 7.],
                    2.,
                    0x11182e,
                );
            }
        }
        m.body([half - 4., d * 12., 9.], [6., 9., 5.], 2., 0xffef9a);
        m.body([-half + 4., d * 12., 9.], [5., 8., 5.], 2., 0xff375a);
    }
    if !matches!(weather, Some(Sun | Wind)) {
        for d in [-1., 1.] {
            let a = p + vec2(dir * half, d * 12.);
            s.triangle(
                [
                    a.extend(88.),
                    (a + vec2(dir * 52., -10.)).extend(88.),
                    (a + vec2(dir * 52., 10.)).extend(88.),
                ],
                color(0xffec90, 0.15),
            );
        }
    }
}
