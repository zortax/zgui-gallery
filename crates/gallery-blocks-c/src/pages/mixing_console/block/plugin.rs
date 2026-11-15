//! The plug-ins an insert slot can hold.

use gallery_kit::icons::lucide;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Plugin {
    Eq,
    Compressor,
    Gate,
    Saturator,
    Chorus,
    Delay,
    Reverb,
    Limiter,
}

impl Plugin {
    /// Every plug-in, in the order the rack offers them.
    pub const ALL: [Plugin; 8] = [
        Plugin::Eq,
        Plugin::Compressor,
        Plugin::Gate,
        Plugin::Saturator,
        Plugin::Chorus,
        Plugin::Delay,
        Plugin::Reverb,
        Plugin::Limiter,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Plugin::Eq => "EQ",
            Plugin::Compressor => "Compressor",
            Plugin::Gate => "Gate",
            Plugin::Saturator => "Saturator",
            Plugin::Chorus => "Chorus",
            Plugin::Delay => "Delay",
            Plugin::Reverb => "Reverb",
            Plugin::Limiter => "Limiter",
        }
    }

    /// What it is, as the rack describes it under the name.
    pub fn kind(self) -> &'static str {
        match self {
            Plugin::Eq => "Eight-band parametric",
            Plugin::Compressor => "VCA bus compressor",
            Plugin::Gate => "Noise gate",
            Plugin::Saturator => "Tape saturation",
            Plugin::Chorus => "Stereo ensemble",
            Plugin::Delay => "Tempo-synced echo",
            Plugin::Reverb => "Plate reverb",
            Plugin::Limiter => "True-peak limiter",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Plugin::Eq => lucide::SLIDERS_VERTICAL,
            Plugin::Compressor => lucide::GAUGE,
            Plugin::Gate => lucide::ACTIVITY,
            Plugin::Saturator => lucide::FLAME,
            Plugin::Chorus => lucide::WAVES,
            Plugin::Delay => lucide::REPEAT_2,
            Plugin::Reverb => lucide::SPARKLES,
            Plugin::Limiter => lucide::SHIELD,
        }
    }

    /// How much work it is for the processor, in percent of a core, while playing.
    pub fn load(self) -> f64 {
        match self {
            Plugin::Eq => 0.8,
            Plugin::Compressor | Plugin::Gate => 1.1,
            Plugin::Saturator => 1.6,
            Plugin::Chorus | Plugin::Delay => 1.9,
            Plugin::Reverb => 4.2,
            Plugin::Limiter => 2.4,
        }
    }
}

/// A plug-in in a slot. The id stays with it as it is moved, so the rack's rows slide.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Insert {
    pub id: u32,
    pub plugin: Plugin,
    pub bypassed: bool,
}
