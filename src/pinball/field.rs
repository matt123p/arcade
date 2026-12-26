use super::*;
use crate::{
    launcher::PAPER,
    model::{color, ring, tint},
};
use game::{LANES, PORTS, R, Special};
use std::f32::consts::{PI, TAU};
const ORIGIN: Vec2 = vec2(380., 17.);
const DARK: u32 = 0x10122c;
// Use the same capsule for collision, the raised part and its soft footprint.
// Shadow vertices stay at deck height, including in the stereo views.
fn outline(a: Vec2, b: Vec2, n: usize, mut edge: impl FnMut(Vec2, Vec2, Vec2, Vec2)) {
    let angle = (b - a).to_angle();
    let point = |i: usize| {
        let theta = angle - PI * 0.5 + (i - i / (n + 1)) as f32 * PI / n as f32;
        (if i > n { a } else { b }, Vec2::from_angle(theta))
    };
    let (mut p, mut u) = point(0);
    for i in 1..=2 * n + 2 {
        let (q, v) = point(i % (2 * n + 2));
        edge(p, u, q, v);
        (p, u) = (q, v);
    }
}
fn shadow(s: &mut Scene, a: Vec2, b: Vec2, r: f32, height: f32) {
    let offset = vec2(0.27, 0.44) * height;
    let core = color(0x02031a, 0.76);
    let clear = [0.; 4];
    let mid = ((a + b) * 0.5 + offset).extend(-1.);
    outline(
        a + offset,
        b + offset,
        if r > 12. { 14 } else { 6 },
        |p, u, q, v| {
            let x = (p + u * r).extend(-1.);
            let y = (q + v * r).extend(-1.);
            let blur = 2. + height * 0.21;
            let l = x + (u * blur).extend(0.);
            let m = y + (v * blur).extend(0.);
            s.triangle([mid, x, y], core);
            s.relief_triangle([x, y, m], [core, core, clear], [0.; 3]);
            s.relief_triangle([x, m, l], [core, clear, clear], [0.; 3]);
        },
    );
}
// Each vertex has a physical height in millimetres, shared by the top-down
// view and both perspective projections. A zero-length capsule is a cylinder.
fn solid(s: &mut Scene, a: Vec2, b: Vec2, r: f32, h: f32, rgb: u32) {
    let mid = (a + b) * 0.5;
    let n = if r > 10. { 16 } else { 7 };
    let rim = |dir: Vec2| {
        let light = dir.dot(vec2(-0.54, -0.84));
        tint(rgb, 0.78 + light * 0.25, light.max(0.).powi(3) * 0.39)
    };
    outline(a, b, n, |a, u, b, v| {
        let p = a + u * r;
        let q = b + v * r;
        let edge = (q - p).normalize_or_zero();
        let bright = 0.56 + 0.23 * (edge.x - edge.y);
        let side = tint(rgb, bright, 0.04);
        let foot = tint(rgb, 0.19, 0.);
        let z = h * 2.;
        s.relief_triangle(
            [p.extend(0.), q.extend(0.), q.extend(z)],
            [foot, foot, side],
            [0., 0., h],
        );
        s.relief_triangle(
            [p.extend(0.), p.extend(z), q.extend(z)],
            [foot, side, side],
            [0., h, h],
        );
        s.relief_triangle(
            [mid, p, q].map(|v| v.extend(z)),
            [tint(rgb, 1., 0.08), rim(u), rim(v)],
            [h; 3],
        );
    });
}
fn cap(s: &mut Scene, p: Vec2, r: f32, h: f32, c: u32) {
    solid(s, p, p, r, h, c)
}
#[path = "hardware.rs"]
mod hardware;
fn chrome(s: &mut Scene, p: Vec2, lift: f32) {
    shadow(s, p, p, R, 10. + lift);
    let sample = |i: usize, j: usize| {
        let phi = PI * i as f32 / 12.;
        let u = Vec2::from_angle(TAU * j as f32 / 20.) * phi.sin();
        let h = lift + R * 1.4 * (1. + phi.cos());
        let highlight = (1. - u.distance(vec2(-0.35, -0.48)) * 2.).max(0.).powi(2);
        let rgb = if u.y < -0.06 {
            0xb8faff
        } else if u.y < 0.4 {
            0x172342
        } else {
            0x6693cf
        };
        let shine = highlight + 0.7 * u.length().powi(8);
        (
            (p + u * R).extend(90. + h),
            tint(rgb, 0.64 + phi.cos() * 0.4, shine),
            h,
        )
    };
    for i in 0..12 {
        for j in 0..20 {
            let a = sample(i, j);
            let b = sample(i, j + 1);
            let c = sample(i + 1, j);
            let d = sample(i + 1, j + 1);
            for tri in [[a, b, c], [b, c, d]] {
                s.relief_triangle(tri.map(|v| v.0), tri.map(|v| v.1), tri.map(|v| v.2));
            }
        }
    }
}
pub fn field(s: &mut Scene, g: &Game) {
    let t = &TABLES[g.id];
    let a = t.neon;
    let b = t.gold;
    let beat = g.time * 5.;
    for x in [393., 767.] {
        for i in 0..21 {
            let p = vec2(x, 151. + i as f32 * 24.);
            if game::outlanes(g.id) && p.y > ORIGIN.y + 485. {
                continue;
            }
            let glow = (0.5 + 0.5 * (beat - i as f32 * 0.6).cos()).powi(3);
            let col = if g.bonus > 0. || i % 2 == 0 { b } else { a };
            s.light(p, 16., 1., col, glow);
            cap(s, p, 2.8, 2., if glow > 0.75 { PAPER } else { col });
        }
    }
    for (i, loc) in LANES.iter().enumerate() {
        let p = ORIGIN + *loc;
        let on = g.bonus > 0. && g.lane == i;
        let col = if on { PAPER } else { t.gold };
        ring(
            s,
            p,
            Vec2::splat(16.),
            5.,
            color(col, if on { 1. } else { 0.43 }),
        );
        if on {
            for j in 0..5 {
                let d = Vec2::from_angle(TAU * j as f32 / 5. - PI * 0.5);
                s.beam(p, p + 12. * d, 5., 10., PAPER);
            }
            s.light(p, 46., 12., b, 0.8 + 0.2 * (beat * 2.).sin());
        } else {
            s.beam(p - Vec2::Y * 7., p + Vec2::Y * 7., 4., 9., DARK);
        }
    }
    if g.jackpot > 0. {
        for i in 0..36 {
            let dir = Vec2::from_angle(i as f32 * TAU / 36.);
            let p = ORIGIN
                + vec2(200., 433.)
                + dir * (65. + (1.3 - g.jackpot) * (90. + (i % 3) as f32 * 24.));
            if (390. ..768.).contains(&p.x) {
                s.beam(p, p + dir * 6., 3., 15., if i % 2 == 0 { a } else { b });
            }
        }
    }
    if g.special() == Special::Portals {
        for center in PORTS {
            let p = ORIGIN + center;
            s.light(p, 55., 1., a, 0.85);
            for i in 0..3 {
                let k = i as f32;
                ring(
                    s,
                    p,
                    Vec2::splat(26. - k * 6.),
                    4.,
                    color(if i == 1 { a } else { b }, 1.),
                );
                let q = p + Vec2::from_angle(beat + k * 2.1) * 26.;
                s.light(q, 12., 5., PAPER, 1.);
            }
        }
    }
    match g.special() {
        Special::Magnet => {
            // Each pair of chevrons points along the local force.
            let pulse = g.magnetic_pulse();
            for side in [-1., 1.] {
                for i in 0..3 {
                    let x = 200. + side * (51. + i as f32 * 23. + beat.cos() * 10.);
                    let p = ORIGIN + vec2(x, 371.);
                    for dy in [-7., 7.] {
                        s.beam(p, p + vec2(side * 9. * pulse, dy), 2., 6., b);
                    }
                    s.light(p, 19., 5., b, 0.65 * pulse.abs());
                }
            }
        }
        Special::Gravity if g.magic > 0. => {
            for i in 0..4 {
                let y = 482. - (i as f32 * 30. + (game::GRAVITY_DURATION - g.magic) * 186.) % 120.;
                let p = ORIGIN + vec2(200., y);
                for dx in [-10., 10.] {
                    s.beam(p, p + vec2(dx, 9.), 3., 6., b);
                }
                s.light(p, 22., 5., b, 0.75);
            }
        }
        Special::SlowMotion if g.magic > 0. => {
            // The twelve hour marks count down the remaining slow time.
            for i in 0..12 {
                if i as f32 * game::SLOW_DURATION < g.magic * 12. {
                    let d = Vec2::from_angle(i as f32 * TAU / 12. - PI * 0.5);
                    let p = ORIGIN + vec2(200., 346.) + d * 116.;
                    s.beam(p, p + d * 7., 3., 6., b);
                    s.light(p, 17., 5., b, 0.65);
                }
            }
        }
        _ => {}
    }
    hardware::machines(s, g);
    hardware::shots(s, g);
    for r in &g.rails {
        let p = ORIGIN + r.a;
        let q = ORIGIN + r.b;
        let col = if r.sling {
            if r.flash > 0. { PAPER } else { b }
        } else {
            a
        };
        shadow(s, p, q, r.radius + 1., 15.);
        solid(s, p, q, r.radius + 1., 13., DARK);
        solid(s, p, q, r.radius - 1., 15., col);
        let glint = vec2(-0.65, -1.1);
        solid(s, p + glint, q + glint, 1., 16., PAPER);
        if r.flash > 0. {
            s.light((p + q) * 0.5, 99., 36., col, r.flash * 4.);
        }
    }
    for (i, pop) in g.pops.iter().enumerate() {
        let p = ORIGIN + pop.p;
        shadow(s, p, p, 24., 26.);
        let lit = pop.lit;
        let col = if lit { b } else { a };
        let flash = (pop.flash * 4.).max(0.);
        s.light(p, 52., 4., col, 0.19 + flash * 0.6);
        cap(s, p, 25., 7., DARK);
        cap(s, p, 23., 19., col);
        cap(s, p, 19., 22., 0xb9c9df);
        cap(s, p, 17., 24., DARK);
        cap(s, p, 14., 27., if lit { b } else { t.ink });
        // A specular arc on the lip catches the same light as the ball.
        for j in 0..6 {
            let at = |i: usize| p + Vec2::from_angle(3.48 + i as f32 * 0.19) * 21.;
            solid(s, at(j), at(j + 1), 1.1, 20., PAPER);
        }
        if lit {
            for j in 0..4 {
                let q = Vec2::from_angle(PI * j as f32 * 0.25) * 10.;
                solid(s, p - q, p + q, 1.7, 28., PAPER);
            }
        } else {
            for j in 0..=i {
                let q = if i == 0 {
                    Vec2::ZERO
                } else {
                    Vec2::from_angle(TAU * j as f32 / (i + 1) as f32) * 8.
                };
                cap(s, p + q, 3., 28., col);
            }
        }
        if flash > 0. {
            s.light(p, 55., 63., PAPER, flash);
            for j in 0..12 {
                let dir = Vec2::from_angle(TAU * j as f32 / 12.);
                let v = p + dir * (69. - flash * 38.);
                s.beam(v, v + dir * flash * 12., 2., 60., col);
            }
        }
    }
    for bat in &g.bats {
        let r = bat.rail();
        let p = ORIGIN + r.a;
        let q = ORIGIN + r.b;
        shadow(s, p, q, 11., 19.);
        solid(s, p, q, 11.8, 14., DARK);
        solid(s, p, q, 10., 17., a);
        solid(s, p, q, 8., 19., PAPER);
        solid(s, p, q, 3., 20., if g.held[bat.side] { b } else { a });
        cap(s, p, 6., 21., DARK);
        cap(s, p, 3., 22., b);
    }
    // The gate swings shut behind a serve. Only draw the section
    // between the orbit wall and the lane divider.
    if g.balls.iter().any(|b| b.gate) && g.phase == Phase::Live {
        solid(
            s,
            ORIGIN + vec2(402., 44.),
            ORIGIN + vec2(402., 130.),
            3.,
            13.,
            0xaccbdf,
        );
    }
    let pull = g.pull.unwrap_or_default();
    let head = ORIGIN + vec2(421., 701.);
    solid(
        s,
        head,
        head + Vec2::Y * (40. + pull * 10.),
        3.,
        12.,
        0x95a0bc,
    );
    for i in 0..6 {
        let anchor = head + Vec2::Y * (4. + i as f32 * (6. + 1.5 * pull));
        solid(
            s,
            anchor - vec2(7., 2.),
            anchor + vec2(7., 2.),
            1.5,
            15.,
            PAPER,
        );
    }
    solid(s, head - Vec2::X * 8., head + Vec2::X * 8., 4., 17., a);
    cap(s, ORIGIN + vec2(421., 741. + pull * 10.), 11., 18., b);
    if pull > 0. {
        let p = ORIGIN + vec2(421., 668.);
        let q = p - Vec2::Y * (490. * pull);
        let mark = p - Vec2::Y * (490. * game::LAUNCH_MARK);
        let power = if pull >= game::LAUNCH_MARK {
            crate::launcher::MINT
        } else {
            b
        };
        s.beam(p, q, 6., 22., power);
        s.beam(
            mark - Vec2::X * 10.,
            mark + Vec2::X * 10.,
            3.,
            23.,
            crate::launcher::MINT,
        );
        s.light(q, 22., 23., power, 1.);
    }
    if matches!(g.phase, Phase::Ready | Phase::Live) {
        for ball in &g.balls {
            let p = ORIGIN + ball.p;
            let mut lift = 0.;
            if let Some(game::toys::Transit::Wire(u)) = ball.transit {
                lift = game::shots::SHOTS[g.id].1.wire(u).1;
            }
            let trail = [a, b, 0x9eff88][ball.slot];
            if g.phase == Phase::Live {
                for (i, &tail) in ball.trail.iter().enumerate().step_by(2) {
                    s.light(ORIGIN + tail, 13., 68., trail, 0.49 - i as f32 * 0.03);
                }
            }
            s.light(p, 22., 73., PAPER, 0.52);
            chrome(s, p, lift);
        }
    }
}
