//! Stereo synthesis. Score construction happens on the main thread. Playback
//! uses a fixed voice budget and preallocated, tempo-synchronised delay lines.
use std::f32::consts::TAU;
pub const RATE: u32 = 44100;
const HZ: f32 = RATE as f32;
const TABLE: usize = 2048;
const VOICES: usize = 48;

pub struct Waves {
    sine: Vec<f32>,
    saw: Vec<f32>,
    pulse: Vec<f32>,
}
impl Waves {
    pub fn new() -> Self {
        let make = |wave: fn(f32) -> f32| {
            (0..TABLE)
                .map(|i| wave(TAU * i as f32 / TABLE as f32))
                .collect()
        };
        Self {
            sine: make(f32::sin),
            saw: make(|x| {
                (1..=12)
                    .map(|k| (k as f32 * x).sin() / k as f32)
                    .sum::<f32>()
                    * 0.61
            }),
            pulse: make(|x| {
                (1..=13)
                    .step_by(2)
                    .map(|k| (k as f32 * x).sin() / k as f32)
                    .sum::<f32>()
                    * 1.03
            }),
        }
    }
}
fn sample(w: &[f32], phase: f32) -> f32 {
    let p = phase * TABLE as f32;
    let i = p as usize;
    let a = w[i & (TABLE - 1)];
    a + (w[(i + 1) & (TABLE - 1)] - a) * (p - i as f32)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Piano,
    Keys,
    Bell,
    Flute,
    Marimba,
    Pluck,
    Pad,
    Pulse,
    Lead,
    Brass,
    Bass,
    Kick,
    Snare,
    Hat,
    Rim,
}
use Tone::*;

#[derive(Clone, Copy)]
struct Voice {
    tone: Tone,
    phase: f32,
    second: f32,
    step: f32,
    left: f32,
    right: f32,
    attack: f32,
    fade: f32,
    decay: f32,
    amp: f32,
    age: u32,
    frames: u32,
    noise: u32,
    last: f32,
}
impl Voice {
    fn new(tone: Tone, note: u8, seconds: f32, volume: f32, pan: f32) -> Self {
        // Attack, release and exponential decay time, in seconds.
        let (attack, release, tau) = match tone {
            Piano => (0.006, 0.39, 0.85),
            Keys => (0.009, 0.24, 0.72),
            Bell => (0.004, 0.44, 0.49),
            Flute => (0.038, 0.085, 1.55),
            Marimba => (0.002, 0.12, 0.155),
            Pluck => (0.003, 0.09, 0.12),
            Pad => (0.145, 0.34, 3.8),
            Pulse => (0.005, 0.033, 0.38),
            Lead => (0.009, 0.08, 0.75),
            Brass => (0.018, 0.06, 0.28),
            Bass => (0.006, 0.044, 0.52),
            Kick => (0.002, 0.02, 0.076),
            Snare => (0.002, 0.03, 0.062),
            Hat => (0.001, 0.012, 0.024),
            Rim => (0.001, 0.025, 0.025),
        };
        let freq = 440. * 2_f32.powf((note as f32 - 69.) / 12.);
        Self {
            tone,
            phase: 0.,
            second: 0.,
            step: freq / HZ,
            left: volume * (1. - pan).sqrt(),
            right: volume * (1. + pan).sqrt(),
            attack: 1. / (HZ * attack),
            fade: 1. / (HZ * release),
            decay: (-1. / (HZ * tau)).exp(),
            amp: 1.,
            age: 0,
            frames: ((seconds + release) * HZ) as u32,
            noise: 0x8ceab239,
            last: 0.,
        }
    }
    fn noise(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        let v = self.noise as i32 as f32 / i32::MAX as f32;
        let high = v - self.last;
        self.last = v;
        high
    }
    fn next(&mut self, w: &Waves) -> f32 {
        let x = self.phase;
        let s = |p| sample(&w.sine, p);
        let a = self.amp;
        let t = self.age as f32 / HZ;
        let mut step = self.step;
        let wave = match self.tone {
            Piano => {
                0.67 * s(x)
                    + 0.21 * s(2. * x)
                    + a * (0.12 * s(3. * x + 0.87 * t) + 0.09 * s(4. * x + 1.39 * t))
            }
            Keys => s(1. + x + 0.135 * a * s(x * 2.)) * 0.85,
            Bell => 0.73 * s(x) + 0.23 * a * s(3. * x + 1.9 * t) + 0.11 * a * s(5. * x + 4. * t),
            Flute => {
                step *= 1. + 0.0045 * s(t * 5.35) * (t * 4.).min(1.);
                0.83 * s(x) + 0.12 * s(x * 2.) + 0.05 * s(x * 3.)
            }
            Marimba => s(x) * 0.81 + a * a * (0.27 * s(4. * x + 3.5 * t) + 0.12 * s(7. * x)),
            Pluck => 0.69 * s(x) + 0.35 * a * sample(&w.saw, x),
            Pad => 0.58 * s(x) + 0.39 * s(self.second) + 0.12 * s(2. * x),
            Pulse => 0.62 * sample(&w.pulse, x) + 0.21 * s(x),
            Lead => 0.42 * sample(&w.saw, x) + 0.38 * sample(&w.saw, self.second) + 0.30 * s(x),
            Brass => 0.5 * sample(&w.pulse, x) + 0.37 * s(2. * self.second) + 0.16 * s(x),
            Bass => 0.75 * s(x) + 0.22 * s(2. * x) + 0.13 * a * sample(&w.saw, x),
            Kick => {
                step = (49. + 122. * a.powi(6)) / HZ;
                s(x)
            }
            Snare => 0.56 * self.noise() + 0.43 * s(x) * a,
            Hat => self.noise() * 0.58,
            Rim => 0.66 * s(x) + 0.25 * s(x * 2.0) + 0.19 * self.noise(),
        };
        self.phase += step;
        self.phase -= self.phase.floor();
        self.second += step * 1.006;
        self.second -= self.second.floor();
        let env = (self.age as f32 * self.attack).min(1.)
            * ((self.frames - self.age) as f32 * self.fade).min(1.);
        self.age += 1;
        self.amp *= self.decay;
        wave * a * env
    }
}

struct Event {
    at: u32,
    voice: Voice,
}
pub struct Score {
    events: Vec<Event>,
    length: u32,
    step: f32,
    swing: f32,
}
impl Score {
    pub fn new(bpm: f32, beats: u32, bars: u32, swing: f32) -> Self {
        let step = HZ * 15. / bpm;
        Self {
            events: vec![],
            length: (step * (beats * 4 * bars) as f32).round() as u32,
            step,
            swing,
        }
    }
    // One score tick is a sixteenth. Move offbeat eighths later for swing.
    fn time(&self, tick: u32) -> f32 {
        (tick as f32 + self.swing * [0., 0.5, 1., 0.5][tick as usize % 4]) * self.step
    }
    pub fn note(&mut self, tick: u32, tone: Tone, note: u8, duration: u32, volume: f32, pan: f32) {
        let start = self.time(tick);
        let seconds = (self.time(tick + duration) - start) / HZ;
        let voice = Voice::new(tone, note, seconds, volume, pan);
        self.events.push(Event {
            at: start.round() as u32,
            voice,
        });
    }
    pub fn build(mut self, level: f32, echo: f32) -> Player {
        self.events.sort_by_key(|e| e.at);
        let delay = vec![[0.; 2]; (self.step * 3.) as usize];
        Player {
            score: self,
            level,
            echo,
            delay,
            head: 0,
            cursor: 0,
            event: 0,
            voices: Vec::with_capacity(VOICES),
        }
    }
}
pub struct Player {
    score: Score,
    level: f32,
    echo: f32,
    delay: Vec<[f32; 2]>,
    head: usize,
    cursor: u32,
    event: usize,
    voices: Vec<Voice>,
}
impl Player {
    pub fn frame(&mut self, waves: &Waves) -> [f32; 2] {
        while let Some(e) = self.score.events.get(self.event)
            && e.at == self.cursor
        {
            debug_assert!(self.voices.len() < VOICES);
            if self.voices.len() < VOICES {
                self.voices.push(e.voice);
            }
            self.event += 1;
        }
        let mut l = 0.;
        let mut r = 0.;
        let mut send = [0.; 2];
        self.voices.retain_mut(|v| {
            let x = v.next(waves);
            let (a, b) = (x * v.left, x * v.right);
            l += a;
            r += b;
            if !matches!(v.tone, Kick | Bass | Snare | Hat | Rim) {
                send[0] += a;
                send[1] += b;
            }
            v.age < v.frames
        });
        let [dl, dr] = self.delay[self.head];
        self.delay[self.head] = [send[1] + dr * 0.29, send[0] + dl * 0.29];
        self.head = (self.head + 1) % self.delay.len();
        self.cursor += 1;
        if self.cursor == self.score.length {
            // Let notes and echo tails ring through the downbeat of the repeat.
            self.cursor = 0;
            self.event = 0;
        }
        [
            (l + dl * self.echo) * self.level,
            (r + dr * self.echo) * self.level,
        ]
    }
    #[cfg(test)]
    pub fn frames(&self) -> u32 {
        self.score.length
    }
}
