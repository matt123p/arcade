use crate::music;
use crate::solitaire::play::Sound;
use rodio::{OutputStream, OutputStreamHandle, Sink, Source, buffer::SamplesBuffer};

pub struct Audio {
    _stream: OutputStream,
    out: OutputStreamHandle,
    motor: Sink,
    crowd: Sink,
    pub music: music::Control,
}

impl Audio {
    pub fn open() -> Option<Self> {
        let (stream, out) = OutputStream::try_default()
            .inspect_err(|e| eprintln!("Audio output unavailable: {e}"))
            .ok()?;
        // Six complete motor cycles. Vary the playback rate as the toys accelerate.
        let motor = Sink::try_new(&out).ok()?;
        motor.pause();
        let samples = (0..4410)
            .map(|i| {
                let phase = i as f32 * std::f32::consts::TAU * 6. / 4410.;
                phase.sin() * 0.034 + (phase * 2.).sin() * 0.018 + (phase * 5.).sin() * 0.007
            })
            .collect::<Vec<_>>();
        motor.append(SamplesBuffer::new(1, 44100, samples).repeat_infinite());
        let crowd = Sink::try_new(&out).ok()?;
        crowd.pause();
        crowd.append(SamplesBuffer::new(1, CROWD_RATE, crowd_loop()).repeat_infinite());
        let music = music::Control::default();
        if let Err(e) = out.play_raw(music::Stream::new(music.clone())) {
            eprintln!("Music output unavailable: {e}");
        }
        Some(Self {
            music,
            motor,
            crowd,
            _stream: stream,
            out,
        })
    }

    pub fn play(&self, sound: Sound) {
        let mut samples = vec![
            0.;
            match sound {
                Sound::Win => 53000,
                Sound::Home(_) => 16000,
                _ => 4900,
            }
        ];
        let mut previous = 0.;
        for (i, v) in samples.iter_mut().enumerate() {
            let t = i as f32 / 44100.;
            let sine = |freq: f32, t: f32| (t * std::f32::consts::TAU * freq).sin();
            let bell = |freq: f32, t: f32| {
                if t < 0. {
                    return 0.;
                }
                (sine(freq, t) + 0.25 * sine(freq * 2.01, t))
                    * (t * 300.).min(1.)
                    * (-12. * t).exp()
                    * 0.085
            };
            *v = match sound {
                Sound::Deal | Sound::Slide => {
                    let noise = fastrand::f32() - 0.5;
                    let a = if matches!(sound, Sound::Deal) {
                        1.
                    } else {
                        0.7
                    };
                    let v = (noise - previous) * 0.08 * a * (t * 110.).min(1.) * (-38. * t).exp();
                    previous = noise;
                    v + 0.045 * sine(180. * a, t) * (-65. * t).exp()
                }
                Sound::Invalid => sine(120., t) * 0.045 * (-35. * t).exp(),
                Sound::Home(n) => bell([523., 587., 659., 784., 880.][(n - 1) % 5], t),
                Sound::Win => [523., 659., 784., 1046., 1318., 1568.]
                    .into_iter()
                    .enumerate()
                    .map(|(i, f)| bell(f, t - i as f32 * 0.11))
                    .sum(),
            }
        }
        let _ = self.out.play_raw(SamplesBuffer::new(1, 44100, samples));
    }
}

impl Audio {
    pub fn engine(&self, speed: f32) {
        if speed < 4. {
            if !self.motor.is_paused() {
                self.motor.pause();
            }
        } else {
            self.motor.set_speed(0.8 + speed / 195.);
            if self.motor.is_paused() {
                self.motor.play();
            }
        }
    }

    pub fn crowd(&self, volume: f32) {
        if volume > 0. {
            self.crowd.set_volume(volume);
            if self.crowd.is_paused() {
                self.crowd.play();
            }
        } else if !self.crowd.is_paused() {
            self.crowd.pause();
        }
    }

    pub fn race(&self, cue: crate::racing::Cue) {
        use crate::racing::Cue::*;
        let (freq, end, length) = match cue {
            Tick => (440., 440., 0.10),
            Jump => (310., 710., 0.24),
            Go => (880., 880., 0.35),
            Boost => (180., 890., 0.22),
            Bump => (170., 54., 0.12),
            Bell => (1320., 1320., 0.14),
            Spring => (255., 1210., 0.19),
            Boing => (880., 115., 0.36),
            Lap => (659., 988., 0.30),
            Finish => (622., 1244., 0.34),
        };
        self.sweep(freq, end, length);
    }

    pub fn sweep(&self, freq: f32, end: f32, length: f32) {
        let samples = (0..(44100. * length) as usize)
            .map(|i| {
                let t = i as f32 / 44100.;
                let pitch = freq + (end - freq) * 0.5 * t / length;
                (t * pitch * std::f32::consts::TAU).sin()
                    * 0.095
                    * (t * 260.).min(1.)
                    * (1. - t / length)
            })
            .collect::<Vec<_>>();
        let _ = self.out.play_raw(SamplesBuffer::new(1, 44100, samples));
    }
}

const CROWD_RATE: u32 = 22050;

// A bed of voices with individual rising calls and bursts of applause.
// Wrap each sound at the loop boundary so there is no collective breath.
fn crowd_loop() -> Vec<f32> {
    use std::f32::consts::{PI, TAU};
    let mut rng = fastrand::Rng::with_seed(713);
    let rate = CROWD_RATE as f32;
    let len = CROWD_RATE as usize * 6;
    let mut mix = vec![0.; len];
    for voice in 0..156 {
        let start = rng.usize(..len);
        let call = voice % 13 == 0;
        let pitch = if call { 445. } else { 179. } + 256. * rng.f32();
        let length = (rate * (0.46 + 0.86 * rng.f32())) as usize;
        let mut phase = 0.;
        for i in 0..length {
            let u = i as f32 / length as f32;
            let swell = (u * PI).sin();
            let rise = (if call { 0.58 } else { 0.23 }) * swell;
            phase += TAU * pitch * (1. + rise + 0.06 * rng.f32()) / rate;
            let tone = phase.sin() + 0.47 * (2. * phase).sin() + 0.21 * (3. * phase).sin();
            mix[(start + i) % len] += tone * swell * if call { 0.009 } else { 0.005 };
        }
    }
    for _ in 0..1150 {
        let start = rng.usize(..len);
        let gain = 0.005 + rng.f32().powi(4) * 0.024;
        let mut noise = 0.;
        for i in 0..1100 {
            noise = noise * 0.58 + rng.f32() - 0.5;
            mix[(start + i) % len] += noise * gain * (1. - i as f32 / 1100.).powi(4);
        }
    }
    mix
}

#[test]
fn crowd_loop_leaves_headroom_for_the_engine_and_music() {
    let samples = crowd_loop();
    let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
    assert!((0.01..0.04).contains(&rms));
    assert!(samples.iter().all(|s| s.abs() < 0.16));
}
