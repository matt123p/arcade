//! Animated scenery for Nova Patrol and Prism Break.
use crate::render::Scene;
use glam::{Vec2, vec2};

const COUNT: u32 = 10;

#[derive(Default)]
pub struct Lights {
    time: f32,
    offset: u32,
}

impl Lights {
    pub fn advance(&mut self, dt: f32) {
        self.time += dt;
    }

    pub fn next(&mut self) {
        self.offset = (self.offset + 1) % COUNT;
    }

    fn index(&self, stage: u32) -> u32 {
        (stage.saturating_sub(1) % COUNT + self.offset) % COUNT
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview(&mut self, seconds: f32) {
        self.time = seconds;
    }

    pub fn nova(&self, w: u32, h: u32, wave: u32) -> Scene {
        Scene::neon(
            w,
            h,
            vec2(0., 86.),
            vec2(1200., 754.),
            self.index(wave),
            self.time,
        )
    }

    pub fn prism(&self, w: u32, h: u32, stage: u32, min: Vec2, max: Vec2) -> Scene {
        Scene::neon(w, h, min, max, COUNT + self.index(stage), self.time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stage_and_manual_selection_cycle_independently() {
        let mut lights = Lights::default();
        for i in 0..COUNT {
            assert_eq!(lights.index(1), i);
            assert_eq!(lights.index(10), (i + 9) % COUNT);
            assert_eq!(lights.index(11), i);
            lights.next();
        }
        lights.advance(0.5);
        assert_eq!(lights.time, 0.5);
        assert_eq!(lights.index(1), 0);
    }
}
