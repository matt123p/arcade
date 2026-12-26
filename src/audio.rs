use crate::music;
use crate::solitaire::play::Sound;
use rodio::{OutputStream, OutputStreamHandle, buffer::SamplesBuffer};

pub struct Audio {
    _stream: OutputStream,
    out: OutputStreamHandle,
    pub music: music::Control,
}

impl Audio {
    pub fn open() -> Option<Self> {
        let (stream, out) = OutputStream::try_default()
            .inspect_err(|e| eprintln!("Audio output unavailable: {e}"))
            .ok()?;
        let music = music::Control::default();
        if let Err(e) = out.play_raw(music::Stream::new(music.clone())) {
            eprintln!("Music output unavailable: {e}");
        }
        Some(Self {
            music,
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
    pub fn pinball_sample(&self, stereo: Vec<f32>) {
        let _ = self.out.play_raw(SamplesBuffer::new(2, 24000, stereo));
    }

    // Two detuned resonances over a short solenoid impact. Vary the
    // resonator pitch with the cabinet and keep the impact transient brief.
    pub fn pinball_hit(&self, frequency: f32, table: usize) {
        let f = frequency * (0.92 + table as f32 * 0.018);
        let samples = (0..9702)
            .map(|i| {
                let t = i as f32 / 44100.;
                let angle = t * std::f32::consts::TAU * f;
                let strike = (fastrand::f32() - 0.5) * 0.21 * (-250. * t).exp();
                let ring = (angle.sin() + 0.42 * (angle * 2.37).sin()) * 0.09 * (-21. * t).exp();
                let thump = (t * 590.).sin() * 0.12 * (-46. * t).exp();
                strike + ring + thump
            })
            .collect::<Vec<_>>();
        let _ = self.out.play_raw(SamplesBuffer::new(1, 44100, samples));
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
