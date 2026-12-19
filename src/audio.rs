use crate::music;
use crate::solitaire::play::Sound;
use rodio::{OutputStream, OutputStreamHandle, Sink, Source, buffer::SamplesBuffer};

pub struct Audio {
    _stream: OutputStream,
    out: OutputStreamHandle,
    motor: Sink,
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
        let music = music::Control::default();
        if let Err(e) = out.play_raw(music::Stream::new(music.clone())) {
            eprintln!("Music output unavailable: {e}");
        }
        Some(Self {
            music,
            motor,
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

    pub fn race(&self, cue: crate::racing::Cue) {
        use crate::racing::Cue::*;
        let (freq, end, length) = match cue {
            Tick => (440., 440., 0.10),
            Go => (880., 880., 0.35),
            Boost => (180., 890., 0.22),
            Bump => (170., 54., 0.12),
            Bell => (1320., 1320., 0.14),
            Spring => (255., 1210., 0.19),
            Boing => (880., 115., 0.36),
            Lap => (659., 988., 0.30),
            Finish => {
                self.play(Sound::Win);
                return;
            }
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
