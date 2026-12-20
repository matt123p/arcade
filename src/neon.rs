//! Animated scenery for Nova Patrol and Prism Break.
use crate::render::Scene;
use glam::{Vec2, vec2};

const COUNT: u32 = 10;
pub const PALETTES: u32 = 5;

pub struct Lights {
    time: f32,
    scene: u32,
    palette: u32,
}

impl Default for Lights {
    fn default() -> Self {
        Self {
            time: 0.,
            scene: fastrand::u32(0..COUNT),
            palette: fastrand::u32(0..PALETTES),
        }
    }
}

impl Lights {
    pub fn advance(&mut self, dt: f32) {
        self.time += dt;
    }

    pub fn next(&mut self) {
        self.scene = (self.scene + 1) % COUNT;
    }

    pub fn shuffle(&mut self) {
        // Nonzero offsets exclude whatever is currently visible, even after B.
        self.scene = (self.scene + fastrand::u32(1..COUNT)) % COUNT;
        self.palette = (self.palette + fastrand::u32(1..PALETTES)) % PALETTES;
    }

    #[cfg(test)]
    pub fn selection(&self) -> (u32, u32) {
        (self.scene, self.palette)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview(&mut self, level: u32, seconds: f32) {
        // Keep screenshots reproducible, with the original ten scenes first.
        self.scene = (level - 1) % COUNT;
        self.palette = (level - 1) / COUNT % PALETTES;
        self.time = seconds;
    }

    pub fn nova(&self, w: u32, h: u32) -> Scene {
        Scene::neon(
            w,
            h,
            vec2(0., 86.),
            vec2(1200., 754.),
            self.scene,
            self.palette,
            self.time,
        )
    }

    pub fn prism(&self, w: u32, h: u32, min: Vec2, max: Vec2) -> Scene {
        Scene::neon(w, h, min, max, COUNT + self.scene, self.palette, self.time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_cycle_keeps_palette_and_shuffle_changes_both() {
        let mut lights = Lights::default();
        let (scene, palette) = lights.selection();
        for i in 0..COUNT {
            assert_eq!(lights.selection(), ((scene + i) % COUNT, palette));
            lights.next();
        }
        assert_eq!(lights.selection(), (scene, palette));
        lights.advance(0.5);
        for _ in 0..100 {
            lights.next();
            let (scene, palette) = lights.selection();
            lights.shuffle();
            assert!(lights.scene < COUNT && lights.scene != scene);
            assert!(lights.palette < PALETTES && lights.palette != palette);
            assert_eq!(lights.time, 0.5);
        }
    }
}
