use crate::{
    Instant,
    canvas::{Canvas, Fonts, rounded},
    launcher::{MINT, MUTED, PAPER},
};
use std::{collections::VecDeque, time::Duration};

const WINDOW: Duration = Duration::from_secs(30);
const SAMPLE: Duration = Duration::from_millis(250);
pub const WIDTH: u32 = 220;
pub const HEIGHT: u32 = 94;

#[derive(Default)]
pub struct Counter {
    start: Option<Instant>,
    frames: u32,
    history: VecDeque<(Instant, f32)>,
}

impl Counter {
    // Count intervals between presented frames, independent of simulation ticks
    // and their clamped delta. Refresh the texture only when the sample changes.
    pub fn frame(&mut self, now: Instant) -> bool {
        let Some(start) = self.start else {
            self.start = Some(now);
            return true;
        };
        self.frames += 1;
        let elapsed = now.duration_since(start);
        if elapsed < SAMPLE {
            return false;
        }
        let fps = self.frames as f32 / elapsed.as_secs_f32();
        self.history.push_back((now, fps));
        while self
            .history
            .front()
            .is_some_and(|(t, _)| now.duration_since(*t) > WINDOW)
        {
            self.history.pop_front();
        }
        self.start = Some(now);
        self.frames = 0;
        true
    }

    pub fn draw(&self, fonts: &Fonts) -> tiny_skia::Pixmap {
        let mut c = Canvas::new(WIDTH, HEIGHT, 2);
        c.fill(
            &rounded(0., 0., WIDTH as f32, HEIGHT as f32, 10.),
            0x08142a,
            232,
        );
        let label = self
            .history
            .back()
            .map_or_else(|| "– FPS".into(), |(_, fps)| format!("{fps:.0} FPS"));
        c.label(&fonts.sans, &label, 12., 16., 18., PAPER);
        c.text(&fonts.sans, "Last 30 s", 181., 16., 13., MUTED, 0.);
        let peak = self.history.iter().map(|&(_, v)| v).fold(60., f32::max);
        let top = (peak / 30.).ceil() * 30.;
        for n in 0..=2 {
            let y = 82. - 24. * n as f32;
            c.text(
                &fonts.sans,
                &format!("{:.0}", top * n as f32 / 2.),
                19.,
                y,
                11.,
                MUTED,
                0.,
            );
            c.line(&[(36., y), (208., y)], 1., MUTED, 80);
        }
        if let Some(&(now, _)) = self.history.back() {
            let points: Vec<_> = self
                .history
                .iter()
                .map(|&(t, fps)| {
                    let age = now.duration_since(t).as_secs_f32() / WINDOW.as_secs_f32();
                    (208. - 172. * age, 82. - 48. * fps / top)
                })
                .collect();
            if points.len() > 1 {
                c.line(&points, 2., MINT, 255);
            }
            let &(x, y) = points.last().unwrap();
            c.dot(x, y, 2.5, MINT, 255);
        }
        c.img
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_frame_intervals_and_expires_by_wall_time() {
        let mut counter = Counter::default();
        let start = Instant::now();
        assert!(counter.frame(start));
        for i in 1..=25 {
            assert_eq!(
                counter.frame(start + Duration::from_millis(i * 10)),
                i == 25
            );
        }
        assert_eq!(counter.history[0].1, 100.);
        assert!(counter.frame(start + SAMPLE + WINDOW));
        assert_eq!(counter.history.len(), 2);
        assert!(counter.frame(start + SAMPLE * 2 + WINDOW));
        assert_eq!(counter.history.len(), 2);
        assert_eq!(counter.history[0].1, 1. / 30.);
        assert_eq!(counter.history[1].1, 4.);
    }
}
