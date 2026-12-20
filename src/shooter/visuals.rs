use super::{Button, Hud, game::*};
use crate::{
    canvas::*,
    model::{Model, color, streak, tint},
    render::Scene,
};
use glam::{Mat3, Vec2, vec2, vec3};
use std::f32::consts::TAU;
use tiny_skia::Pixmap;

const ICE: u32 = 0x6af6ff;
const PINK: u32 = 0xff77bb;
const GOLD: u32 = 0xffd569;
const WHITE: u32 = 0xf7f9ff;
const INK: u32 = 0x0a0d28;

fn planet(c: &mut Canvas, x: f32, y: f32, r: f32, bright: bool) {
    let t = c.t;
    c.t = t.pre_translate(x, y).pre_rotate(-21.).pre_scale(r, r);
    let (top, bottom, ring) = if bright {
        (0xffcc91, 0xed4b90, 0xf8a3f7)
    } else {
        (0x583c95, 0x201e53, 0x7556bb)
    };
    let arc = |start: usize| {
        (start..=start + 64)
            .map(|i| {
                let a = i as f32 * TAU / 128.;
                (1.77 * a.cos(), 0.24 * a.sin())
            })
            .collect::<Vec<_>>()
    };
    c.line(&arc(64), 0.105, ring, 185);
    c.gradient(
        &tiny_skia::PathBuilder::from_circle(0., 0., 1.).unwrap(),
        -1.,
        1.,
        &[(0., top), (1., bottom)],
    );
    for (y, w) in [(-0.45, 0.86), (-0.36, 0.9), (0.58, 0.76), (0.74, 0.63)] {
        c.line(&[(-w, y), (w, y)], 0.038, bottom, 130);
    }
    c.line(&arc(0), 0.1, ring, 230);
    c.t = t;
}
fn stars(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, count: usize) {
    let mut rng = fastrand::Rng::with_seed(767);
    for i in 0..count {
        let (u, v) = (x + w * rng.f32(), y + h * rng.f32());
        if i % 37 == 0 {
            c.star(u, v, 3. + rng.f32() * 3., 0xabafee);
        } else {
            c.dot(u, v, 0.5 + rng.f32() * 1.1, WHITE, rng.u8(48..186));
        }
    }
}
pub fn marquee(c: &mut Canvas, x: f32) {
    stars(c, x - 229., 170., 458., 345., 110);
    planet(c, x + 126., 252., 54., true);
    for j in 0..5 {
        let dx = j as f32 * 23.;
        c.line(
            &[(x - 221. + dx, 291. - dx), (x - 187. + dx, 266. - dx)],
            2.,
            ICE,
            146,
        );
    }
    for i in -6..=6 {
        c.line(
            &[(x + i as f32 * 38., 525.), (x + i as f32 * 9., 437.)],
            1.5,
            0xffbbf5,
            140,
        );
    }
    for y in [437., 445., 458., 479., 513.] {
        c.line(&[(x - 240., y), (x + 240., y)], 1.5, 0xffbbf5, 139);
    }
}
pub fn sky() -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        0.,
        800.,
        &[
            (0., 0x080c27),
            (0.49, 0x181844),
            (0.705, 0x47246a),
            (0.8, 0xbc437e),
            (1., INK),
        ],
    );
    stars(&mut c, 12., 82., 1176., 535., 428);
    planet(&mut c, 1062., 421., 92., false);
    let mut rng = fastrand::Rng::with_seed(41);
    for (y, color) in [(616., 0x44235f), (649., 0x1b1741)] {
        let mut hills = vec![(0., 672.)];
        for i in 0..=32 {
            let x = i as f32 * 37.5;
            let v = y - rng.f32() * (52. + (x - 600.).abs() * 0.14);
            hills.push((x, v));
        }
        hills.push((1200., 672.));
        c.poly(&hills, color);
        c.line(&hills, 1.6, 0xf97bce, 100);
    }
    c.gradient(
        &rounded(0., LIMIT, 1200., 800. - LIMIT, 0.),
        LIMIT,
        800.,
        &[(0., 0x3a2159), (0.55, 0x171534), (1., INK)],
    );
    for i in -24..=24 {
        let x = i as f32;
        c.line(
            &[(600. + x * 25., LIMIT), (600. + x * 99., 800.)],
            1.,
            0x8257d5,
            136,
        );
    }
    for y in [680., 690., 707., 732., 770.] {
        c.line(&[(0., y), (1200., y)], 1., 0xbd73f9, 95);
    }
    c.line(&[(0., LIMIT), (1200., LIMIT)], 2., PINK, 234);
    c.fill(&rounded(0., 754., 1200., 46., 0.), INK, 245);
    c.img
}

fn bot(scene: &mut Scene, p: Vec2, kind: usize, k: f32, t: f32) {
    let flap = (t * 4.8).sin();
    let mut m = Model {
        scene,
        origin: p.extend(120.),
        matrix: Mat3::from_rotation_z(0.075 * flap)
            * Mat3::from_rotation_y(0.24 * (t * 2.).sin())
            * Mat3::from_rotation_x(-0.18)
            * k,
    };
    let paint = COLORS[kind];
    m.body([0., 0., 0.], [35., 26., 16.], 10., paint);
    m.body([0., 1., 8.], [27., 15., 4.], 6., 0x151335);
    let blink = if t.rem_euclid(3.) < 0.105 { 1. } else { 7. };
    for d in [-1., 1.] {
        let mut part = |x: f32, y: f32, z: f32, w: f32, h: f32, r: f32, c: u32| {
            m.body([d * x, y, z], [w, h, 5.], r, c);
        };
        part(5.5, 1., 10., 4.4, blink, 1.8, WHITE);
        match kind {
            0 => {
                part(10., -13., -2., 4., 11., 1., paint);
                part(11., -18., 0., 6., 6., 2., GOLD);
                part(20., 6. + flap * 4., 0., 9., 13., 3., paint);
            }
            1 => {
                part(19., -3. + flap * 4., 0., 8., 17., 3., paint);
                part(25., -8. + flap * 7., 0., 6., 13., 2., 0xffefad);
            }
            2 => {
                part(13., -11., 0., 8., 10., 2., paint);
                part(20., 6. - flap * 5., 0., 9., 10., 3., 0xfc92ef);
            }
            _ => {
                part(9., 12. + flap * 2., 0., 7., 8., 3., paint);
                part(19., 1. + flap * 4., 0., 7., 11., 3., paint);
            }
        }
    }
}

fn ship(scene: &mut Scene, p: Vec2, k: f32, t: f32, bank: f32) {
    let mut m = Model {
        scene,
        origin: p.extend(185.),
        matrix: Mat3::from_rotation_y(bank * 0.45) * Mat3::from_rotation_x(-0.24) * k,
    };
    for d in [-1., 1.] {
        let wing = [
            vec3(0., -18., 2.),
            vec3(34. * d, 18., -2.),
            vec3(0., 12., 3.),
        ]
        .map(|pt| m.origin + m.matrix * pt);
        m.scene
            .triangle(wing, tint(0xbcbcff, if d > 0. { 0.86 } else { 1. }, 0.));
        m.body([d * 21., 9., 1.], [9., 25., 10.], 4., 0x5568d7);
        m.body([d * 21., 4., 6.], [6., 14., 3.], 2., PINK);
        let h = 11. + 4. * (t * 33. + d).sin();
        m.body([d * 21., 21. + h / 2., 0.], [5., h, 4.], 2., ICE);
        m.body([d * 21., 22., 1.], [8., 4., 5.], 1., WHITE);
    }
    m.body([0., -17., 1.], [6., 26., 7.], 2., ICE);
    m.body([0., -3., 3.], [19., 44., 14.], 8., WHITE);
    m.body([0., -3., 10.], [13., 22., 9.], 6., 0x1567aa);
    m.body([-1., -6., 14.], [8., 12., 3.], 3., ICE);
    m.body([0., 15., 9.], [14., 6., 5.], 2., 0xff5c93);
}

pub fn attract(s: &mut Scene, x: f32, t: f32) {
    for (dx, y, kind, k) in [
        (-101., 356., 3, 1.68),
        (0., 320., 0, 2.42),
        (101., 356., 1, 1.68),
    ] {
        bot(
            s,
            vec2(x + dx * 0.48, y + (t * 2. + dx).sin() * 5.),
            kind,
            k * 0.54,
            t + dx,
        );
    }
    let dx = 32. * (t * 1.2).sin();
    ship(s, vec2(x + dx, 420.), 1.10, t, dx / 50.);
    for i in 0..2 {
        let y = (t * 130. + i as f32 * 48.) % 96.;
        diamond(s, vec2(x + dx, 408. - y), vec2(3., 10.), ICE, 154., 1.);
    }
}
fn diamond(s: &mut Scene, p: Vec2, r: Vec2, c: u32, z: f32, opacity: f32) {
    let mut color = tint(c, opacity, 0.);
    color[3] = opacity;
    let x = vec2(r.x, 0.);
    let y = vec2(0., r.y);
    for d in [-1., 1.] {
        s.triangle(
            [(p - x).extend(z), (p + x).extend(z), (p + y * d).extend(z)],
            color,
        );
    }
}
pub fn field(s: &mut Scene, g: &Game) {
    let t = g.time;
    for i in 0..85 {
        let p = vec2(
            (i * 709 % 1192 + 4) as f32,
            88. + ((i * 139) as f32 + t * (9. + (i % 4) as f32 * 7.)) % 555.,
        );
        diamond(
            s,
            p,
            vec2(1.2, 2.5),
            WHITE,
            52.,
            0.54 + 0.31 * (t * 3. + i as f32).sin(),
        );
    }
    for b in &g.bots {
        let phase = t + b.kind as f32 * 0.45 + b.pos.x * 0.002;
        bot(
            s,
            b.pos + vec2(0., 2.5 * (phase * 3.).sin()),
            b.kind,
            1.04,
            phase,
        );
    }
    for &p in &g.cover {
        let mut m = Model {
            scene: s,
            origin: p.extend(110.),
            matrix: Mat3::from_rotation_x(-0.2),
        };
        let color = if p.y < 590. {
            0x95faff
        } else if p.y < 605. {
            0x48c2e7
        } else {
            0x4988d4
        };
        m.body([0.; 3], [13.5, 12., 6.], 2., color);
    }
    let ship_pos = vec2(g.x, SHIP_Y);
    if let Some(hit) = &g.hit {
        let u = hit.progress;
        match &hit.cause {
            Damage::Bolt(bolt) => {
                let scale = (1. - 2. * u).max(0.);
                if scale > 0. {
                    ship(s, ship_pos, scale, t, g.bank + u * 3.);
                }
                let dir = bolt.velocity.normalize_or_zero();
                let tail = bolt.pos - dir * 78.;
                streak(s, tail, bolt.pos, 6., 228., color(0xff3469, 0.8));
                streak(s, tail, bolt.pos, 2., 229., color(WHITE, 0.9));
                diamond(s, bolt.pos, vec2(10., 18.), 0xff3469, 240., 1.);
                diamond(s, bolt.pos, vec2(5., 11.), WHITE, 241., 1.);
                crate::impact::highlight(s, bolt.pos, 31., GOLD, u);
            }
            Damage::Breach(pos) => {
                ship(s, ship_pos, 1., t, g.bank);
                let pulse = (u * TAU * 3.).sin() * 0.5 + 0.5;
                streak(
                    s,
                    vec2(0., LIMIT),
                    vec2(1200., LIMIT),
                    5. + pulse * 9.,
                    220.,
                    color(0xff3469, 0.45 + pulse * 0.45),
                );
                crate::impact::highlight(s, *pos, 35., GOLD, u);
            }
        }
    } else if g.lives > 0 && (g.invincible <= 0. || (t * 28.).sin() > -0.45) {
        ship(s, ship_pos, 1., t, g.bank);
    }
    for b in &g.bolts {
        let (color, size) = if b.enemy {
            (0xff3469, vec2(6., 12.))
        } else {
            (ICE, vec2(3.5, 14.))
        };
        diamond(s, b.pos, size * 1.8, color, 210., 0.32);
        diamond(s, b.pos, size, color, 211., 1.);
        diamond(s, b.pos, size * 0.55, WHITE, 212., 1.);
    }
    for &p in &g.pickups {
        diamond(
            s,
            p,
            Vec2::splat(24. + 2. * (t * 7.).sin()),
            GOLD,
            216.,
            0.3,
        );
        diamond(s, p, Vec2::splat(17.), GOLD, 217., 1.);
        for dx in [-5., 0., 5.] {
            diamond(s, p + vec2(dx, dx.abs() - 2.), vec2(2., 6.), INK, 218., 1.);
        }
    }
    for sp in &g.sparks {
        diamond(
            s,
            sp.pos,
            vec2(8., 13.) * sp.life,
            sp.color,
            230.,
            (sp.life * 6.).min(1.),
        );
    }
    if g.triple > 0. {
        let x = 600. + 170. * g.triple / TRIPLE;
        s.triangle(
            [
                vec3(600., 777., 235.),
                vec3(x, 777., 235.),
                vec3(x, 782., 235.),
            ],
            tint(GOLD, 1., 0.),
        );
        s.triangle(
            [
                vec3(600., 777., 235.),
                vec3(x, 782., 235.),
                vec3(600., 782., 235.),
            ],
            tint(GOLD, 1., 0.),
        );
    }
}

pub(super) fn overlay(f: &Fonts, h: &Hud, best: u32, board: &crate::leaderboard::Board) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    c.fill(&rounded(0., 0., 1200., 86., 0.), INK, 230);
    c.line(&[(24., 85.), (1176., 85.)], 1., 0x726dae, 180);
    let scores = rounded(367., 8., 158., 70., 13.);
    c.fill(
        &scores,
        if h.hover == Some(Button::Scores) {
            0x363965
        } else {
            0x181c40
        },
        255,
    );
    c.stroke(&scores, 1.3, GOLD, 155);
    for (x, name, value, color) in [
        (260., "SCORE", format!("{:06}", h.score), ICE),
        (446., "BEST   ·   L", format!("{best:06}"), GOLD),
        (610., "WAVE", format!("{:02}", h.wave), PINK),
        (802., "SHIPS", String::new(), ICE),
    ] {
        c.text(&f.sans, name, x, 24., 12., color, 2.7);
        c.text(&f.sans, &value, x, 56., 28., WHITE, 1.4);
    }
    for i in 0..3 {
        let x = 802. + (i as f32 - 1.) * 37.;
        let color = if i < h.lives { ICE } else { 0x34385b };
        c.poly(&[(x, 43.), (x + 14., 67.), (x, 62.), (x - 14., 67.)], color);
        c.poly(&[(x, 49.), (x + 3., 59.), (x - 3., 59.)], INK);
    }
    for (button, x, w, text) in [
        (Button::Arcade, 91., 128., "‹  Arcade"),
        (
            Button::Mute,
            1010.,
            110.,
            if h.muted { "FX off" } else { "FX on" },
        ),
        (Button::Pause, 1129., 92., "Pause"),
    ] {
        if button == Button::Pause && h.phase != Phase::Playing {
            continue;
        }
        let hot = h.hover == Some(button);
        let rect = rounded(x - w / 2., 24., w, 42., 12.);
        c.fill(&rect, if hot { 0x363965 } else { 0x181c40 }, 255);
        c.stroke(&rect, 1.4, if hot { ICE } else { 0x474e80 }, 255);
        c.text(&f.sans, text, x, 45., 16., WHITE, 0.);
    }

    if h.phase != Phase::Playing {
        if h.phase != Phase::Ready {
            c.fill(&rounded(0., 86., 1200., 665., 0.), INK, 128);
        }
        let panel = rounded(306., 382., 588., 170., 24.);
        c.fill(&panel, 0x101335, 249);
        c.stroke(&panel, 1.7, 0x9f8bff, 210);
        let (title, desc, action) = match h.phase {
            Phase::Ready => (
                "NOVA PATROL",
                "Defend the pink line. Catch gold diamonds for triple fire.",
                "Launch",
            ),
            Phase::Paused => (
                "PAUSED",
                "Press R to restart or Esc to visit the arcade.",
                "Resume",
            ),
            Phase::Over => (
                "GAME OVER",
                if h.lives == 0 {
                    "Your last ship was destroyed."
                } else {
                    "The fleet crossed the line."
                },
                "Play again",
            ),
            Phase::Playing => unreachable!(),
        };
        let t = c.t;
        c.t = t
            .pre_translate(600., 419.)
            .pre_concat(tiny_skia::Transform::from_row(1., 0., -0.17, 1., 0., 0.));
        for (y, col) in [(4., 0x9b3a93), (1.8, PINK), (0., WHITE)] {
            c.text(&f.sans, title, 0., y, 42., col, 3.4);
        }
        c.t = t;
        c.text(&f.sans, desc, 600., 461., 17., 0xc8d4ff, 0.);
        c.fill(
            &rounded(474., 480., 252., 50., 15.),
            if h.hover == Some(Button::Start) {
                WHITE
            } else {
                ICE
            },
            255,
        );
        c.text(
            &f.sans,
            &format!("{action}   ·   Space"),
            600.,
            505.,
            18.,
            INK,
            0.,
        );
    } else if h.clear {
        c.text(
            &f.sans,
            &format!("WAVE CLEAR   +{}", 500 * h.wave),
            600.,
            432.,
            36.,
            GOLD,
            2.,
        );
    }
    if h.triple && h.phase == Phase::Playing {
        c.text(&f.sans, "TRIPLE SHOT", 500., 779., 15., GOLD, 1.8);
    } else {
        c.text(&f.sans,"A / D  or  ←  →  to steer      ·      Hold Space to fire      ·      Drag to steer and fire      ·      P to pause      ·      L for scores      ·      Esc for Arcade",600.,776.,15.,0xd4d7ff,0.);
    }
    board.draw(&mut c, f, "NOVA PATROL", "WAVE");
    c.img
}
