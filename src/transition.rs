//! Keep the outgoing screen alive until the whole view has gone dark.
use crate::Screen;

const OUT: f32 = 0.95;
const HOLD: f32 = 0.12;
const IN: f32 = 0.62;

pub struct Transition {
    pub destination: Screen,
    elapsed: f32,
    pub outgoing: Option<(crate::music::Theme, u8)>,
}

fn ease(x: f32) -> f32 {
    let u = x.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

impl Transition {
    pub fn new(destination: Screen) -> Self {
        Self {
            destination,
            elapsed: 0.,
            outgoing: None,
        }
    }

    // Stop at the cut for one frame even on a slow machine.
    pub fn advance(&mut self, dt: f32) -> bool {
        if self.elapsed < OUT && self.elapsed + dt >= OUT {
            self.elapsed = OUT;
            return true;
        }
        self.elapsed += dt;
        false
    }

    pub fn finished(&self) -> bool {
        self.elapsed >= OUT + HOLD + IN
    }

    pub fn volume(&self) -> f32 {
        if self.elapsed < OUT {
            1. - ease((self.elapsed - 0.24) / 0.59)
        } else {
            1.
        }
    }

    // Normalized smoke time and full-view black opacity.
    pub fn effect(&self, vr: bool) -> [f32; 2] {
        if self.elapsed < OUT {
            if !vr {
                return [0., ease(self.elapsed / OUT)];
            }
            [
                self.elapsed / OUT,
                ease((self.elapsed - 0.56) / (OUT - 0.56)),
            ]
        } else {
            [0., 1. - ease((self.elapsed - OUT - HOLD) / IN)]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_fades_immediately_without_smoke_in_both_directions() {
        for destination in [Screen::Launcher, Screen::Solitaire] {
            let mut t = Transition::new(destination);
            assert_eq!(t.effect(false), [0., 0.]);
            t.advance(OUT / 2.);
            assert_eq!(t.effect(false), [0., 0.5]);
            assert!(t.advance(OUT / 2.));
            assert_eq!(t.effect(false), [0., 1.]);
            t.advance(HOLD + IN / 2.);
            assert_eq!(t.effect(false), t.effect(true));
            assert!((t.effect(false)[1] - 0.5).abs() < 0.001);
        }
    }

    #[test]
    fn vr_smoke_precedes_black_and_music_precedes_reveal() {
        for destination in [Screen::Launcher, Screen::Solitaire] {
            let mut t = Transition::new(destination);
            assert_eq!(t.effect(true), [0., 0.]);
            assert!(!t.advance(0.45));
            assert!(t.effect(true)[0] > 0. && t.effect(true)[1] == 0.);
            assert!(!t.advance(0.42));
            assert_eq!(t.volume(), 0.);
            assert!(t.effect(true)[1] > 0.);
            assert!(t.advance(0.2));
            assert_eq!(t.effect(true), [0., 1.]);
            assert_eq!(t.volume(), 1.);
            assert!(!t.advance(0.08));
            assert_eq!(t.effect(true), [0., 1.]);
            assert!(!t.advance(0.3));
            assert!((0.1..0.9).contains(&t.effect(true)[1]));
            assert!(!t.advance(0.5));
            assert!(t.finished());
            assert_eq!(t.effect(true), [0., 0.]);
        }
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn desktop_fades_uniformly_to_black() {
        use crate::{Gpu, launcher};
        let gpu =
            futures_lite::future::block_on(Gpu::new(&wgpu::Instance::default(), None, 600, 400));
        launcher::draw(&gpu, Default::default(), Some(false), Some(false));
        let frame = |effect| {
            let mut scene = launcher::scene(600, 400, 1., 1);
            scene.layers.transition = effect;
            gpu.screenshot(scene, 600, 400)
        };
        let start = frame([0., 0.]);
        let half = frame([0., 0.5]);
        for (a, b) in start
            .data()
            .chunks_exact(4)
            .zip(half.data().chunks_exact(4))
        {
            for i in 0..3 {
                assert!(b[i].abs_diff(a[i] / 2) <= 2);
            }
        }
        let dark = frame([0., 1.]);
        assert!(dark.data().chunks_exact(4).all(|p| p == [0, 0, 0, 255]));
    }

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    #[test]
    #[ignore = "needs a graphics adapter"]
    fn vr_smoke_clears_the_board_before_the_room_fades() {
        use crate::{Gpu, launcher, vr};
        let [w, h] = vr::BOARD;
        let gpu = futures_lite::future::block_on(Gpu::new(&wgpu::Instance::default(), None, w, h));
        launcher::draw(&gpu, Default::default(), Some(false), Some(true));
        let frame = |effect| {
            let mut scene = launcher::scene(1200, 800, 1., 1);
            scene.layers.transition = effect;
            vr::preview(&gpu, scene, "launcher", 0.)
        };
        let start = frame([0., 0.]);
        let puff = frame([0.33, 0.]);
        // With the board gone, changing its selection must be invisible.
        let cleared = frame([0.72, 0.2]);
        let mut other = launcher::scene(1200, 800, 1., 4);
        other.layers.transition = [0.72, 0.2];
        assert_eq!(
            cleared.data(),
            vr::preview(&gpu, other, "launcher", 0.).data()
        );
        assert_ne!(start.pixel(600, 400), puff.pixel(600, 400));
        assert_eq!(start.pixel(8, 8), puff.pixel(8, 8));
        let dark = frame([0., 1.]);
        assert!(dark.data().chunks_exact(4).all(|p| p == [0, 0, 0, 255]));
    }
}
