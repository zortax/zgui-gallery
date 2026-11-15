//! Every continuous parameter of the synth: its range, its default, how a knob's travel maps
//! onto it and how its readout reads. The patch keeps one value per parameter, indexed by
//! [`Param::index`].

/// An oscillator's knobs.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum OscKnob {
    Octave,
    Semi,
    Fine,
    Level,
    Pan,
    Voices,
    Detune,
    Position,
}

impl OscKnob {
    pub const ALL: [OscKnob; 8] = [
        OscKnob::Octave,
        OscKnob::Semi,
        OscKnob::Fine,
        OscKnob::Level,
        OscKnob::Pan,
        OscKnob::Voices,
        OscKnob::Detune,
        OscKnob::Position,
    ];
}

/// The four stages of an envelope.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Stage {
    Attack,
    Decay,
    Sustain,
    Release,
}

impl Stage {
    pub const ALL: [Stage; 4] = [Stage::Attack, Stage::Decay, Stage::Sustain, Stage::Release];
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Param {
    /// One of the two oscillators' knobs.
    Osc(usize, OscKnob),
    Cutoff,
    Resonance,
    Drive,
    /// How far the filter envelope moves the cutoff, from −100 % to +100 %.
    FilterEnv,
    /// A stage of the amp (0) or the filter (1) envelope.
    Env(usize, Stage),
    LfoRate,
    LfoAmount,
    /// One of the two knobs of the chorus (0), the delay (1) or the reverb (2).
    Fx(usize, usize),
    Master,
}

/// How many values a patch holds.
pub const COUNT: usize = 37;

/// How a knob's travel maps onto the value.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Taper {
    Linear,
    /// Equal travel multiplies the value by the same amount: frequencies and times.
    Log,
    /// Whole numbers only.
    Steps,
}

/// What a parameter is: its names, its range and its default.
#[derive(Copy, Clone, Debug)]
pub struct Spec {
    /// The name in the tooltip and for a reader.
    pub name: &'static str,
    /// The caption over the knob.
    pub short: &'static str,
    pub min: f64,
    pub max: f64,
    pub default: f64,
    pub taper: Taper,
}

const fn spec(
    name: &'static str,
    short: &'static str,
    (min, max): (f64, f64),
    default: f64,
    taper: Taper,
) -> Spec {
    Spec {
        name,
        short,
        min,
        max,
        default,
        taper,
    }
}

impl Param {
    pub fn index(self) -> usize {
        match self {
            Param::Osc(osc, knob) => osc * 8 + knob as usize,
            Param::Cutoff => 16,
            Param::Resonance => 17,
            Param::Drive => 18,
            Param::FilterEnv => 19,
            Param::Env(env, stage) => 20 + env * 4 + stage as usize,
            Param::LfoRate => 28,
            Param::LfoAmount => 29,
            Param::Fx(fx, knob) => 30 + fx * 2 + knob,
            Param::Master => 36,
        }
    }

    pub fn spec(self) -> Spec {
        use Taper::{Linear, Log, Steps};
        match self {
            Param::Osc(_, knob) => match knob {
                OscKnob::Octave => spec("Octave", "Oct", (-3.0, 3.0), 0.0, Steps),
                OscKnob::Semi => spec("Semitone", "Semi", (-12.0, 12.0), 0.0, Steps),
                OscKnob::Fine => spec("Fine tune", "Fine", (-50.0, 50.0), 0.0, Linear),
                OscKnob::Level => spec("Level", "Level", (0.0, 100.0), 70.0, Linear),
                OscKnob::Pan => spec("Pan", "Pan", (-50.0, 50.0), 0.0, Linear),
                OscKnob::Voices => spec("Unison voices", "Voices", (1.0, 16.0), 1.0, Steps),
                OscKnob::Detune => spec("Unison detune", "Detune", (0.0, 100.0), 20.0, Linear),
                OscKnob::Position => spec("Wavetable position", "WT Pos", (0.0, 255.0), 0.0, Steps),
            },
            Param::Cutoff => spec("Cutoff", "Cutoff", (20.0, 20_000.0), 2_400.0, Log),
            Param::Resonance => spec("Resonance", "Reso", (0.0, 100.0), 20.0, Linear),
            Param::Drive => spec("Drive", "Drive", (0.0, 100.0), 0.0, Linear),
            Param::FilterEnv => spec("Envelope amount", "Env", (-100.0, 100.0), 0.0, Linear),
            Param::Env(_, stage) => match stage {
                Stage::Attack => spec("Attack", "A", (0.5, 8_000.0), 5.0, Log),
                Stage::Decay => spec("Decay", "D", (1.0, 8_000.0), 400.0, Log),
                Stage::Sustain => spec("Sustain", "S", (0.0, 100.0), 70.0, Linear),
                Stage::Release => spec("Release", "R", (1.0, 12_000.0), 300.0, Log),
            },
            Param::LfoRate => spec("LFO rate", "Rate", (0.0, 1.0), 0.5, Linear),
            Param::LfoAmount => spec("LFO amount", "Amount", (0.0, 100.0), 50.0, Linear),
            Param::Fx(0, 0) => spec("Chorus rate", "Rate", (0.05, 8.0), 0.6, Log),
            Param::Fx(0, _) => spec("Chorus mix", "Mix", (0.0, 100.0), 35.0, Linear),
            Param::Fx(1, 0) => spec("Delay time", "Time", (20.0, 1_200.0), 375.0, Log),
            Param::Fx(1, _) => spec("Delay feedback", "Feedback", (0.0, 95.0), 35.0, Linear),
            Param::Fx(_, 0) => spec("Reverb size", "Size", (0.0, 100.0), 60.0, Linear),
            Param::Fx(..) => spec("Reverb mix", "Mix", (0.0, 100.0), 20.0, Linear),
            Param::Master => spec("Master volume", "Master", (-60.0, 6.0), -6.0, Linear),
        }
    }

    /// The name in full, with its module where the name alone is ambiguous: what the tooltip
    /// says and what a reader hears.
    pub fn title(self) -> String {
        let name = self.spec().name;
        match self {
            Param::Osc(osc, _) => format!("OSC {} {}", ["A", "B"][osc], name.to_lowercase()),
            Param::Cutoff | Param::Resonance | Param::Drive | Param::FilterEnv => {
                format!("Filter {}", name.to_lowercase())
            }
            _ => name.to_owned(),
        }
    }

    /// Where a value sits along the knob's travel, from 0 to 1.
    pub fn fraction(self, value: f64) -> f64 {
        let s = self.spec();
        let at = match s.taper {
            Taper::Log => (value / s.min).ln() / (s.max / s.min).ln(),
            Taper::Linear | Taper::Steps => (value - s.min) / (s.max - s.min),
        };
        at.clamp(0.0, 1.0)
    }

    /// The value at a point of the travel, rounded to what the parameter can hold.
    pub fn value_at(self, fraction: f64) -> f64 {
        let s = self.spec();
        let at = fraction.clamp(0.0, 1.0);
        match s.taper {
            Taper::Log => s.min * (s.max / s.min).powf(at),
            Taper::Linear => s.min + (s.max - s.min) * at,
            Taper::Steps => (s.min + (s.max - s.min) * at).round(),
        }
    }

    /// One arrow-key or wheel step, along the travel: one whole number, or a hundredth.
    pub fn step(self) -> f64 {
        let s = self.spec();
        match s.taper {
            Taper::Steps => 1.0 / (s.max - s.min),
            Taper::Linear | Taper::Log => 0.01,
        }
    }

    /// Whether the knob's arc grows from the middle of its travel.
    pub fn bipolar(self) -> bool {
        let s = self.spec();
        s.min < 0.0 && s.max > 0.0 && s.min == -s.max
    }
}
