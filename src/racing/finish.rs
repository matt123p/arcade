//! The race is immutable after the last local finisher. The toys roll on
//! for the camera while two cached overlays tell the story of the result.
use super::{Rally, TRACKS, models, race::*, ui::driver};
use crate::{
    canvas::{Canvas, Fonts, rounded},
    launcher::{GOLD, INK, MINT, MUTED, PAPER, checker},
    model::{color, streak},
    render::Scene,
};
use glam::{Vec2, vec2, vec3};

pub const PODIUM: f32 = 1.95;
pub const READY: f32 = 3.8;
const STEPS: [(f32, f32, u32); 3] = [
    (600., 230., 0xffc44a),
    (376., 271., 0xb8d3e6),
    (824., 295., 0xe8935e),
];

fn ease(t: f32) -> f32 {
    let u = t.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

pub fn cheers(t: f32) -> f32 {
    ease(t / 0.38) * (1. - ease((t - PODIUM) / (READY - PODIUM)))
}

// Use a copy for the run-out. Keep the lane at the stripe and ease steering
// onto the next bend. Earlier finishers retire before they can obstruct play.
pub fn coast(s: &mut Scene, race: &Race, i: usize, elapsed: f32) {
    let mut d = race.drivers[i];
    let age = d.finish.map_or(0., |t| (race.time - t).max(0.));
    let t = age + elapsed;
    let scale = 1. - ease((t - 1.38) / 0.52);
    if scale <= 0. {
        return;
    }
    let (start, dir) = race.track.sample(d.progress);
    let lane = (d.pos - start).dot(dir.perp());
    let roll = (1. - (-0.86 * t).exp()) / 0.86;
    d.progress += d.velocity.length() * roll;
    let (p, tangent) = race.track.sample(d.progress);
    d.pos = p + tangent.perp() * lane;
    d.angle += Vec2::from_angle(d.angle).angle_to(tangent) * ease(t / 0.55);
    d.spin = (d.spin - t).max(0.);
    d.height = (d.height + d.vertical_speed * t - 420. * t * t).max(0.);
    d.vertical_speed = if d.height > 0. {
        d.vertical_speed - 840. * t
    } else {
        0.
    };
    models::racing_toy(s, &d, i, scale);
}

// The centre strip is drawn once, then moved separately from the HUD.
pub fn banner(c: &mut Canvas, r: &Rally, f: &Fonts) {
    let old = c.t;
    c.t = old.pre_translate(600., 396.).pre_rotate(-4.);
    for side in [-1., 1.] {
        let wing = |x: f32, y: f32| (side * x, y);
        c.poly(
            &[
                wing(163., -39.),
                wing(303., -39.),
                wing(270., 10.),
                wing(303., 61.),
                wing(163., 61.),
            ],
            0xb84425,
        );
        c.poly(
            &[
                wing(163., -47.),
                wing(303., -47.),
                wing(270., 2.),
                wing(303., 53.),
                wing(163., 53.),
            ],
            0xf56432,
        );
    }
    let front = rounded(-222., -72., 444., 128., 24.);
    c.fill(&rounded(-222., -61., 444., 128., 24.), 0x09112b, 255);
    c.gradient(&front, -72., 56., &[(0., 0x283d69), (1., 0x111b3b)]);
    c.stroke(&front, 4., GOLD, 255);
    let italics = c.t;
    c.t = italics.pre_concat(tiny_skia::Transform::from_row(1., 0., -0.18, 1., 0., 0.));
    for (y, col) in [(0., 0xdd532b), (-5., 0xffbb30), (-10., PAPER)] {
        c.text(&f.sans, "FINISH!", 0., y, 98., col, 2.);
    }
    c.t = old;
    let race = &r.race;
    let order = race.order();
    let places = ["1st", "2nd", "3rd", "4th", "5th", "6th"];
    let summary = order
        .iter()
        .enumerate()
        .filter(|&(_, i)| *i < r.players)
        .map(|(rank, &i)| format!("P{}   {}", i + 1, places[rank]))
        .collect::<Vec<_>>()
        .join("      ·      ");
    let w = 100. + r.players as f32 * 135.;
    c.fill(&rounded(600. - w / 2., 496., w, 53., 26.), INK, 245);
    c.text(&f.sans, &summary, 600., 522., 23., GOLD, 0.4);
}

// The heading, each podium step, each row and the buttons occupy disjoint
// rectangles so the GPU can bring them in on their own beats.
pub fn podium(c: &mut Canvas, r: &Rally, f: &Fonts) {
    let race = &r.race;
    let order = race.order();
    let font = &f.sans;
    c.text(
        font,
        &format!(
            "{}    /    {} LAPS",
            TRACKS[r.course].name.to_uppercase(),
            LAPS
        ),
        600.,
        42.,
        16.,
        MINT,
        2.6,
    );
    c.text(
        &f.serif,
        &format!("{} takes gold!", driver(order[0], race)),
        600.,
        100.,
        47.,
        PAPER,
        -0.7,
    );
    for x in [227., 883.] {
        checker(c, x, 86., 9, 3, 10., GOLD);
    }
    for (rank, &(x, y, col)) in STEPS.iter().enumerate() {
        let i = order[rank];
        let base = rounded(x - 109., y, 218., 374. - y, 13.);
        c.gradient(&base, y, 374., &[(0., 0x345473), (1., 0x11233d)]);
        c.stroke(&base, 1.8, col, 225);
        c.fill(&rounded(x - 109., y, 218., 24., 12.), col, 255);
        c.fill(&rounded(x - 109., y + 10., 218., 14., 0.), col, 255);
        let name_y = y + if rank == 0 { 66. } else { 54. };
        c.dot(x - 52., name_y, 18., col, 255);
        c.text(font, &(rank + 1).to_string(), x - 52., name_y, 21., INK, 0.);
        c.text(font, &driver(i, race), x + 21., name_y, 24., PAPER, 0.4);
        if rank == 0 {
            c.text(
                font,
                NAMES[race.drivers[i].model],
                x,
                y + 109.,
                21.,
                GOLD,
                0.,
            );
        }
    }
    for (x, title) in [
        (338., "DRIVER"),
        (510., "TOY"),
        (700., "TIME"),
        (863., "POINTS"),
    ] {
        c.text(font, title, x, 408., 13., MUTED, 1.9);
    }
    let best = race.drivers.iter().map(|d| d.score).max().unwrap();
    for (rank, &i) in order.iter().enumerate() {
        let d = race.drivers[i];
        let y = 442. + rank as f32 * 35.;
        let row = rounded(234., y - 16., 732., 32., 11.);
        c.fill(&row, if rank == 0 { 0x304766 } else { INK }, 241);
        if rank == 0 {
            c.stroke(&row, 1.5, GOLD, 214);
        }
        c.dot(264., y, 13., PAINT[i], 255);
        c.text(font, &(rank + 1).to_string(), 264., y, 17., INK, 0.);
        c.label(font, &driver(i, race), 309., y, 20., PAPER);
        c.label(font, NAMES[d.model], 458., y, 19., MUTED);
        let status = match d.finish {
            Some(t) => format!("{t:.2} s"),
            None => format!("Lap {}", d.lap(&race.track)),
        };
        c.text(font, &status, 700., y, 19., PAPER, 0.);
        c.text(font, &d.score.to_string(), 863., y, 20., GOLD, 0.);
        if d.score == best && best > 0 {
            c.star(926., y, 13., GOLD);
        }
    }
    if best > 0 {
        c.star(508., 656., 10., GOLD);
        c.text(font, "Most pinball points", 617., 656., 16., MUTED, 0.2);
    }
}

fn flags(s: &mut Scene, t: f32, opacity: f32, shift: f32, zoom: f32) {
    for d in [-1., 1.] {
        let pole = vec2(600. + shift + d * 253. * zoom, 415.);
        let rotation = Vec2::from_angle(d * (0.41 + 0.11 * (t * 6.).sin()));
        let top = pole + rotation.rotate(vec2(0., -155.));
        streak(s, pole, top, 6., 655., color(GOLD, opacity));
        let point = |i: usize, j: usize| {
            let u = i as f32 / 8.;
            let wave = (u * 7. - t * 9.).sin() * u;
            let local = vec2(d * 124. * u, 6. + j as f32 * 15.5 + wave * 13.);
            (top + rotation.rotate(local)).extend(663. + wave * 4.)
        };
        for i in 0..8 {
            for j in 0..5 {
                let a = point(i, j);
                let b = point(i + 1, j);
                let c = point(i + 1, j + 1);
                let e = point(i, j + 1);
                let col = color(if (i + j) % 2 == 0 { PAPER } else { 0x10192d }, opacity);
                s.triangle([a, b, c], col);
                s.triangle([a, c, e], col);
            }
        }
    }
}

pub fn scene(s: &mut Scene, r: &Rally) {
    let t = r.time.min(6.);
    let dim = 0.24 * ease(t / 0.6) + 0.66 * ease((t - 1.30) / 0.85);
    let [a, b, c, d] = [
        vec2(0., 0.),
        vec2(1200., 0.),
        vec2(1200., 800.),
        vec2(0., 800.),
    ]
    .map(|p| p.extend(298.));
    s.triangle([a, b, c], color(0x050f29, dim));
    s.triangle([a, c, d], color(0x050f29, dim));
    if t > 0.16 {
        s.celebrate(t - 0.16);
    }
    if t < PODIUM {
        let out = ease((t - 1.45) / 0.5);
        let enter = ease((t - 0.12) / 0.43);
        let fade = enter * (1. - out);
        let zoom =
            0.75 + 0.25 * enter + 0.075 * ease((t - 0.28) / 0.2) * (1. - ease((t - 0.48) / 0.22));
        let shift = -215. * (1. - enter) + 180. * out;
        flags(s, t, fade, shift, zoom);
        s.overlay_piece([0., 0., 1200., 84.], Vec2::ZERO, 1., 1. - out);
        s.overlay_piece([0., 750., 1200., 50.], Vec2::ZERO, 1., 1. - out);
        s.overlay_piece([260., 275., 680., 288.], vec2(shift, 0.), zoom, fade);
        return;
    }
    let u = t - PODIUM;
    let race = &r.race;
    let order = race.order();
    let title = ease(u / 0.4);
    s.overlay_piece(
        [160., 0., 880., 139.],
        vec2(0., -30. * (1. - title)),
        1.,
        title,
    );
    for (rank, &(x, y, col)) in STEPS.iter().enumerate() {
        let rise = ease((u - 0.10 * (2 - rank) as f32) / 0.48);
        let lift = (1. - rise) * 86.;
        s.light(vec2(x, y), 149., 490., col, 0.19 * rise);
        s.overlay_piece([x - 112., y - 4., 224., 382. - y], vec2(0., lift), 1., rise);
        if rise > 0. {
            let scale = if rank == 0 { 3.25 } else { 2.53 };
            let yaw = if rank == 2 { 2.55 } else { 0.6 };
            let i = order[rank];
            models::display_toy(
                s,
                race.drivers[i].model,
                i,
                vec3(x, y + lift + 3., 859.),
                yaw + (1. - rise) * 1.18 + 0.18 * (u * 2.3 + rank as f32).sin(),
                scale * rise,
                u * 2.,
            );
        }
    }
    let draw = |s: &mut Scene, y, h, start| {
        let show = ease((u - start) / 0.30);
        s.overlay_piece([210., y, 780., h], vec2((1. - show) * 100., 0.), 1., show);
    };
    draw(s, 388., 36., 0.56);
    for rank in 0..super::race::RACERS {
        draw(s, 425. + rank as f32 * 35., 35., 0.69 + rank as f32 * 0.09);
    }
    draw(s, 635., 46., 1.26);
    draw(s, 684., 90., READY - PODIUM - 0.30);
}
