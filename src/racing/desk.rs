//! The tabletop is painted once per race. The same sampled spline drives the physics.
use super::{
    TRACKS,
    race::{PAD_RADIUS, Power, Track, WIDTH},
};
use crate::{
    canvas::*,
    launcher::{INK, PAPER, checker},
};
use tiny_skia::Pixmap;

pub fn draw(track: &Track, course: usize, f: &Fonts) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    let info = &TRACKS[course];
    let palette = info.palette;
    let board = rounded(0., 0., 1200., 800., 0.);
    c.gradient(&board, 0., 800., &[(0., palette[0]), (1., palette[1])]);
    super::scenery::draw(&mut c, info.location, f);
    let curve = path(
        &track.path.iter().map(|v| (v.x, v.y)).collect::<Vec<_>>(),
        true,
    );
    let t = c.t;
    c.t = t.pre_translate(4., 8.);
    c.stroke(&curve, WIDTH * 2. + 20., 0x24192f, 94);
    c.t = t.pre_translate(0., 4.);
    c.stroke(&curve, WIDTH * 2. + 18., 0x141c30, 255);
    c.t = t;
    c.stroke(&curve, WIDTH * 2. + 18., 0x252a3a, 255);
    c.stroke(&curve, WIDTH * 2. + 12., 0xfff3cb, 255);
    let count = (track.length / 48.) as usize;
    for j in 0..count {
        let s = j as f32 * track.length / count as f32;
        let pts = [0., 8., 16., 24.].map(|d| track.sample(s + d).0);
        let a = track.sample(s).1.perp() * (WIDTH + 6.);
        let b = track.sample(s + 24.).1.perp() * (WIDTH + 6.);
        let mid = track.sample(s + 12.).1.perp() * (WIDTH + 6.);
        for side in [-1., 1.] {
            let p = [
                pts[0] + a * side,
                pts[1] + mid * side,
                pts[2] + mid * side,
                pts[3] + b * side,
                pts[3] + b * side * 0.74,
                pts[0] + a * side * 0.74,
            ];
            c.poly(&p.map(|v| (v.x, v.y)), 0xf45145);
        }
    }
    c.stroke(&curve, WIDTH * 2. - 8., 0x232a3c, 255);
    c.stroke(&curve, WIDTH * 2. - 16., 0x424b61, 255);
    c.stroke(&curve, WIDTH * 2. - 28., 0x394358, 255);
    for i in 0..count {
        let s = i as f32 * track.length / count as f32;
        let points = [s, s + 11., s + 22.].map(|d| {
            let v = track.sample(d).0;
            (v.x, v.y)
        });
        c.line(&points, 3., 0xf6f3df, 125);
        if i % 10 == 5 {
            let (v, dir) = track.sample(s);
            c.t = t
                .pre_translate(v.x, v.y)
                .pre_rotate(dir.to_angle().to_degrees());
            for y in [-47., 47.] {
                c.line(&[(-7., y - 6.), (4., y), (-7., y + 6.)], 4., PAPER, 150);
            }
            c.t = t;
        }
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
        c.t = t;
    }
    for pad in &track.pads {
        badge(
            &mut c,
            pad.center.x,
            pad.center.y,
            pad.power,
            pad.dir.to_angle().to_degrees(),
        );
    }
    let start = track.path[0];
    c.fill(
        &rounded(start.x - 10., start.y - 60., 20., 120., 0.),
        INK,
        255,
    );
    checker(&mut c, start.x - 10., start.y - 60., 2, 12, 10., PAPER);
    for i in 0..4 {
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
    c.t = t;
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
