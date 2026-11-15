//! The envelopes' shape, shared by the engine, which follows it in time, and the editor, which
//! draws it. Times are milliseconds; levels and positions run from 0 to 1.

use super::param::{Param, Stage};
use super::sound::Sound;

/// The share of the editor's width each timed stage can take at its longest: attack, decay and
/// release. The sustain is drawn as a flat run of [`HOLD`] between decay and release.
pub const SPAN: [f64; 3] = [0.27, 0.27, 0.3];
pub const HOLD: f64 = 0.16;

/// One envelope's settings.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Adsr {
    pub attack: f64,
    pub decay: f64,
    pub sustain: f64,
    pub release: f64,
}

/// Where the corners of an envelope fall across the editor, as fractions of its width.
#[derive(Copy, Clone, Debug)]
pub struct Corners {
    /// The end of the attack, at full level.
    pub peak: f64,
    /// The end of the decay, at the sustain level.
    pub knee: f64,
    /// Where the release starts.
    pub hold: f64,
    /// Where the release reaches silence.
    pub end: f64,
}

impl Adsr {
    /// Reads envelope `env` (0 amp, 1 filter) from the sound, tracking it.
    pub fn of(sound: Sound, env: usize) -> Self {
        Self {
            attack: sound.get(Param::Env(env, Stage::Attack)),
            decay: sound.get(Param::Env(env, Stage::Decay)),
            sustain: sound.get(Param::Env(env, Stage::Sustain)) / 100.0,
            release: sound.get(Param::Env(env, Stage::Release)),
        }
    }

    pub fn corners(self) -> Corners {
        let peak = SPAN[0] * width(Stage::Attack, self.attack);
        let knee = peak + SPAN[1] * width(Stage::Decay, self.decay);
        let hold = knee + HOLD;
        Corners {
            peak,
            knee,
            hold,
            end: hold + SPAN[2] * width(Stage::Release, self.release),
        }
    }

    /// The level `held` seconds after the note started, while it is still held.
    pub fn held(self, held: f64) -> f64 {
        let ms = held * 1_000.0;
        if ms < self.attack {
            rise(ms / self.attack)
        } else if ms < self.attack + self.decay {
            self.sustain + (1.0 - self.sustain) * fall((ms - self.attack) / self.decay)
        } else {
            self.sustain
        }
    }

    /// The level `since` seconds after release, from the level the note had then. `None` once
    /// the note has died away.
    pub fn released(self, since: f64, from: f64) -> Option<f64> {
        let u = since * 1_000.0 / self.release;
        (u < 1.0).then(|| from * fall(u))
    }

    /// Where a sounding note is along the drawn envelope, for the moving dot. While the note is
    /// held past its decay, the dot runs along the sustain over two seconds and waits there.
    pub fn head(self, held: f64, release: Option<(f64, f64)>) -> Option<(f64, f64)> {
        let c = self.corners();
        if let Some((since, from)) = release {
            let u = since * 1_000.0 / self.release;
            return (u < 1.0).then(|| (c.hold + (c.end - c.hold) * u, from * fall(u)));
        }
        let ms = held * 1_000.0;
        Some(if ms < self.attack {
            let u = ms / self.attack;
            (c.peak * u, rise(u))
        } else if ms < self.attack + self.decay {
            let u = (ms - self.attack) / self.decay;
            (c.peak + (c.knee - c.peak) * u, self.held(held))
        } else {
            let u = ((ms - self.attack - self.decay) / 2_000.0).min(1.0);
            (c.knee + HOLD * u, self.sustain)
        })
    }
}

/// The attack's curve: quick at first, like a charging capacitor.
pub fn rise(u: f64) -> f64 {
    1.0 - (1.0 - u.clamp(0.0, 1.0)).powi(2)
}

/// The decay's and release's curve, from 1 down to 0.
pub fn fall(u: f64) -> f64 {
    (1.0 - u.clamp(0.0, 1.0)).powi(3)
}

/// How much of its span a stage takes for a time, on a log-like scale, so a 5 ms attack and a
/// 5 s pad are both visible.
pub fn width(stage: Stage, ms: f64) -> f64 {
    let max = Param::Env(0, stage).spec().max;
    ((1.0 + ms / 10.0).ln() / (1.0 + max / 10.0).ln()).clamp(0.0, 1.0)
}

/// The time a stage takes when it spans `share` of its span: [`width`] backwards.
pub fn time(stage: Stage, share: f64) -> f64 {
    let max = Param::Env(0, stage).spec().max;
    10.0 * ((1.0 + max / 10.0).powf(share.clamp(0.0, 1.0)) - 1.0)
}
