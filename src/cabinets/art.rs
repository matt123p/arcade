use crate::{
    impact::Impact,
    model::{color, streak},
    render::Scene,
};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

pub fn disk(s: &mut Scene, p: Vec2, r: f32, z: f32, col: u32) {
    let mut a = p + Vec2::X * r;
    for i in 1..=16 {
        let b = p + Vec2::from_angle(i as f32 * TAU / 16.) * r;
        s.triangle([p, a, b].map(|u| u.extend(z)), color(col, 1.));
        a = b;
    }
}

pub fn facet(s: &mut Scene, points: [Vec2; 3], z: f32, col: u32) {
    s.triangle(points.map(|p| p.extend(z)), color(col, 1.));
}

pub fn gem(s: &mut Scene, p: Vec2, r: f32, z: f32, palette: [u32; 3]) {
    let [a, b, c] = palette;
    let v = [
        vec2(0., -1.25),
        vec2(0.9, -0.1),
        vec2(0., 1.15),
        vec2(-0.9, -0.1),
    ]
    .map(|v| p + v * r);
    let mid = p + vec2(-0.14, -0.28) * r;
    for (i, col) in [b, c, b, a].into_iter().enumerate() {
        facet(s, [mid, v[i], v[(i + 1) % 4]], z, col);
    }
    streak(s, v[3], v[0], r * 0.13, z + 1., color(0xffffff, 0.9));
}

pub fn impact(s: &mut Scene, hit: Impact<Vec2>) {
    let u = hit.progress;
    let tint = if hit.terminal { 0xff5774 } else { 0xffce58 };
    for i in 0..22 {
        let d = Vec2::from_angle(i as f32 * 2.4);
        let p = hit.cause + d * (12. + (i % 5) as f32 * 22. * u + u * 45.) + Vec2::Y * 88. * u * u;
        streak(
            s,
            p,
            p + d * 15. * (1. - u),
            5.,
            224.,
            color(if i % 2 == 0 { tint } else { 0xffffff }, 1. - u),
        );
    }
    crate::impact::highlight(s, hit.cause, 23., tint, u);
}

pub fn sparkle(s: &mut Scene, p: Vec2, u: f32) {
    for i in 0..12 {
        let d = Vec2::from_angle(i as f32 * TAU / 12.);
        let v = p + d * (14. + u * (26. + (i % 3) as f32 * 12.));
        streak(
            s,
            v,
            v + d * 10. * (1. - u),
            3.,
            133.,
            color(if i % 2 == 0 { 0xffe781 } else { 0xffffff }, 1. - u),
        );
    }
}
