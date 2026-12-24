use crate::{
    impact::Impact,
    model::{color, streak},
    render::Scene,
};
use glam::Vec2;
use std::f32::consts::TAU;

pub fn disk(s: &mut Scene, p: Vec2, r: f32, z: f32, col: u32) {
    spot(s, p, r, z, 0., col);
}

pub fn spot(s: &mut Scene, p: Vec2, r: f32, z: f32, height: f32, col: u32) {
    let mut a = p + Vec2::X * r;
    for i in 1..=16 {
        let b = p + Vec2::from_angle(i as f32 * TAU / 16.) * r;
        s.relief_triangle(
            [p, a, b].map(|u| u.extend(z)),
            [color(col, 1.); 3],
            [height; 3],
        );
        a = b;
    }
}

pub fn facet(s: &mut Scene, points: [Vec2; 3], z: f32, col: u32) {
    s.triangle(points.map(|p| p.extend(z)), color(col, 1.));
}

// Keep the neon outline on the board and bring the centre of the hull forward.
pub fn hull(s: &mut Scene, rim: &[Vec2], center: Vec2, height: f32, z: f32, rgb: u32) {
    for edge in rim.windows(2) {
        let normal = (edge[1] - edge[0]).normalize_or_zero().perp();
        let light = 0.68 + 0.31 * normal.dot(Vec2::new(0.6, 0.8));
        let shade = crate::model::tint(rgb, light, 0.);
        s.relief_triangle(
            [center, edge[0], edge[1]].map(|p| p.extend(z)),
            [crate::model::tint(rgb, light, 0.12), shade, shade],
            [height, 0., 0.],
        );
    }
}

pub fn trace(s: &mut Scene, points: &[Vec2], width: f32, z: f32, col: u32) {
    for segment in points.windows(2) {
        s.beam(segment[0], segment[1], width, z, col);
    }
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
