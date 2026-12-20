//! A 46 ms Hann window every 11.6 ms. The audio thread owns all FFT scratch
//! space. The renderer reads the last envelopes without locking the mixer.
use super::RATE;
use glam::Vec2;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const N: usize = 2048;
pub(super) const HOP: usize = N / 4;
const DT: f32 = HOP as f32 / RATE as f32;
// FFT bin boundaries, from 43 Hz to 16 kHz.
const EDGES: [usize; 13] = [2, 4, 6, 9, 14, 22, 35, 56, 89, 141, 224, 355, 744];

#[derive(Default, Clone, Copy)]
pub struct Spectrum {
    pub bands: [f32; 12],
    pub beat: f32,
}

// A slightly newer group of bars during a concurrent read is harmless.
// Use 32-bit stores throughout, including on wasm32.
#[derive(Default)]
pub(super) struct Meter([AtomicU32; 4]);
impl Meter {
    fn write(&self, s: Spectrum) {
        for (i, group) in s.bands.as_chunks::<4>().0.iter().enumerate() {
            let bytes = group.map(|b| (b * 255.).round() as u8);
            self.0[i].store(u32::from_le_bytes(bytes), Relaxed);
        }
        self.0[3].store(s.beat.to_bits(), Relaxed);
    }

    pub fn read(&self) -> Spectrum {
        let mut s = Spectrum::default();
        for (i, group) in s.bands.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let bytes = self.0[i].load(Relaxed).to_le_bytes();
            *group = bytes.map(|n| n as f32 / 255.);
        }
        s.beat = f32::from_bits(self.0[3].load(Relaxed));
        s
    }
}

pub(super) struct Analyzer {
    ring: Vec<f32>,
    cursor: usize,
    window: Vec<f32>,
    roots: Vec<Vec2>,
    bins: Vec<Vec2>,
    previous: [f32; 12],
    average: f32,
    cooldown: f32,
    output: Spectrum,
}

impl Analyzer {
    pub fn new() -> Self {
        let angle = std::f32::consts::TAU / N as f32;
        Self {
            ring: vec![0.; N],
            cursor: 0,
            window: (0..N)
                .map(|i| 0.5 - 0.5 * (angle * i as f32).cos())
                .collect(),
            roots: (0..N / 2)
                .map(|i| Vec2::from_angle(-angle * i as f32))
                .collect(),
            bins: vec![Vec2::ZERO; N],
            previous: [0.; 12],
            average: 0.,
            cooldown: 0.,
            output: Spectrum::default(),
        }
    }
    pub fn clear(&mut self, meter: &Meter) {
        self.ring.fill(0.);
        self.cursor = 0;
        self.previous.fill(0.);
        self.average = 0.;
        self.cooldown = 0.;
        self.output = Spectrum::default();
        meter.write(self.output);
    }

    pub fn push(&mut self, sample: f32, meter: &Meter) {
        self.ring[self.cursor] = sample;
        self.cursor = (self.cursor + 1) % N;
        if self.cursor.is_multiple_of(HOP) {
            self.fft();
            self.update();
            meter.write(self.output);
        }
    }

    // In-place radix-2 FFT. Vec2::rotate multiplies complex numbers.
    fn fft(&mut self) {
        for i in 0..N {
            let j = i.reverse_bits() >> (usize::BITS - N.ilog2());
            self.bins[j] = Vec2::new(self.ring[(i + self.cursor) % N] * self.window[i], 0.);
        }
        let mut half = 1;
        while half < N {
            let stride = N / (2 * half);
            for section in self.bins.chunks_exact_mut(2 * half) {
                let (even, odd) = section.split_at_mut(half);
                for j in 0..half {
                    let rotated = self.roots[j * stride].rotate(odd[j]);
                    odd[j] = even[j] - rotated;
                    even[j] += rotated;
                }
            }
            half *= 2;
        }
    }

    fn update(&mut self) {
        let mut flux = 0.;
        for (i, edge) in EDGES.windows(2).enumerate() {
            let power: f32 = self.bins[edge[0]..edge[1]]
                .iter()
                .map(|c| c.length_squared())
                .sum();
            // Compensate the Hann window and compress the range of quiet details.
            let amplitude = power.sqrt() * (4. / N as f32);
            let level = (amplitude * (7. + i as f32 * 0.67)).sqrt().min(1.);
            // Positive spectral flux emphasises kicks and snares over sustained notes.
            let weight = if i < 3 {
                1.7
            } else if i < 8 {
                0.7
            } else {
                0.25
            };
            flux += (level - self.previous[i]).max(0.) * weight;
            self.previous[i] = level;
            let band = &mut self.output.bands[i];
            *band += (level - *band) * if level > *band { 0.61 } else { 0.12 };
        }
        self.cooldown -= DT;
        if self.cooldown <= 0. && flux > self.average * 2.05 + 0.16 {
            self.output.beat = 1.;
            self.cooldown = 0.23;
        } else {
            self.output.beat *= 0.925;
        }
        self.average += (flux - self.average) * 0.035;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tones_land_in_the_right_bands_and_sustain_does_not_retrigger() {
        for (bin, expected) in [(7, 2), (24, 5), (300, 10)] {
            let mut analyzer = Analyzer::new();
            let meter = Meter::default();
            for i in 0..N * 20 {
                let phase = std::f32::consts::TAU * (i * bin % N) as f32 / N as f32;
                analyzer.push(phase.sin() * 0.03, &meter);
            }
            let s = meter.read();
            assert!(s.bands[expected] > 0.4);
            assert!(
                s.bands
                    .iter()
                    .enumerate()
                    .all(|(i, &v)| i == expected || v < 0.03)
            );
            assert!(s.beat < 0.01);
        }
    }

    #[test]
    fn pulses_are_detected_once_each_and_decay_to_silence() {
        let mut analyzer = Analyzer::new();
        let meter = Meter::default();
        let mut beats = 0;
        for i in 0..RATE as usize * 3 {
            let phase = i % (RATE as usize / 2);
            let sample = if phase < 4400 {
                0.09 * (i as f32 * 0.013).sin()
            } else {
                0.
            };
            analyzer.push(sample, &meter);
            if (i + 1) % HOP == 0 && meter.read().beat == 1. {
                beats += 1;
            }
        }
        assert_eq!(beats, 6);
        assert!(meter.read().bands.iter().all(|&b| b < 0.02));
    }
}
