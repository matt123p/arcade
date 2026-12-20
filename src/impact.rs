//! Keep the cause of a lost life on the playfield until the animation finishes.
//! Games advance this on their simulation clock, so pausing also freezes the hit.
use crate::{
    model::{color, ring, streak},
    render::Scene,
};
use glam::Vec2;
use std::f32::consts::TAU;

pub fn duration(last: bool) -> f32 {
    if last { 1.15 } else { 0.82 }
}

#[derive(Clone, Copy)]
pub struct Impact<T> {
    pub cause: T,
    pub progress: f32,
    pub terminal: bool,
}
impl<T> Impact<T> {
    pub fn new(cause: T, terminal: bool) -> Self {
        Self {
            cause,
            progress: 0.,
            terminal,
        }
    }
    pub fn advance(&mut self, dt: f32) -> bool {
        self.progress += dt / duration(self.terminal);
        self.progress >= 1.
    }
}

// An outward burst gives way to a small pulsing outline around the hazard.
pub fn highlight(s: &mut Scene, p: Vec2, radius: f32, rgb: u32, t: f32) {
    let pulse = (t * TAU * 2.).sin();
    let r = radius + 2. * pulse;
    ring(s, p, Vec2::splat(r), 252., color(rgb, 0.88 + pulse * 0.12));
    let u = (t * 1.65).min(1.);
    if u < 1. {
        for i in 0..12 {
            let d = Vec2::from_angle(TAU * i as f32 / 12.);
            let start = p + d * (radius + 4. + 35. * u);
            let length = if i % 2 == 0 { 21. } else { 10. };
            streak(
                s,
                start,
                start + d * length * (1. - u),
                4.,
                253.,
                color(rgb, 1. - u),
            );
        }
    }
}
