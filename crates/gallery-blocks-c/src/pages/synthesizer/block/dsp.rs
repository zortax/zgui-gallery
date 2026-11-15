//! The arithmetic of a sound: oscillator shapes, the LFO, the filter's response and a biquad.
//! Nothing here touches the UI; the previews and the engine both call it.

use std::f64::consts::{PI, TAU};

use super::kinds::{FilterType, LfoShape, Wave};

/// One sample of a waveform at `phase` (cycles; only the fraction counts), from −1 to 1.
/// `position` (0 to 1) morphs the wavetable through sine, triangle, saw, square and a narrow
/// pulse.
pub fn wave(shape: Wave, position: f64, phase: f64) -> f64 {
    let p = phase.rem_euclid(1.0);
    match shape {
        Wave::Sine => (TAU * p).sin(),
        Wave::Saw => 1.0 - 2.0 * p,
        Wave::Square => pulse(p, 0.5),
        Wave::Triangle => 1.0 - 4.0 * (p - 0.5).abs(),
        Wave::Wavetable => {
            let frames = [
                (TAU * p).sin(),
                wave(Wave::Triangle, 0.0, p),
                wave(Wave::Saw, 0.0, p),
                pulse(p, 0.5),
                pulse(p, 0.2),
            ];
            let at = position.clamp(0.0, 1.0) * (frames.len() - 1) as f64;
            let low = (at.floor() as usize).min(frames.len() - 2);
            let mix = at - low as f64;
            frames[low] * (1.0 - mix) + frames[low + 1] * mix
        }
    }
}

fn pulse(p: f64, width: f64) -> f64 {
    if p < width { 1.0 } else { -1.0 }
}

/// The LFO at `phase` (cycles), from −1 to 1. The random shape holds a new value each quarter
/// of a cycle.
pub fn lfo(shape: LfoShape, phase: f64) -> f64 {
    match shape {
        LfoShape::Sine => wave(Wave::Sine, 0.0, phase),
        LfoShape::Triangle => wave(Wave::Triangle, 0.0, phase + 0.25),
        LfoShape::Saw => wave(Wave::Saw, 0.0, phase),
        LfoShape::Square => wave(Wave::Square, 0.0, phase),
        LfoShape::Random => {
            let step = (phase * 4.0).floor() as i64 as u64;
            let mut x = step.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x5851_f42d;
            x ^= x >> 29;
            x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
            x ^= x >> 32;
            (x % 2_001) as f64 / 1_000.0 - 1.0
        }
    }
}

/// The resonance knob (0 to 100) as the filter's Q.
pub fn q(resonance: f64) -> f64 {
    0.6 + (resonance / 100.0).powi(2) * 11.4
}

/// The filter's gain at `hz`, in dB, for a two-pole filter at `cutoff`.
pub fn response(kind: FilterType, cutoff: f64, resonance: f64, hz: f64) -> f64 {
    let r = hz / cutoff;
    let q = q(resonance);
    let denominator = ((1.0 - r * r).powi(2) + (r / q).powi(2)).sqrt();
    let gain = match kind {
        FilterType::LowPass => 1.0 / denominator,
        FilterType::HighPass => r * r / denominator,
        FilterType::BandPass => (r / q) / denominator,
    };
    20.0 * gain.max(1e-6).log10()
}

/// The frequency at a point across a log axis from 20 Hz to 20 kHz.
pub fn frequency_at(x: f64) -> f64 {
    20.0 * 1_000_f64.powf(x)
}

/// A point across the same axis.
pub fn frequency_x(hz: f64) -> f64 {
    ((hz / 20.0).ln() / 1_000_f64.ln()).clamp(0.0, 1.0)
}

/// A two-pole filter, after Robert Bristow-Johnson's cookbook.
pub struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    x: [f64; 2],
    y: [f64; 2],
}

impl Biquad {
    pub fn new(kind: FilterType, cutoff: f64, q: f64, rate: f64) -> Self {
        let w = 2.0 * PI * (cutoff / rate).clamp(0.0005, 0.45);
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * q);
        let b = match kind {
            FilterType::LowPass => [(1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0],
            FilterType::HighPass => [(1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0],
            FilterType::BandPass => [alpha, 0.0, -alpha],
        };
        let a0 = 1.0 + alpha;
        Self {
            b: b.map(|b| b / a0),
            a: [-2.0 * cos / a0, (1.0 - alpha) / a0],
            x: [0.0; 2],
            y: [0.0; 2],
        }
    }

    pub fn run(&mut self, input: f64) -> f64 {
        let out = self.b[0] * input + self.b[1] * self.x[0] + self.b[2] * self.x[1]
            - self.a[0] * self.y[0]
            - self.a[1] * self.y[1];
        self.x = [input, self.x[0]];
        self.y = [out, self.y[0]];
        out
    }
}

/// A note's frequency, from its MIDI number and an offset in semitones.
pub fn hertz(note: f64) -> f64 {
    440.0 * 2_f64.powf((note - 69.0) / 12.0)
}

/// How tall the LFO is drawn for its amount knob, as a share of its preview's half-height.
pub fn lfo_depth(amount: f64) -> f64 {
    0.15 + 0.85 * amount / 100.0
}
