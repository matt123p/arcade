//! Shared drawing primitives for the arcade's orthographic scenes.
use crate::render::Scene;
use glam::{Mat3, Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;
pub struct Model<'a> {
    pub scene: &'a mut Scene,
    pub origin: Vec3,
    pub matrix: Mat3,
}
pub fn tint(c: u32, light: f32, shine: f32) -> [f32; 4] {
    let channel = |shift: u32| (((c >> shift) & 255) as f32 / 255. * light + shine).min(1.);
    [channel(16), channel(8), channel(0), 1.]
}
impl Model<'_> {
    pub fn face(&mut self, points: &[Vec3], color: u32) {
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize_or_zero();
        if normal.z <= 0. {
            return;
        }
        let sun = vec3(-0.42, -0.56, 0.71);
        let light = 0.61 + 0.52 * normal.dot(sun).max(0.) + 0.06 * normal.z;
        let shine = 0.34 * normal.dot((sun + Vec3::Z).normalize()).max(0.).powi(22);
        let rgba = tint(color, light, shine);
        for i in 2..points.len() {
            self.triangle([points[0], points[i - 1], points[i]], rgba);
        }
    }
    pub fn triangle(&mut self, points: [Vec3; 3], rgba: [f32; 4]) {
        let heights = points.map(|v| (v.z - self.origin.z).max(0.));
        self.scene.relief_triangle(points, [rgba; 3], heights);
    }
    pub fn body(&mut self, center: [f32; 3], size: [f32; 3], bevel: f32, color: u32) {
        let [x, y, z] = center;
        let [a, b, h] = size.map(|v| v * 0.5);
        let r = bevel.min(a * 0.85).min(b * 0.85);
        let ring = |inset: f32, height: f32| {
            // Keep the inset ring convex. If the corner passes the midpoint
            // of an edge the winding flips and face() culls the entire cap.
            let (a, b) = (a - inset, b - inset);
            let r = (r - inset * 0.5).min(0.9 * a.min(b));
            [
                (a, -b + r),
                (a, b - r),
                (a - r, b),
                (-a + r, b),
                (-a, b - r),
                (-a, -b + r),
                (-a + r, -b),
                (a - r, -b),
            ]
            .map(|(u, v)| self.origin + self.matrix * vec3(x + u, y + v, z + height))
        };
        let k = (r * 0.55).min(h * 0.72);
        let bottom = ring(0., -h);
        let shoulder = ring(0., h - k);
        let top = ring(k, h);
        if r == 0. {
            self.face(&[top[0], top[2], top[4], top[6]], color);
        } else {
            self.face(&top, color);
        }
        for i in 0..8 {
            let j = (i + 1) % 8;
            self.face(&[bottom[i], bottom[j], shoulder[j], shoulder[i]], color);
            if k > 0. {
                self.face(&[shoulder[i], shoulder[j], top[j], top[i]], color);
            }
        }
    }

    pub fn drum(&mut self, center: [f32; 3], radius: f32, thick: f32, axis: Vec3, color: u32) {
        let u = if axis.x.abs() > 0.5 { Vec3::Y } else { Vec3::X };
        let v = axis.cross(u);
        let center = self.origin + self.matrix * Vec3::from_array(center);
        let h = self.matrix * axis * (thick * 0.5);
        let mut last = self.matrix * u * radius;
        for i in 1..=16 {
            let (s, c) = (i as f32 * TAU / 16.).sin_cos();
            let pt = self.matrix * (u * c + v * s) * radius;
            self.face(&[center + h, center + last + h, center + pt + h], color);
            self.face(&[center - h, center + pt - h, center + last - h], color);
            self.face(
                &[
                    center + last - h,
                    center + pt - h,
                    center + pt + h,
                    center + last + h,
                ],
                color,
            );
            last = pt;
        }
    }
}

pub fn color(rgb: u32, a: f32) -> [f32; 4] {
    let mut c = tint(rgb, a, 0.);
    c[3] = a;
    c
}
pub fn streak(s: &mut Scene, p: Vec2, q: Vec2, w: f32, z: f32, c: [f32; 4]) {
    let d = (p - q).normalize_or_zero().perp() * w * 0.5;
    let [a, b, e, f] = [p - d, p + d, q + d, q - d].map(|v| v.extend(z));
    s.triangle([a, b, e], c);
    s.triangle([a, e, f], c);
}
pub fn ring(s: &mut Scene, p: Vec2, r: Vec2, z: f32, c: [f32; 4]) {
    let mut a = p + vec2(r.x, 0.);
    for i in 1..=32 {
        let b = p + Vec2::from_angle(TAU * i as f32 / 32.) * r;
        streak(s, a, b, 1.7, z, c);
        a = b;
    }
}
