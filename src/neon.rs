//! Shared light show for Nova Patrol and Prism Break. Time runs independently
//! of music volume and of the fixed-step gameplay simulations.
use crate::{
    audio::Audio,
    model::{color, streak},
    music::Spectrum,
    render::Scene,
};
use glam::{Vec2, vec2};

const COUNT: u32 = 10;

#[derive(Default)]
pub struct Lights {
    time: f32,
    offset: u32,
    spectrum: Spectrum,
}

impl Lights {
    pub fn advance(&mut self, dt: f32, audio: Option<&Audio>) {
        self.time += dt;
        self.spectrum = audio.map(|a| a.music.spectrum()).unwrap_or_default();
    }

    pub fn next(&mut self) {
        self.offset = (self.offset + 1) % COUNT;
    }

    fn index(&self, stage: u32) -> u32 {
        (stage.saturating_sub(1) % COUNT + self.offset) % COUNT
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview(&mut self, theme: crate::music::Theme, seconds: f32) {
        self.time = seconds;
        self.spectrum = crate::music::preview_spectrum(theme, seconds);
    }

    fn params(&self) -> [f32; 4] {
        let b = self.spectrum.bands;
        let bass = (b[0] + b[1] + b[2]) / 3.;
        let treble = b[7..].iter().sum::<f32>() / 5.;
        [self.time, bass, treble, self.spectrum.beat]
    }

    pub fn nova(&self, w: u32, h: u32, wave: u32) -> Scene {
        let mut scene = Scene::neon(
            w,
            h,
            vec2(0., 86.),
            vec2(1200., 754.),
            self.index(wave),
            self.params(),
        );
        for dir in [-1., 1.] {
            self.meter(&mut scene, vec2(600., 751.), vec2(dir * 16., 0.), -Vec2::Y);
        }
        scene
    }

    pub fn prism(&self, w: u32, h: u32, stage: u32, min: Vec2, max: Vec2) -> Scene {
        let mut scene = Scene::neon(w, h, min, max, COUNT + self.index(stage), self.params());
        for (x, dir) in [(min.x + 2., 1.), (max.x - 2., -1.)] {
            self.meter(
                &mut scene,
                vec2(x, max.y - 55.),
                vec2(0., -16.),
                vec2(dir, 0.),
            );
        }
        scene
    }

    // Interpolate between adjacent FFT bands along each rail.
    fn meter(&self, scene: &mut Scene, start: Vec2, step: Vec2, dir: Vec2) {
        const COLORS: [u32; 6] = [0x38ffc7, 0x37ecff, 0x478aff, 0xa26aff, 0xff4ed6, 0xff7973];
        let bands = self.spectrum.bands;
        for i in 0..36 {
            let k = i / 3;
            let level = bands[k] + (bands[(k + 1).min(11)] - bands[k]) * (i % 3) as f32 / 3.;
            let p = start + step * (i as f32 + 0.5);
            let q = p + dir * (2. + 20. * level);
            let rgb = COLORS[i / 6];
            streak(scene, p, q, 11., -40., color(rgb, 0.18 + 0.47 * level));
            streak(
                scene,
                q,
                q + dir * 2.,
                11.,
                -40.,
                color(rgb, 0.48 + self.spectrum.beat * 0.37),
            );
        }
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
        lights.advance(0.5, None);
        assert_eq!(lights.params(), [0.5, 0., 0., 0.]);
        assert_eq!(lights.index(1), 0);
    }
}
