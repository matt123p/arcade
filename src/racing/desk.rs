//! The tabletop is painted once per race. The same sampled spline drives the physics.
use super::hazards::Kind;
use super::{
    TRACKS,
    race::{PAD_RADIUS, Power, RACERS, SCALE, Track, WIDTH},
};
use crate::render::Scene;
use crate::{
    canvas::*,
    launcher::{INK, PAPER, checker},
};
use glam::vec2;
use tiny_skia::Pixmap;

// Reserve two strips for full-resolution markings shared by all cameras.
pub const BOARD_HEIGHT: f32 = 568.;
mod spills;
const SPRITE_Y: f32 = 760.;
fn icon_x(kind: Kind) -> f32 {
    match kind {
        Kind::Hole => 176.,
        Kind::Bumper => 292.,
        Kind::Boost => 408.,
        Kind::Area(_) => unreachable!(),
    }
}

pub fn markings(scene: &mut Scene, track: &Track) {
    for prop in &track.props {
        prop.draw(scene, SPRITE_Y);
    }
    for item in &track.hazards {
        if let Kind::Area(area) = item.kind {
            spills::draw(scene, track.location, area, item.pos, item.dir);
            continue;
        }
        scene.circuit_sprite(
            item.pos,
            item.dir,
            vec2(icon_x(item.kind), SPRITE_Y),
            vec2(108., 72.),
        );
    }
    for pad in &track.pads {
        scene.circuit_sprite(
            pad.center,
            pad.dir,
            vec2(496. + pad.power as u8 as f32 * 52., SPRITE_Y),
            vec2(48., 48.),
        );
    }
    let count = (track.length / 48.) as usize;
    for i in 0..count {
        let s = i as f32 * track.length / count as f32;
        let (p, dir) = track.sample(s);
        let (end, exit) = track.sample(s + 24.);
        crate::model::streak(
            scene,
            p,
            end,
            2.5,
            -660.,
            crate::model::color(0xf6f3df, 0.48),
        );
        for sign in [-1., 1.] {
            let a = p + dir.perp() * sign * WIDTH;
            let b = end + exit.perp() * sign * WIDTH;
            crate::model::streak(scene, a, b, 10., -660., crate::model::color(0xf45145, 1.));
            if i % 3 == 1
                && track.pads.iter().all(|pad| (pad.s - s).abs() > 35.)
                && track.hazards.iter().all(|h| {
                    h.pos.distance_squared(p + dir.perp() * sign * 50.)
                        > if matches!(h.kind, Kind::Area(_)) {
                            68. * 68.
                        } else {
                            42. * 42.
                        }
                })
            {
                scene.circuit_sprite(
                    p + dir.perp() * sign * 50.,
                    dir,
                    vec2(720., SPRITE_Y),
                    vec2(38., 32.),
                );
            }
        }
    }
}

pub fn draw(track: &Track, course: usize, f: &Fonts) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    let base = c.t;
    c.t = base.pre_scale(1., BOARD_HEIGHT / 800.);
    let info = &TRACKS[course];
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        0.,
        800.,
        &[(0., info.palette[0]), (1., info.palette[1])],
    );
    super::scenery::draw(&mut c, info.location, f);
    let t = c.t.pre_scale(1. / SCALE, 1. / SCALE);
    let curve = path(
        &track.path.iter().map(|p| (p.x, p.y)).collect::<Vec<_>>(),
        true,
    );
    c.t = t.pre_translate(4., 8.);
    c.stroke(&curve, WIDTH * 2. + 20., 0x24192f, 94);
    c.t = t;
    for (extra, col) in [
        (18., 0x252a3a),
        (12., 0xfff3cb),
        (-10., 0x232a3c),
        (-16., 0x424b61),
        (-28., 0x394358),
    ] {
        c.stroke(&curve, WIDTH * 2. + extra, col, 255);
    }
    for &ramp in &track.ramps {
        let (v, dir) = track.sample(ramp);
        c.t = t
            .pre_translate(v.x, v.y)
            .pre_rotate(dir.to_angle().to_degrees());
        c.fill(&rounded(-44., -55., 51., 110., 5.), INK, 255);
        c.gradient(
            &rounded(-43., -52., 44., 104., 3.),
            -52.,
            52.,
            &[(0., 0xe8601a), (0.5, 0xffaa35), (1., 0xe8601a)],
        );
        for y in [-32., 0., 32.] {
            for x in [-36., -20.] {
                c.line(&[(x, y - 11.), (x + 10., y), (x, y + 11.)], 4., PAPER, 255);
            }
        }
        c.line(&[(0., -51.), (0., 51.)], 4., 0xffeb82, 255);
    }
    c.t = t;
    let start = track.path[0];
    c.fill(
        &rounded(start.x - 10., start.y - 70., 20., 140., 0.),
        INK,
        255,
    );
    checker(&mut c, start.x - 10., start.y - 70., 2, 14, 10., PAPER);
    for i in 0..RACERS {
        let (p, d) = track.sample(-34. - (i / 2) as f32 * 62.);
        let p = p + d.perp() * if i % 2 == 0 { -23. } else { 23. };
        c.t = t
            .pre_translate(p.x, p.y)
            .pre_rotate(d.to_angle().to_degrees());
        c.line(
            &[(-12., -18.), (20., -18.), (20., 18.), (-12., 18.)],
            2.,
            PAPER,
            127,
        );
    }
    let offset = (BOARD_HEIGHT * 2.) as usize * c.img.width() as usize * 4;
    c.img.data_mut()[offset..].fill(0);
    for kind in [Kind::Hole, Kind::Bumper, Kind::Boost] {
        c.t = base.pre_translate(icon_x(kind), SPRITE_Y);
        hazard(&mut c, track.location, kind);
    }
    c.t = base;
    spills::paint(&mut c, track.location);
    for power in Power::ALL {
        badge(&mut c, 496. + power as u8 as f32 * 52., SPRITE_Y, power, 0.);
    }
    super::scenery::props::paint(&mut c, f, track.location, SPRITE_Y);
    c.t = base.pre_translate(720., SPRITE_Y);
    c.line(&[(-8., -8.), (4., 0.), (-8., 8.)], 5., PAPER, 234);
    c.img
}

pub fn badge(c: &mut Canvas, x: f32, y: f32, power: Power, angle: f32) {
    let t = c.t;
    c.t = t.pre_translate(x, y);
    c.dot(0., 1., PAD_RADIUS + 3., INK, 224);
    c.dot(0., 0., PAD_RADIUS, power.color(), 255);
    match power {
        Power::Turbo => {
            c.t = c.t.pre_rotate(angle);
            for x in [-7., 1.] {
                c.line(&[(x, -7.), (x + 6., 0.), (x, 7.)], 3., INK, 255);
            }
        }
        Power::Shield => {
            c.poly(
                &[
                    (-9., -6.),
                    (0., -10.),
                    (9., -6.),
                    (7., 4.),
                    (0., 10.),
                    (-7., 4.),
                ],
                INK,
            );
            c.line(&[(0., -5.), (0., 4.)], 2., power.color(), 255);
        }
        Power::Ram => {
            c.poly(
                &[
                    (-9., -8.),
                    (9., -8.),
                    (9., 0.),
                    (2., 0.),
                    (2., 10.),
                    (-2., 10.),
                    (-2., 0.),
                    (-9., 0.),
                ],
                INK,
            );
        }
        Power::Grip => {
            for y in [-7., 0., 7.] {
                c.line(&[(-7., y - 1.), (0., y + 2.), (7., y - 1.)], 3., INK, 255);
            }
        }
    }
    c.t = t;
}

fn hazard(c: &mut Canvas, location: super::tracks::Location, kind: super::hazards::Kind) {
    use super::{hazards::Kind::*, tracks::Location::*};
    match kind {
        Area(_) => unreachable!(),
        Hole => {
            c.dot(0., 0., 26., INK, 255);
            for j in 0..10 {
                let a = glam::Vec2::from_angle(j as f32 * std::f32::consts::TAU / 10.);
                let b = a.rotate(glam::Vec2::from_angle(0.31));
                c.line(
                    &[(a.x * 23., a.y * 23.), (b.x * 23., b.y * 23.)],
                    4.,
                    0xffb731,
                    255,
                );
            }
            c.dot(0., 0., 20., 0x656379, 255);
            c.dot(1., 3., 17., 0x020519, 255);
        }
        Boost => {
            c.fill(&rounded(-30., -22., 60., 44., 7.), INK, 255);
            for x in [-23., -6., 11.] {
                c.line(&[(x, -14.), (x + 12., 0.), (x, 14.)], 7., 0x62ff9b, 255);
            }
        }
        Bumper => {
            c.dot(2., 4., 23., INK, 230);
            c.dot(0., 0., 22., 0xffd86b, 255);
            match location {
                Desktop => {
                    // Pushpin
                    c.dot(0., 0., 19., 0xbd252c, 255);
                    c.dot(-2., -3., 13., 0xff4e49, 255);
                    c.dot(-6., -8., 4., PAPER, 255);
                }
                Dining => {
                    c.dot(0., 0., 18., 0xfe86bb, 255);
                    c.dot(0., 0., 7., 0x7f3919, 255);
                    for (x, y) in [(-12., 3.), (-5., -12.), (11., -3.), (4., 12.)] {
                        c.line(&[(x - 2., y - 1.), (x + 2., y + 1.)], 3., PAPER, 255);
                    }
                }
                Bedroom => {
                    c.fill(&rounded(-17., -17., 34., 34., 4.), 0xff323a, 255);
                    for x in [-8., 8.] {
                        for y in [-8., 8.] {
                            c.dot(x, y, 6., 0x9f1c2a, 255);
                            c.dot(x, y - 2., 5., 0xff9879, 255);
                        }
                    }
                }
                Snooker => {
                    c.dot(0., 0., 19., 0xcc1835, 255);
                    c.dot(-3., -3., 14., 0xff3451, 255);
                    c.dot(-8., -8., 5., PAPER, 255);
                }
                Vinyl | Backseat => {
                    c.dot(0., 0., 19., 0x151d32, 255);
                    if location == Vinyl {
                        c.dot(0., 0., 10., 0xff489c, 255);
                        c.dot(0., 0., 3., PAPER, 255);
                    } else {
                        c.dot(0., 0., 13., 0x9aa5c4, 255);
                        for j in 0..5 {
                            let v = glam::Vec2::from_angle(j as f32 * 1.257) * 8.;
                            c.dot(v.x, v.y, 3., INK, 255);
                        }
                    }
                }
                Beach | Candy => {
                    c.dot(0., 0., 19., PAPER, 255);
                    for j in 0..6 {
                        let a = glam::Vec2::from_angle(j as f32 * 1.047) * 18.;
                        let b = a.rotate(glam::Vec2::from_angle(0.59));
                        c.poly(
                            &[(0., 0.), (a.x, a.y), (b.x, b.y)],
                            if location == Candy {
                                0xef3154
                            } else {
                                [0xff624e, 0x3696f7, 0xffb724][j % 3]
                            },
                        );
                    }
                    c.dot(0., 0., 5., PAPER, 255);
                }
                Blackboard => {
                    c.dot(0., 0., 19., 0x124436, 255);
                    for sign in [-1., 1.] {
                        c.line(&[(-10., sign * 10.), (10., -sign * 10.)], 5., PAPER, 255);
                    }
                }
                Space => {
                    c.dot(0., 0., 19., 0x874ac2, 255);
                    c.dot(-3., -4., 14., 0xbe82ff, 255);
                    c.line(&[(-24., 10.), (-4., 6.), (24., -9.)], 5., 0xffc77b, 255);
                }
            }
        }
    }
}
