//! The factory presets. Each one starts from [`BASE`] and lists only what it changes.

use super::kinds::{Dest, FilterType, LfoShape, Source, Wave};
use super::param::OscKnob::{Detune, Fine, Level, Octave, Pan, Position, Semi, Voices};
use super::param::Param::{self, Cutoff, Drive, FilterEnv, Fx, LfoAmount, LfoRate, Osc, Resonance};

/// The synth's name, on the plug-in window.
pub const PRODUCT: &str = "Halcyon";

/// How many notes sound at once before the oldest is taken for a new one.
pub const POLYPHONY: usize = 16;

/// How many rows the modulation matrix has room for.
pub const ROUTES: usize = 6;

/// The preset browser's categories, in menu order. Saved presets go to the one chosen.
pub const CATEGORIES: [&str; 5] = ["Bass", "Lead", "Pad", "Keys", "FX"];

pub struct Preset {
    pub name: &'static str,
    pub category: &'static str,
    pub waves: [Wave; 2],
    pub filter: FilterType,
    pub lfo: LfoShape,
    pub sync: bool,
    /// Chorus, delay and reverb.
    pub fx: [bool; 3],
    /// The amp and filter envelopes' attack, decay and release in milliseconds, and sustain in
    /// percent.
    pub amp: [f64; 4],
    pub fenv: [f64; 4],
    /// The other values that differ from their parameter's default.
    pub set: &'static [(Param, f64)],
    pub routes: &'static [(Source, Dest, f64)],
}

const BASE: Preset = Preset {
    name: "",
    category: "Bass",
    waves: [Wave::Saw, Wave::Square],
    filter: FilterType::LowPass,
    lfo: LfoShape::Sine,
    sync: false,
    fx: [false, false, true],
    amp: [5.0, 400.0, 70.0, 300.0],
    fenv: [5.0, 400.0, 70.0, 300.0],
    set: &[],
    routes: &[(Source::Velocity, Dest::LevelA, 30.0)],
};

pub const PRESETS: &[Preset] = &[
    // ---- Bass ----------------------------------------------------------------------------
    Preset {
        name: "Sub Rumble",
        waves: [Wave::Sine, Wave::Triangle],
        fx: [false, false, false],
        amp: [2.0, 300.0, 90.0, 120.0],
        fenv: [1.0, 180.0, 0.0, 120.0],
        set: &[
            (Osc(0, Octave), -1.0),
            (Osc(1, Level), 35.0),
            (Cutoff, 420.0),
            (Drive, 30.0),
            (FilterEnv, 25.0),
        ],
        ..BASE
    },
    Preset {
        name: "Reese Driver",
        waves: [Wave::Saw, Wave::Saw],
        amp: [4.0, 500.0, 85.0, 180.0],
        fenv: [3.0, 600.0, 40.0, 200.0],
        set: &[
            (Osc(0, Octave), -1.0),
            (Osc(1, Octave), -1.0),
            (Osc(1, Fine), 18.0),
            (Osc(0, Voices), 3.0),
            (Osc(0, Detune), 32.0),
            (Cutoff, 900.0),
            (Resonance, 28.0),
            (Drive, 55.0),
            (FilterEnv, 30.0),
        ],
        routes: &[(Source::Lfo, Dest::Cutoff, 22.0)],
        ..BASE
    },
    Preset {
        name: "Acid Squelch",
        amp: [1.0, 220.0, 60.0, 90.0],
        fenv: [0.5, 260.0, 0.0, 120.0],
        set: &[
            (Osc(1, Level), 0.0),
            (Cutoff, 320.0),
            (Resonance, 82.0),
            (Drive, 40.0),
            (FilterEnv, 72.0),
        ],
        fx: [false, true, false],
        routes: &[(Source::Velocity, Dest::Cutoff, 45.0)],
        ..BASE
    },
    Preset {
        name: "Wobble Unit",
        waves: [Wave::Wavetable, Wave::Saw],
        sync: true,
        amp: [3.0, 400.0, 95.0, 160.0],
        fenv: [1.0, 400.0, 50.0, 200.0],
        set: &[
            (Osc(0, Octave), -1.0),
            (Osc(0, Position), 140.0),
            (Osc(1, Level), 45.0),
            (Osc(1, Octave), -1.0),
            (Cutoff, 600.0),
            (Resonance, 45.0),
            (LfoRate, 0.56),
            (LfoAmount, 80.0),
        ],
        routes: &[
            (Source::Lfo, Dest::Cutoff, 70.0),
            (Source::Lfo, Dest::Position, 40.0),
        ],
        ..BASE
    },
    // ---- Lead ----------------------------------------------------------------------------
    Preset {
        name: "Supersaw Anthem",
        category: "Lead",
        waves: [Wave::Saw, Wave::Wavetable],
        lfo: LfoShape::Triangle,
        sync: true,
        fx: [true, true, true],
        amp: [8.0, 600.0, 75.0, 420.0],
        fenv: [2.0, 900.0, 30.0, 600.0],
        set: &[
            (Osc(0, Voices), 7.0),
            (Osc(0, Detune), 35.0),
            (Osc(1, Position), 96.0),
            (Osc(1, Level), 48.0),
            (Osc(1, Octave), 1.0),
            (Osc(1, Pan), 12.0),
            (Cutoff, 3_200.0),
            (Resonance, 30.0),
            (FilterEnv, 35.0),
            (LfoRate, 0.67),
            (LfoAmount, 25.0),
        ],
        routes: &[
            (Source::Lfo, Dest::Cutoff, 25.0),
            (Source::Velocity, Dest::LevelA, 30.0),
            (Source::FilterEnv, Dest::Position, -20.0),
        ],
        ..BASE
    },
    Preset {
        name: "Glass Pluck",
        category: "Lead",
        waves: [Wave::Triangle, Wave::Sine],
        fx: [false, true, true],
        amp: [1.0, 380.0, 0.0, 380.0],
        fenv: [0.5, 220.0, 0.0, 200.0],
        set: &[
            (Osc(1, Octave), 2.0),
            (Osc(1, Level), 40.0),
            (Cutoff, 1_800.0),
            (Resonance, 35.0),
            (FilterEnv, 60.0),
        ],
        ..BASE
    },
    Preset {
        name: "Square Whistle",
        category: "Lead",
        waves: [Wave::Square, Wave::Sine],
        amp: [30.0, 200.0, 90.0, 260.0],
        set: &[
            (Osc(1, Octave), 1.0),
            (Osc(1, Level), 30.0),
            (Cutoff, 5_200.0),
            (LfoRate, 0.62),
            (LfoAmount, 20.0),
        ],
        routes: &[
            (Source::Lfo, Dest::PitchA, 8.0),
            (Source::ModWheel, Dest::LfoRate, 50.0),
        ],
        ..BASE
    },
    Preset {
        name: "Detroit Sync",
        category: "Lead",
        waves: [Wave::Saw, Wave::Saw],
        amp: [2.0, 700.0, 70.0, 300.0],
        fenv: [1.0, 500.0, 20.0, 300.0],
        set: &[
            (Osc(1, Semi), 7.0),
            (Osc(1, Level), 55.0),
            (Cutoff, 2_600.0),
            (Resonance, 40.0),
            (Drive, 20.0),
            (FilterEnv, 40.0),
        ],
        routes: &[(Source::FilterEnv, Dest::PitchB, 24.0)],
        ..BASE
    },
    // ---- Pad -----------------------------------------------------------------------------
    Preset {
        name: "Aurora Strings",
        category: "Pad",
        waves: [Wave::Saw, Wave::Saw],
        fx: [true, false, true],
        amp: [900.0, 1_200.0, 80.0, 2_400.0],
        fenv: [1_400.0, 2_000.0, 60.0, 2_000.0],
        set: &[
            (Osc(0, Voices), 5.0),
            (Osc(0, Detune), 28.0),
            (Osc(1, Octave), 1.0),
            (Osc(1, Level), 40.0),
            (Osc(1, Fine), 7.0),
            (Cutoff, 2_000.0),
            (FilterEnv, 20.0),
            (Fx(2, 0), 82.0),
            (Fx(2, 1), 38.0),
        ],
        ..BASE
    },
    Preset {
        name: "Warm Analog Pad",
        category: "Pad",
        lfo: LfoShape::Triangle,
        fx: [true, false, true],
        amp: [600.0, 900.0, 85.0, 1_800.0],
        fenv: [800.0, 1_600.0, 50.0, 1_600.0],
        set: &[
            (Osc(0, Voices), 3.0),
            (Osc(1, Fine), -9.0),
            (Osc(1, Level), 50.0),
            (Cutoff, 1_200.0),
            (Resonance, 18.0),
            (LfoRate, 0.3),
            (LfoAmount, 30.0),
        ],
        routes: &[
            (Source::Lfo, Dest::Cutoff, 18.0),
            (Source::Lfo, Dest::Pan, 30.0),
        ],
        ..BASE
    },
    Preset {
        name: "Choir of Glass",
        category: "Pad",
        waves: [Wave::Wavetable, Wave::Sine],
        fx: [true, true, true],
        amp: [1_200.0, 1_500.0, 70.0, 3_000.0],
        set: &[
            (Osc(0, Position), 200.0),
            (Osc(0, Voices), 4.0),
            (Osc(0, Detune), 18.0),
            (Osc(1, Octave), 2.0),
            (Osc(1, Level), 25.0),
            (Cutoff, 4_800.0),
            (Fx(2, 0), 90.0),
            (Fx(2, 1), 45.0),
        ],
        routes: &[(Source::Lfo, Dest::Position, 35.0)],
        ..BASE
    },
    Preset {
        name: "Slow Motion",
        category: "Pad",
        waves: [Wave::Triangle, Wave::Saw],
        amp: [2_400.0, 3_000.0, 90.0, 4_000.0],
        fenv: [3_000.0, 3_000.0, 70.0, 3_000.0],
        set: &[
            (Osc(1, Level), 35.0),
            (Osc(1, Octave), -1.0),
            (Cutoff, 900.0),
            (FilterEnv, 45.0),
            (LfoRate, 0.12),
            (LfoAmount, 60.0),
        ],
        routes: &[(Source::Lfo, Dest::Cutoff, 30.0)],
        ..BASE
    },
    // ---- Keys ----------------------------------------------------------------------------
    Preset {
        name: "Electric Tines",
        category: "Keys",
        waves: [Wave::Sine, Wave::Triangle],
        fx: [true, false, true],
        amp: [1.0, 1_400.0, 20.0, 600.0],
        fenv: [0.5, 600.0, 10.0, 500.0],
        set: &[
            (Osc(1, Octave), 2.0),
            (Osc(1, Level), 28.0),
            (Cutoff, 3_600.0),
            (FilterEnv, 30.0),
        ],
        routes: &[(Source::Velocity, Dest::LevelB, 60.0)],
        ..BASE
    },
    Preset {
        name: "Velvet Organ",
        category: "Keys",
        waves: [Wave::Sine, Wave::Sine],
        amp: [6.0, 50.0, 100.0, 60.0],
        set: &[
            (Osc(1, Octave), 1.0),
            (Osc(1, Level), 60.0),
            (Cutoff, 8_000.0),
            (LfoRate, 0.7),
            (LfoAmount, 15.0),
        ],
        routes: &[(Source::Lfo, Dest::LevelB, 12.0)],
        ..BASE
    },
    Preset {
        name: "Bell Garden",
        category: "Keys",
        waves: [Wave::Sine, Wave::Square],
        fx: [false, true, true],
        amp: [1.0, 2_200.0, 0.0, 2_200.0],
        set: &[
            (Osc(1, Semi), 7.0),
            (Osc(1, Octave), 2.0),
            (Osc(1, Level), 22.0),
            (Cutoff, 6_000.0),
            (Fx(2, 0), 75.0),
        ],
        ..BASE
    },
    Preset {
        name: "Clavinet Funk",
        category: "Keys",
        waves: [Wave::Square, Wave::Saw],
        amp: [0.5, 260.0, 30.0, 80.0],
        fenv: [0.5, 140.0, 10.0, 80.0],
        set: &[
            (Osc(1, Level), 30.0),
            (Cutoff, 1_400.0),
            (Resonance, 48.0),
            (FilterEnv, 55.0),
        ],
        filter: FilterType::BandPass,
        fx: [false, false, false],
        ..BASE
    },
    // ---- FX ------------------------------------------------------------------------------
    Preset {
        name: "Riser 8 Bars",
        category: "FX",
        waves: [Wave::Saw, Wave::Saw],
        filter: FilterType::HighPass,
        fx: [true, true, true],
        amp: [8_000.0, 100.0, 100.0, 1_500.0],
        fenv: [8_000.0, 100.0, 100.0, 1_000.0],
        set: &[
            (Osc(0, Voices), 9.0),
            (Osc(0, Detune), 60.0),
            (Cutoff, 120.0),
            (Resonance, 40.0),
            (FilterEnv, 90.0),
        ],
        routes: &[(Source::FilterEnv, Dest::PitchA, 30.0)],
        ..BASE
    },
    Preset {
        name: "Laser Zap",
        category: "FX",
        waves: [Wave::Square, Wave::Sine],
        amp: [0.5, 300.0, 0.0, 200.0],
        fenv: [0.5, 180.0, 0.0, 150.0],
        set: &[
            (Osc(0, Octave), 2.0),
            (Cutoff, 6_000.0),
            (Resonance, 60.0),
            (FilterEnv, -70.0),
        ],
        routes: &[(Source::AmpEnv, Dest::PitchA, 90.0)],
        fx: [false, true, false],
        ..BASE
    },
    Preset {
        name: "Noise Sweep",
        category: "FX",
        waves: [Wave::Wavetable, Wave::Saw],
        filter: FilterType::BandPass,
        lfo: LfoShape::Random,
        amp: [400.0, 1_000.0, 80.0, 1_200.0],
        set: &[
            (Osc(0, Position), 255.0),
            (Osc(0, Voices), 16.0),
            (Osc(0, Detune), 100.0),
            (Cutoff, 1_600.0),
            (Resonance, 70.0),
            (LfoRate, 0.75),
            (LfoAmount, 70.0),
        ],
        routes: &[(Source::Lfo, Dest::Cutoff, 60.0)],
        ..BASE
    },
    Preset {
        name: "Underwater Bubbles",
        category: "FX",
        waves: [Wave::Sine, Wave::Triangle],
        lfo: LfoShape::Random,
        sync: true,
        fx: [true, true, true],
        amp: [5.0, 200.0, 60.0, 400.0],
        set: &[
            (Osc(0, Octave), 1.0),
            (Cutoff, 900.0),
            (Resonance, 75.0),
            (LfoRate, 0.78),
            (LfoAmount, 90.0),
        ],
        routes: &[
            (Source::Lfo, Dest::PitchA, 40.0),
            (Source::Lfo, Dest::Cutoff, 50.0),
        ],
        ..BASE
    },
];

/// The preset the synth opens with.
pub const START: &str = "Supersaw Anthem";
