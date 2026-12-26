//! Draw from the same routes, gate segments and rotating arms used by collisions.
use super::*;
use game::toys::{self, ARM_CENTER};

fn jewel(s: &mut Scene, p: Vec2, r: f32, col: u32) {
    let dirs = [vec2(0., -1.3), Vec2::X, vec2(0., 1.3), -Vec2::X];
    for i in 0..4 {
        let a = p + dirs[i] * r;
        let b = p + dirs[(i + 1) % 4] * r;
        s.relief_triangle(
            [p.extend(36.), a.extend(12.), b.extend(12.)],
            [
                tint(col, 1., 0.4),
                tint(col, [0.9, 0.35, 0.5, 1.][i], 0.),
                tint(col, 0.78, 0.08),
            ],
            [18., 6., 6.],
        );
    }
    s.light(p - Vec2::splat(3.), 9., 38., PAPER, 0.7);
}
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
fn route(s: &mut Scene, g: &Game, i: usize, path: toys::Route) {
    let t = &TABLES[g.id];
    let a = t.neon;
    let b = t.gold;
    let start = ORIGIN + path.start;
    let end = ORIGIN + path.end;
    if g.id == 7 {
        // A captive plasma core with two banks of electrodes.
        for sign in [-1., 1.] {
            let p = start + Vec2::X * sign * 56.;
            solid(s, p - Vec2::Y * 25., p + Vec2::Y * 25., 7., 10., 0x6682a8);
            for j in -3..=3 {
                let q = p + Vec2::Y * j as f32 * 7.;
                solid(s, q - Vec2::X * 11., q + Vec2::X * 11., 2.4, 14., a);
            }
            let mut prev = p;
            for j in 1..7 {
                let q = p + vec2(
                    -sign * j as f32 * 8.,
                    (g.time * 31. + j as f32 * 16.).sin() * 10.,
                );
                s.beam(prev, q, 2., 32., PAPER);
                prev = q;
            }
            s.light(p, 35., 31., a, 0.7);
        }
        socket(s, start, a, b);
        s.light(start, 46., 36., b, 0.62 + 0.33 * (g.time * 6.).sin());
        return;
    }
    for k in 0..27 {
        let u = k as f32 / 27.;
        let p = ORIGIN + path.point(u);
        let q = ORIGIN + path.point(u + 1. / 27.);
        if g.id == 0 {
            let n = (q - p).normalize_or_zero().perp();
            let h = 4. + 16. * (PI * u).sin();
            for d in [-1., 1.] {
                let offset = d * n * 14.;
                solid(
                    s,
                    p + offset,
                    q + offset,
                    2.8,
                    h,
                    if k % 4 < 2 { PAPER } else { a },
                );
            }
            if k % 3 == 0 {
                solid(s, p - n * 14., p + n * 14., 1.4, h - 1., 0x7892ad);
            }
        } else if k % 2 == 0 {
            cap(s, p, 2.5, 2., a);
        }
    }
    if g.id == 1 {
        for j in 0..9 {
            let u = Vec2::from_angle(PI + j as f32 * PI / 8.);
            solid(
                s,
                start + u * 18.,
                start + u * 32.,
                5.,
                9.,
                if j % 2 == 0 { a } else { b },
            );
        }
    }
    if g.id != 6 {
        socket(s, start, a, b);
    }
    cap(s, end, 15., 4., DARK);
    arch(s, end, 17., b);
    let lit = g.id == 1 && g.toys.mask & (1 << i) != 0;
    if lit {
        star(s, start, 10., PAPER, 16.);
    }
    s.light(start, 46., 35., if lit { PAPER } else { a }, 0.28);
}
fn doors(s: &mut Scene, g: &Game) {
    let t = &TABLES[g.id];
    let a = t.neon;
    let b = t.gold;
    if g.id == 2 || g.id == 6 {
        let c = ORIGIN
            + if g.id == 2 {
                toys::VAULT
            } else {
                toys::routes(6)[0].start
            };
        socket(s, c, a, b);
        for sign in [-1., 1.] {
            let post = c + vec2(53. * sign, -19.);
            cap(s, post, 14., 21., a);
            cap(s, post, 9., 24., b);
            if g.id == 6 {
                for j in [-1., 0., 1.] {
                    cap(s, post + vec2(j * 10., -11.), 4., 25., PAPER);
                }
            } else {
                star(s, post, 8., DARK, 25.);
            }
        }
        if g.toys.mask == 3 {
            s.light(c, 58., 48., b, 0.84);
        }
    }
    for (i, r) in toys::gates(g.id, g.toys.opening).into_iter().enumerate() {
        let p = ORIGIN + r.a;
        let q = ORIGIN + r.b;
        if !g.toys.visible_gate(g.id, i) {
            solid(s, p, q, 3., 2., DARK);
            continue;
        }
        let ice = g.id == 4;
        let col = if ice {
            a
        } else if i >= 3 {
            b
        } else {
            t.ink
        };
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
        let down = g.toys.power > 0. || g.toys.stars & (1 << i) != 0;
        let col = if toys::fire_table(g.id) { 0xff7637 } else { b };
        if down {
            ring(s, p, Vec2::splat(11.), 2., color(col, 0.6));
        } else {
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
    for (i, &r) in toys::routes(g.id).iter().enumerate() {
        route(s, g, i, r);
    }
    doors(s, g);
    if g.id == 6 || g.id == 8 {
        for (i, key) in toys::keys(g.id, g.time)
            .into_iter()
            .take(if g.id == 6 { 2 } else { 3 })
            .enumerate()
        {
            let p = ORIGIN + key;
            if g.toys.mask & (1 << i) != 0 {
                ring(s, p, Vec2::splat(9.), 3., color(b, 0.6));
                continue;
            }
            s.light(p, 38., 3., a, 0.69);
            if g.id == 8 {
                jewel(s, p, 15., [0xff5281, b, 0x6ea6ff][i]);
            } else {
                let h = p - vec2(5., 6.);
                cap(s, h, 9., 11., b);
                cap(s, h, 4., 12., DARK);
                solid(s, p, p + vec2(12., 12.), 3., 13., b);
                solid(s, p + vec2(6., 12.), p + vec2(12., 6.), 2., 14., b);
            }
        }
    }
    if g.id == 9 || g.id == 5 {
        let r = if g.id == 5 { 86. } else { 78. };
        ring(s, center, Vec2::splat(r), 3., color(b, 0.65));
        if g.id == 9 {
            for j in 0..60 {
                let d = Vec2::from_angle(j as f32 * TAU / 60.);
                solid(
                    s,
                    center + d * 77.,
                    center + d * if j % 5 == 0 { 65. } else { 73. },
                    if j % 5 == 0 { 2. } else { 1. },
                    3.,
                    b,
                );
            }
        }
    }
    for i in 0..g.toys.rotors(g.id) {
        let r = g.toys.rotor(g.id, i);
        let p = ORIGIN + r.a;
        let q = ORIGIN + r.b;
        let col = if i % 2 == 0 { a } else { b };
        solid(s, p, q, r.radius + 1., 13., DARK);
        solid(s, p, q, r.radius - 1., 17., col);
        if g.id == 3 {
            let d = (q - p).normalize();
            let n = d.perp();
            for side in [-1., 1.] {
                solid(s, p + d * 11., q - d * 16. + side * n * 7., 3., 18., b);
            }
        }
        cap(s, q, r.radius * 0.65, 19., PAPER);
        s.light(q, 36., 44., col, 0.47 + g.toys.pulse);
    }
    if g.id == 3 || g.id == 9 {
        cap(s, center, 12., 20., b);
        cap(s, center, 8., 21., DARK);
        cap(s, center, 4., 22., a);
    }
    if g.toys.shield > 0. {
        let p = ORIGIN + vec2(200., 707.);
        s.beam(p - Vec2::X * 54., p + Vec2::X * 54., 8., 43., a);
        s.beam(p - Vec2::X * 54., p + Vec2::X * 54., 3., 44., PAPER);
        s.light(p, 64., 45., a, 0.61);
    }
    // A chase of inserts in the gap between the lower slings.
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
                solid(s, p + shift, end + shift, 3., 14., steel);
                cap(s, p + shift, 4., 16., t.neon);
            }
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
