//! Draw from the same gate segments and rotating arms used by collisions.
use super::*;
use game::toys::{self, ARM_CENTER};

fn star(s: &mut Scene, p: Vec2, r: f32, c: u32, h: f32) {
    for j in 0..5 {
        let d = Vec2::from_angle(j as f32 * TAU / 5. - PI * 0.5);
        solid(s, p, p + d * r, 2., h, c);
    }
}
fn arch(s: &mut Scene, p: Vec2, r: f32, col: u32) {
    for j in 0..10 {
        let at = |i: usize| p + Vec2::from_angle(PI + i as f32 * PI / 10.) * r;
        solid(s, at(j), at(j + 1), 3.4, 16., col);
    }
}
fn socket(s: &mut Scene, p: Vec2, a: u32, b: u32) {
    cap(s, p, 24., 6., a);
    cap(s, p, 20., 7., DARK);
    ring(s, p, Vec2::splat(13.), 17., color(b, 0.7));
    for sign in [-1., 1.] {
        solid(s, p + vec2(8. * sign, 3.), p - Vec2::Y * 5., 2., 10., b);
    }
}
fn doors(s: &mut Scene, g: &Game) {
    let t = &TABLES[g.id];
    let a = t.neon;
    let b = t.gold;
    if g.special() == Special::Vault {
        let c = ORIGIN + toys::VAULT;
        socket(s, c, a, b);
        for sign in [-1., 1.] {
            let post = c + vec2(53. * sign, -19.);
            cap(s, post, 14., 21., a);
            cap(s, post, 9., 24., b);
            star(s, post, 8., DARK, 25.);
        }
        if g.toys.mask == 3 {
            s.light(c, 58., 48., b, 0.84);
        }
    }
    for (i, r) in toys::gates(g.special()).into_iter().enumerate() {
        let p = ORIGIN + r.a;
        let q = ORIGIN + r.b;
        if !g.toys.visible_gate(g.special(), i) {
            solid(s, p, q, 3., 2., DARK);
            continue;
        }
        let ice = g.special() == Special::Ice;
        let col = if ice {
            a
        } else if i >= 3 {
            b
        } else {
            t.ink
        };
        shadow(s, p, q, r.radius + 1., 19.);
        solid(s, p, q, r.radius + 1., 16., DARK);
        solid(s, p, q, r.radius - 1., 19., col);
        solid(s, p - Vec2::Y * 3., q - Vec2::Y * 3., 1.2, 20., PAPER);
        if ice {
            let m = p.lerp(q, 0.5);
            solid(s, m - vec2(5., 7.), m + vec2(2., 3.), 1.4, 21., 0x207cbb);
            solid(s, m + vec2(2., 3.), m + vec2(8., -2.), 1.3, 22., 0x207cbb);
        } else if i >= 3 {
            cap(s, q, 3., 21., DARK);
        }
    }
}
pub(super) fn machines(s: &mut Scene, g: &Game) {
    let t = &TABLES[g.id];
    let a = t.neon;
    let b = t.gold;
    let center = ORIGIN + ARM_CENTER;
    for (i, loc) in toys::posts(g.id).into_iter().enumerate() {
        let p = ORIGIN + loc;
        let down = g.toys.post_cooldown > 0. || g.toys.stars & (1 << i) != 0;
        let col = b;
        if down {
            ring(s, p, Vec2::splat(11.), 2., color(col, 0.6));
        } else {
            shadow(s, p, p, 12., 15.);
            cap(s, p, 13., 10., col);
            cap(s, p, 11., 13., DARK);
            star(s, p, 7., PAPER, 16.);
            s.light(p, 34., 33., col, 0.32 + 0.22 * (g.time * 6.).sin());
        }
    }
    if let Some(p) = g.toys.shatter
        && g.toys.pulse > 0.
    {
        for i in 0..10 {
            let dir = Vec2::from_angle(i as f32 * TAU / 10.);
            let q = ORIGIN + p + dir * (55. - g.toys.pulse * 104.);
            s.beam(
                q,
                q + dir * g.toys.pulse * 23.,
                3.,
                49.,
                if i % 2 == 0 { a } else { PAPER },
            );
        }
    }
    doors(s, g);
    if g.special() == Special::Flower {
        for (i, r) in toys::petals(g.time).into_iter().enumerate() {
            let p = ORIGIN + r.a;
            let q = ORIGIN + r.b;
            let col = if i % 2 == 0 { a } else { b };
            shadow(s, p, q, r.radius + 1., 17.);
            solid(s, p, q, r.radius + 1., 13., DARK);
            solid(s, p, q, r.radius - 1., 17., col);
            let d = (q - p).normalize();
            let n = d.perp();
            for side in [-1., 1.] {
                solid(s, p + d * 11., q - d * 16. + side * n * 7., 3., 18., b);
            }
            cap(s, q, r.radius * 0.65, 19., PAPER);
            s.light(q, 36., 44., col, 0.47 + g.toys.pulse);
        }

        cap(s, center, 12., 20., b);
        cap(s, center, 8., 21., DARK);
        cap(s, center, 4., 22., a);
    }
    if g.special() != Special::Multiball {
        return;
    }
    // One lamp per live ball on Speedway.
    for i in 0..3 {
        let p = ORIGIN + vec2(166. + 34. * i as f32, 564.);
        let active = i < g.balls.len() && g.phase == Phase::Live;
        cap(s, p, 10., 3., DARK);
        cap(s, p, 6., 4., if active { b } else { t.ink });
        if active {
            s.light(p, 24., 11., b, 0.63);
        }
    }
}
// Open steel rails let a player follow a second ball underneath a ramp.
fn wirebar(s: &mut Scene, a: Vec2, b: Vec2, h: f32, k: f32, width: f32, col: u32) {
    let n = (b - a).normalize_or_zero().perp() * width;
    for (side, shade) in [(-1., 0.38), (1., 1.)] {
        let l = n * side;
        let points = [a, a + l, b + l, b];
        let heights = [h, h - 1., k - 1., k];
        for tri in [[0, 1, 2], [2, 3, 0]] {
            s.relief_triangle(
                tri.map(|i| points[i].extend(heights[i] * 2.)),
                tri.map(|i| {
                    tint(
                        col,
                        if i == 0 || i == 3 { 1. } else { shade },
                        if i == 0 || i == 3 { 0.33 } else { 0. },
                    )
                }),
                tri.map(|i| heights[i]),
            );
        }
    }
}
pub(super) fn shots(s: &mut Scene, g: &Game) {
    use game::shots::{SHOTS, Shot::*, spinner};
    let t = &TABLES[g.id];
    let m = &g.switches;
    let steel = 0xb0c7dc;
    for side in [-1., 1.] {
        for j in 0..4 {
            let q = ORIGIN + vec2(200. + side * (25. + j as f32 * 14.), 604. - 20. * j as f32);
            if m.hurry > 0. || m.flash > 0. {
                let strength = 0.6 + 0.4 * (g.time * 12. - j as f32).cos();
                s.light(q, 25., 18., t.gold, strength);
                for dx in [-8., 8.] {
                    s.beam(q, q + vec2(dx, 7.), 3., 5., PAPER);
                }
            }
        }
    }
    let bank = g.target_bank();
    let d = (bank.b - bank.a).normalize();
    let n = d.perp();
    let inward = if n.dot(vec2(200., 400.) - bank.a) > 0. {
        n
    } else {
        -n
    };
    for j in 0..3 {
        let p = ORIGIN + bank.a.lerp(bank.b, (j as f32 + 0.5) / 3.) + inward * 6.;
        let w = d * (bank.a.distance(bank.b) / 7. - 2.).min(13.);
        let on = m.bank & (1 << j) != 0 || m.hurry > 0.;
        shadow(s, p - w, p + w, 5., 18.);
        solid(s, p - w, p + w, 5., 19., DARK);
        solid(s, p - w, p + w, 3., 21., if on { PAPER } else { t.gold });
        let q = p + inward * 12.;
        cap(s, q, 5., 2., DARK);
        cap(s, q, 3.5, 3., if on { t.gold } else { steel });
        if on {
            s.light(q, 21., 24., t.gold, 0.75);
        }
    }
    let sp = ORIGIN + spinner(g.id);
    let axis = Vec2::X * 19.;
    for p in [sp - axis, sp + axis] {
        cap(s, p, 4.5, 19., steel);
        cap(s, p, 2.3, 20., DARK);
    }
    let tilt = (m.turns * TAU).cos();
    wirebar(s, sp - axis, sp + axis, 22., 22., 2., steel);
    let edge = Vec2::X * 12.;
    wirebar(
        s,
        sp - edge,
        sp + edge,
        24.,
        24.,
        tilt.abs() * 10. + 1.,
        if tilt > 0. { t.gold } else { t.neon },
    );
    wirebar(s, sp - edge, sp + edge, 25., 25., 1.5, PAPER);
    let shot = SHOTS[g.id].1;
    let p = ORIGIN + shot.mouth();
    match shot {
        Ramp { .. } => {
            let sample = |i: usize| {
                let u = i as f32 / 48.;
                let (point, h) = shot.wire(u);
                let dir = (shot.wire((u + 0.005).min(1.)).0 - shot.wire((u - 0.005).max(0.)).0)
                    .normalize();
                (ORIGIN + point, dir.perp(), h)
            };
            for i in 0..48 {
                let (a, n, h) = sample(i);
                let (b, l, k) = sample(i + 1);
                for sign in [-1., 1.] {
                    let x = a + n * sign * 13.;
                    let y = b + l * sign * 13.;
                    crate::model::streak(
                        s,
                        x + vec2(0.27, 0.44) * h,
                        y + vec2(0.27, 0.44) * k,
                        5.,
                        -1.,
                        color(0x02031a, 0.48),
                    );
                    wirebar(s, x, y, h, k, 2.4, steel);
                    if i % 6 == 0 {
                        wirebar(s, x, y, h + 1., k + 1., 2.5, t.neon);
                        if m.hurry>0. || g.balls.iter().any(|ball|matches!(ball.transit,Some(toys::Transit::Wire(u)) if (u*48.-i as f32).abs()<5.)){
                            s.light(x,23.,105.,t.gold,0.8);
                        }
                    }
                }
                if i % 4 == 0 {
                    wirebar(s, a - n * 14., a + n * 14., h - 1., h - 1., 1.2, steel);
                }
            }
            for sign in [-1., 1.] {
                let x = p + Vec2::X * sign * 22.;
                solid(
                    s,
                    x + vec2(sign * 6., 10.),
                    x - vec2(sign * 9., 22.),
                    4.,
                    11.,
                    DARK,
                );
                solid(
                    s,
                    x + vec2(sign * 6., 10.),
                    x - vec2(sign * 9., 22.),
                    2.,
                    12.,
                    t.gold,
                );
                cap(s, x, 4., 14., PAPER);
            }
        }
        Captive(_) => {
            let end = p - Vec2::Y * 68.;
            solid(s, p, end, 14., 2., DARK);
            for sign in [-1., 1.] {
                let shift = Vec2::X * sign * 15.;
                shadow(s, p + shift, end + shift, 3., 14.);
                solid(s, p + shift, end + shift, 3., 14., steel);
                cap(s, p + shift, 4., 16., t.neon);
            }
            shadow(s, end - Vec2::X * 15., end + Vec2::X * 15., 4., 16.);
            solid(s, end - Vec2::X * 15., end + Vec2::X * 15., 4., 16., t.gold);
            let stop = p + Vec2::Y * 9.;
            solid(s, stop - Vec2::X * 9., stop + Vec2::X * 9., 2., 13., t.neon);
            chrome(s, p - Vec2::Y * m.distance, 2.);
            for y in [12., 41.] {
                let q = p - Vec2::Y * y;
                wirebar(
                    s,
                    q - Vec2::X * 16.,
                    q + Vec2::X * 16.,
                    32.,
                    32.,
                    1.5,
                    steel,
                );
            }
        }
        Cup(_) => {
            socket(s, p, steel, t.neon);
            arch(s, p, 23., t.gold);
            arch(s, p, 18., DARK);
        }
    }
    for i in 0..3 {
        let q = p + Vec2::Y * (29. + i as f32 * 12.);
        let lit = m.hurry > 0. && (g.time * 8.) as usize % 3 == 2 - i;
        for sign in [-1., 1.] {
            let r = q + vec2(sign * 8., 6.);
            solid(s, q, r, 4., 3., DARK);
            solid(s, q, r, 2.1, 4., if lit { PAPER } else { t.gold });
        }
        if lit || m.flash > 0. {
            s.light(q, 30., 71., t.gold, 0.85);
        }
    }
}
