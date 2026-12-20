//! The shield reflects at FLOOR. The lattice above that line is transparent
//! so a ball travelling through it remains visible all the way to contact.
use super::{
    game::{FLOOR, Game, LEFT, Power, RIGHT, SHATTER_TIME, SHIELD_WARNING, Shield},
    visuals::{WHITE, power_color},
};
use crate::{
    model::{color, streak},
    render::Scene,
};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

const CELLS: usize = 36;
const WIDTH: f32 = (RIGHT - LEFT) / CELLS as f32;
const AMBER: u32 = 0xff921d;
const HALF: f32 = WIDTH * 0.5;
const HEX: [Vec2; 6] = [
    vec2(0., -13.),
    vec2(HALF, -6.5),
    vec2(HALF, 6.5),
    vec2(0., 13.),
    vec2(-HALF, 6.5),
    vec2(-HALF, -6.5),
];

pub fn draw(s: &mut Scene, g: &Game) {
    match g.shield {
        Shield::Off => {}
        Shield::Armed => field(s, g.time(), g.incoming_miss()),
        Shield::Shattering { x, age } => shatter(s, x, age),
    }
}

fn center(i: usize) -> Vec2 {
    vec2(LEFT + (i as f32 + 0.5) * WIDTH, FLOOR - 14.)
}

fn field(s: &mut Scene, time: f32, danger: Option<(f32, f32)>) {
    let gold = power_color(Power::Shield);
    // Tie the flicker to the predicted hit. A late catch cancels the warning.
    let intensity = danger.map_or(1., |(_, eta)| 0.33 + 0.67 * (eta * TAU * 3.5).cos().powi(2));
    for i in 0..CELLS {
        let p = center(i);
        let sweep = (p.x * 0.028 - time * 5.).cos() * 0.5 + 0.5;
        let focus = danger.map_or(0., |(x, eta)| {
            let radius = 40. + 130. * eta / SHIELD_WARNING;
            (1. - ((p.x - x) / radius).abs()).max(0.)
        });
        let charge = (0.38 + 0.46 * sweep + focus).min(1.) * intensity;
        let rim = if focus > 0.45 { WHITE } else { gold };
        for j in 0..6 {
            let a = p + HEX[j];
            let b = p + HEX[(j + 1) % 6];
            s.triangle([p, a, b].map(|v| v.extend(4.)), color(AMBER, 0.4 * charge));
            // Neighbouring cells share a vertical edge.
            if j != 4 || i == 0 {
                streak(s, a, b, 3.7, 5., color(AMBER, 0.27 * charge));
                streak(s, a, b, 1.45, 6., color(rim, charge));
            }
        }
        // A solid contact line under the moving lattice.
        let a = vec2(p.x - HALF, FLOOR - 1.5);
        let b = a + vec2(WIDTH, 0.);
        streak(s, a, b, 9., 7., color(AMBER, 0.38 * charge));
        streak(s, a, b, 3., 8., color(gold, intensity));
        streak(s, a, b, 1.2, 9., color(WHITE, charge));
    }
}

fn shatter(s: &mut Scene, x: f32, age: f32) {
    let gold = power_color(Power::Shield);
    let hit = vec2(x, FLOOR - 2.);
    // The conducting rail disappears immediately. The rupture travels
    // out from the hit, splitting each panel into spinning fragments.
    for i in 0..CELLS {
        let p = center(i);
        let dx = p.x - x;
        let delay = 0.20 * dx.abs() / (RIGHT - LEFT);
        let u = ((age - delay) / (SHATTER_TIME - delay)).clamp(0., 1.);
        let force = 1. + 1.8 * (1. - dx.abs() / 180.).max(0.);
        for j in 0..6 {
            let a = HEX[j];
            let b = HEX[(j + 1) % 6];
            if age < delay {
                // The disconnected cells briefly glow ahead of the crack.
                let light = (1. - (delay - age) * 22.).max(0.);
                streak(s, p + a, p + b, 1.5, 8., color(gold, 0.24 + light * 0.6));
                continue;
            }
            let seed = (i * 31 + j * 17) as f32;
            let drift = vec2(
                44. * dx.signum() + 35. * seed.cos(),
                -54. - 33. * seed.sin(),
            );
            let offset = drift * u * force + vec2(0., 90. * u * u * force);
            let pivot = (a + b) / 3.;
            let rotation = Vec2::from_angle(u * seed.cos() * 9.) * (1. - u);
            let points =
                [Vec2::ZERO, a, b].map(|v| p + pivot + rotation.rotate(v - pivot) + offset);
            if points
                .iter()
                .any(|v| v.x < LEFT || v.x > RIGHT || v.y > FLOOR)
            {
                continue;
            }
            let rgb = [gold, WHITE, AMBER][j % 3];
            s.triangle(points.map(|v| v.extend(10.)), color(rgb, 0.68 * (1. - u)));
        }
    }
    let flash = (age / 0.24).min(1.);
    for i in 0..13 {
        let dir = Vec2::from_angle(-TAU * (i as f32 + 1.) / 28.);
        let start = hit + dir * (5. + 44. * flash);
        let end = start + dir * ((16. + (i % 3) as f32 * 10.) * (1. - flash));
        if (LEFT..=RIGHT).contains(&end.x) {
            streak(
                s,
                start,
                end,
                3.,
                11.,
                color(if i % 2 == 0 { WHITE } else { gold }, 1. - flash),
            );
        }
    }
}
