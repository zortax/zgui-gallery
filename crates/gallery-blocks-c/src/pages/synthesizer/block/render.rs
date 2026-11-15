//! One frame of fake audio: the sounding voices through both oscillators, the filter, the
//! drive and the master, rendered over two cycles of the lowest note so the scope holds still.

use std::f64::consts::{FRAC_PI_4, SQRT_2};

use super::dsp::{self, Biquad};
use super::envelope::Adsr;
use super::kinds::{Dest, Source};
use super::param::{OscKnob, Param, Stage};
use super::patch::Patch;
use super::voice::Voice;

/// How many points the scope shows. Twice as many are rendered, so the filter has settled.
pub const POINTS: usize = 240;

pub struct Frame {
    pub samples: Vec<f32>,
    /// Root-mean-square level of the left and right output.
    pub rms: [f64; 2],
    /// The cutoff after the envelope and the matrix, in hertz.
    pub cutoff: f64,
}

/// What one frame is rendered from.
struct Render<'a> {
    patch: &'a Patch,
    /// The amp and filter envelopes.
    envs: [Adsr; 2],
    /// The LFO's value this frame, from −1 to 1.
    lfo: f64,
    /// Samples a second: the scope's points over two cycles of the lowest note.
    rate: f64,
    /// Seconds the engine has run, which drifts the unison voices against each other.
    clock: f64,
}

pub fn render(patch: &Patch, voices: &[Voice], clock: f64, lfo: f64) -> Frame {
    let lowest = voices.iter().map(|voice| voice.note).min().unwrap_or(60);
    let window = (2.0 / dsp::hertz(f64::from(lowest))).clamp(0.004, 0.04);
    let r = Render {
        patch,
        envs: envelopes(patch),
        lfo,
        rate: POINTS as f64 / window,
        clock,
    };
    let mut out = [vec![0.0; POINTS * 2], vec![0.0; POINTS * 2]];
    for voice in voices {
        for osc in (0..2).filter(|osc| patch.osc_on[*osc]) {
            r.oscillator(&mut out, voice, osc);
        }
    }
    r.output(out, voices.last())
}

impl Render<'_> {
    fn value(&self, param: Param) -> f64 {
        self.patch.value(param)
    }

    fn source(&self, voice: &Voice, source: Source) -> f64 {
        match source {
            Source::Lfo => self.lfo * self.value(Param::LfoAmount) / 100.0,
            Source::FilterEnv => voice.level(self.envs[1]).unwrap_or(0.0),
            Source::AmpEnv => voice.level(self.envs[0]).unwrap_or(0.0),
            Source::Velocity => voice.velocity,
            Source::Note => (f64::from(voice.note) - 60.0) / 24.0,
            Source::ModWheel => 0.0,
        }
    }

    /// How far the matrix moves a destination for a voice: each route's amount times its
    /// source, summed.
    fn modulation(&self, voice: &Voice, dest: Dest) -> f64 {
        let routes = self.patch.routes.iter().filter(|r| r.1 == dest);
        routes.map(|r| r.2 / 100.0 * self.source(voice, r.0)).sum()
    }

    /// Adds one oscillator of one voice, all its unison voices, to both sides.
    fn oscillator(&self, out: &mut [Vec<f64>; 2], voice: &Voice, osc: usize) {
        let k = |knob: OscKnob| self.value(Param::Osc(osc, knob));
        let [pitch, level] = [[Dest::PitchA, Dest::LevelA], [Dest::PitchB, Dest::LevelB]][osc];
        let amp = voice.level(self.envs[0]).unwrap_or(0.0) * (0.45 + 0.55 * voice.velocity);
        let level =
            (k(OscKnob::Level) / 100.0 + self.modulation(voice, level) * 0.5).clamp(0.0, 1.0);
        let note = f64::from(voice.note)
            + 12.0 * k(OscKnob::Octave)
            + k(OscKnob::Semi)
            + k(OscKnob::Fine) / 100.0
            + self.modulation(voice, pitch) * 12.0;
        let position = k(OscKnob::Position) / 255.0 + self.modulation(voice, Dest::Position) * 0.5;
        let pan = (k(OscKnob::Pan) / 50.0 + self.modulation(voice, Dest::Pan)).clamp(-1.0, 1.0);
        // Constant-power panning, unity at the centre.
        let angle = (pan + 1.0) * FRAC_PI_4;
        let gains = [angle.cos(), angle.sin()].map(|g| g * SQRT_2 * amp * level);
        let unison = k(OscKnob::Voices).max(1.0) as usize;
        let spread = k(OscKnob::Detune) / 100.0 * 0.5;
        let scale = 1.0 / (unison as f64).sqrt();
        for u in 0..unison {
            // From −1 to 1 across the unison voices, each detuned by as much of the spread.
            let offset = if unison == 1 {
                0.0
            } else {
                u as f64 / (unison - 1) as f64 * 2.0 - 1.0
            };
            let hz = dsp::hertz(note + offset * spread);
            let start = u as f64 * 0.618 * spread + (hz - dsp::hertz(note)) * self.clock;
            for i in 0..out[0].len() {
                let phase = start + hz * i as f64 / self.rate;
                let s = dsp::wave(self.patch.waves[osc], position, phase) * scale;
                out[0][i] += s * gains[0];
                out[1][i] += s * gains[1];
            }
        }
    }

    /// Filters both sides at the cutoff the newest voice has moved the filter to, drives and
    /// scales them, and measures what the scope shows.
    fn output(&self, mut out: [Vec<f64>; 2], newest: Option<&Voice>) -> Frame {
        let (mut cutoff, mut resonance) = (self.value(Param::Cutoff), self.value(Param::Resonance));
        if let Some(voice) = newest {
            let env = voice.level(self.envs[1]).unwrap_or(0.0) * self.value(Param::FilterEnv);
            let octaves = env / 100.0 * 6.0 + self.modulation(voice, Dest::Cutoff) * 4.0;
            cutoff = (cutoff * 2_f64.powf(octaves)).clamp(20.0, 20_000.0);
            resonance =
                (resonance + self.modulation(voice, Dest::Resonance) * 50.0).clamp(0.0, 100.0);
        }
        let drive = 1.0 + self.value(Param::Drive) / 100.0 * 4.0;
        let master = 10_f64.powf(self.value(Param::Master) / 20.0) * 0.5;
        let mut rms = [0.0; 2];
        for (side, channel) in out.iter_mut().enumerate() {
            let mut filter = Biquad::new(self.patch.filter, cutoff, dsp::q(resonance), self.rate);
            for sample in channel.iter_mut() {
                *sample = (filter.run(*sample) * drive * 0.6).tanh() * master;
            }
            let shown = &channel[POINTS..];
            rms[side] = (shown.iter().map(|s| s * s).sum::<f64>() / POINTS as f64).sqrt();
        }
        let samples = (POINTS..POINTS * 2)
            .map(|i| ((out[0][i] + out[1][i]) / 2.0) as f32)
            .collect();
        Frame {
            samples,
            rms,
            cutoff,
        }
    }
}

/// The two envelopes, read from a patch.
pub fn envelopes(patch: &Patch) -> [Adsr; 2] {
    [0, 1].map(|env| Adsr {
        attack: patch.value(Param::Env(env, Stage::Attack)),
        decay: patch.value(Param::Env(env, Stage::Decay)),
        sustain: patch.value(Param::Env(env, Stage::Sustain)) / 100.0,
        release: patch.value(Param::Env(env, Stage::Release)),
    })
}
