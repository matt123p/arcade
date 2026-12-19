//! One continuous stereo source for the whole arcade. A screen change
//! crossfades two playheads, so returning to a game resumes its arrangement.
mod scores;
mod synth;
use crate::storage;
use rodio::Source;
use std::{
    sync::{
        Arc,
        atomic::{AtomicU16, Ordering},
    },
    time::Duration,
};
use synth::{Player, RATE, Waves};

const FILE: &str = "music.txt";
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Theme {
    Launcher,
    Solitaire,
    Pocket,
    Nova,
    Acorn,
    Puddle,
    Sunset,
    Prism,
}
impl Theme {
    const ALL: [Self; 8] = [
        Self::Launcher,
        Self::Solitaire,
        Self::Pocket,
        Self::Nova,
        Self::Acorn,
        Self::Puddle,
        Self::Sunset,
        Self::Prism,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    Toggle,
    Lower,
    Raise,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    level: u8,
    muted: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            level: 60,
            muted: false,
        }
    }
}
impl Settings {
    pub fn load() -> Self {
        storage::save_path(FILE)
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| Self::decode(&s))
            .unwrap_or_default()
    }
    fn decode(text: &str) -> Option<Self> {
        let (level, muted) = text.trim().split_once(' ')?;
        let level: u8 = level.parse().ok()?;
        (level <= 100 && level > 0 && level.is_multiple_of(10)).then_some(Self {
            level,
            muted: muted.parse().ok()?,
        })
    }
    pub fn save(self) {
        if let Err(e) = storage::save(FILE, &format!("{} {}", self.level, self.muted)) {
            eprintln!("Could not save music volume: {e}");
        }
    }
    pub fn adjust(&mut self, change: Change) {
        match change {
            Change::Toggle => self.muted = !self.muted,
            Change::Lower if self.level == 10 => self.muted = true,
            Change::Lower if !self.muted => self.level -= 10,
            Change::Lower => {}
            Change::Raise => {
                self.level = (self.volume() + 10).min(100);
                self.muted = false;
            }
        }
    }
    pub fn volume(self) -> u8 {
        if self.muted { 0 } else { self.level }
    }
    pub fn label(self) -> String {
        if self.muted {
            "Off".into()
        } else {
            format!("{}%", self.level)
        }
    }
}

#[derive(Default, Clone)]
pub struct Control(Arc<AtomicU16>);
impl Control {
    pub fn set(&self, theme: Theme, level: u8) {
        // Publish track and volume together without blocking the audio thread.
        self.0.store(
            u16::from_le_bytes([theme as u8, level.min(100)]),
            Ordering::Relaxed,
        );
    }
}
pub struct Stream {
    control: Control,
    waves: Waves,
    players: [Player; Theme::ALL.len()],
    gains: [f32; Theme::ALL.len()],
    master: f32,
    right: Option<f32>,
}
impl Stream {
    pub fn new(control: Control) -> Self {
        Self {
            control,
            waves: Waves::new(),
            players: Theme::ALL.map(scores::compose),
            gains: [0.; Theme::ALL.len()],
            master: 0.,
            right: None,
        }
    }
    fn frame(&mut self) -> [f32; 2] {
        let [selected, level] = self.control.0.load(Ordering::Relaxed).to_le_bytes();
        let delta = 1. / (RATE as f32 * 0.08);
        self.master += (level as f32 / 100. - self.master).clamp(-delta, delta);
        if self.master == 0. {
            return [0.; 2];
        }
        let mut mix = [0.; 2];
        let fade = 1. / (RATE as f32 * 0.38);
        for (i, gain) in self.gains.iter_mut().enumerate() {
            if i == selected as usize {
                *gain = (*gain + fade).min(1.);
            } else {
                *gain = (*gain - fade).max(0.);
            }
            if *gain > 0. {
                let [l, r] = self.players[i].frame(&self.waves);
                mix[0] += l * *gain;
                mix[1] += r * *gain;
            }
        }
        mix.map(|v| (v * self.master).clamp(-0.52, 0.52))
    }
}
impl Iterator for Stream {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if let Some(r) = self.right.take() {
            return Some(r);
        }
        let [l, r] = self.frame();
        self.right = Some(r);
        Some(l)
    }
}
impl Source for Stream {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        RATE
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_limits_and_mute_restore() {
        let mut settings = Settings::decode("70 true\n").unwrap();
        assert_eq!(settings.volume(), 0);
        settings.adjust(Change::Toggle);
        assert_eq!(settings.volume(), 70);
        for _ in 0..12 {
            settings.adjust(Change::Raise);
        }
        assert_eq!(settings.volume(), 100);
        for _ in 0..12 {
            settings.adjust(Change::Lower);
        }
        assert_eq!(settings.volume(), 0);
        settings.adjust(Change::Toggle);
        assert_eq!(settings.volume(), 10);
        for invalid in ["0 false", "55 false", "110 false", "10", "bad data"] {
            assert!(Settings::decode(invalid).is_none());
        }
    }

    #[test]
    fn stereo_stream_crossfades_and_mutes() {
        let control = Control::default();
        let mut stream = Stream::new(control.clone());
        assert_eq!(stream.channels(), 2);
        assert_eq!(stream.sample_rate(), RATE);
        assert!(stream.by_ref().take(400).all(|x| x == 0.));
        control.set(Theme::Solitaire, 60);
        assert!(stream.by_ref().take(RATE as usize).any(|x| x.abs() > 0.005));
        control.set(Theme::Nova, 100);
        for _ in 0..RATE {
            stream.next().unwrap();
        }
        assert_eq!(stream.gains[Theme::Nova as usize], 1.);
        assert_eq!(stream.gains[Theme::Solitaire as usize], 0.);
        control.set(Theme::Nova, 0);
        for _ in 0..RATE / 4 {
            stream.next().unwrap();
        }
        assert!(stream.take(400).all(|x| x == 0.));
    }

    #[test]
    fn full_arrangements_have_headroom_and_repeat_smoothly() {
        let waves = Waves::new();
        for theme in Theme::ALL {
            let mut player = scores::compose(theme);
            let frames = player.frames();
            let mut energy = 0_f64;
            let mut peak = 0_f32;
            let mut last = [0.; 2];
            for _ in 0..frames {
                last = player.frame(&waves);
                for sample in last {
                    peak = peak.max(sample.abs());
                    energy += f64::from(sample).powi(2);
                }
            }
            let rms = (energy / f64::from(frames * 2)).sqrt();
            let first = player.frame(&waves);
            let jump = (first[0] - last[0]).abs().max((first[1] - last[1]).abs());
            println!("{theme:?} rms={rms:.4} peak={peak:.4} loop step={jump:.5}");
            assert!((0.022..0.055).contains(&rms), "{theme:?} rms={rms}");
            assert!(peak < 0.5, "{theme:?} peak={peak}");
            assert!(jump < 0.02, "{theme:?} jump={jump}");
        }
    }
}
