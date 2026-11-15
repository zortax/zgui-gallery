//! The synth's discrete choices: waveforms, filter types, LFO shapes and the modulation
//! matrix's sources and destinations. Each has a key, which is what its `Select` reports, and
//! a label.

/// Declares a choice enum with its keys and labels, in list order.
macro_rules! choice {
    ($(#[$doc:meta])* $name:ident { $($variant:ident => $key:literal, $label:literal;)+ }) => {
        $(#[$doc])*
        #[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
        pub enum $name {
            $($variant,)+
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant,)+];

            pub fn key(self) -> &'static str {
                match self {
                    $($name::$variant => $key,)+
                }
            }

            pub fn label(self) -> &'static str {
                match self {
                    $($name::$variant => $label,)+
                }
            }

            pub fn from_key(key: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|choice| choice.key() == key)
            }

            /// Every choice's key and label, for a `Select`'s list.
            pub fn options() -> Vec<(&'static str, &'static str)> {
                Self::ALL.iter().map(|choice| (choice.key(), choice.label())).collect()
            }
        }
    };
}

choice! {
    /// What an oscillator plays.
    Wave {
        Sine => "sine", "Sine";
        Saw => "saw", "Saw";
        Square => "square", "Square";
        Triangle => "triangle", "Triangle";
        Wavetable => "wavetable", "Wavetable";
    }
}

choice! {
    /// The filter's response.
    #[allow(clippy::enum_variant_names)]
    FilterType {
        LowPass => "lp", "Low-pass";
        HighPass => "hp", "High-pass";
        BandPass => "bp", "Band-pass";
    }
}

choice! {
    /// The LFO's shape.
    LfoShape {
        Sine => "sine", "Sine";
        Triangle => "triangle", "Triangle";
        Saw => "saw", "Saw down";
        Square => "square", "Square";
        Random => "random", "Sample & hold";
    }
}

choice! {
    /// What a modulation route reads.
    Source {
        Lfo => "lfo", "LFO 1";
        FilterEnv => "fenv", "Filter env";
        AmpEnv => "aenv", "Amp env";
        Velocity => "velocity", "Velocity";
        Note => "note", "Note number";
        ModWheel => "modwheel", "Mod wheel";
    }
}

choice! {
    /// What a modulation route moves.
    Dest {
        Cutoff => "cutoff", "Filter cutoff";
        Resonance => "resonance", "Resonance";
        PitchA => "pitch-a", "OSC A pitch";
        PitchB => "pitch-b", "OSC B pitch";
        LevelA => "level-a", "OSC A level";
        LevelB => "level-b", "OSC B level";
        Position => "position", "WT position";
        Pan => "pan", "Pan";
        LfoRate => "lfo-rate", "LFO rate";
    }
}
