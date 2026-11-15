//! The settings a photo is developed with: their names, ranges, steps, defaults, how their
//! value reads and what their slider's track shows.

use super::data::Photo;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Param {
    Exposure,
    Contrast,
    Highlights,
    Shadows,
    Whites,
    Blacks,
    Clarity,
    Dehaze,
    Temperature,
    Tint,
    Vibrance,
    Saturation,
    Hue,
    Toning,
    NoiseReduction,
    Grain,
    Vignette,
    Feather,
}

/// What a slider's track shows behind the thumb.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Track {
    /// A fill from the middle to the value, for settings that go either way.
    Centered,
    /// A fill from the start to the value.
    FromStart,
    /// The colours the setting moves the photo towards, from one end to the other.
    Gradient(&'static str),
}

impl Param {
    pub const COUNT: usize = 18;

    pub const BASIC: [Param; 8] = [
        Param::Exposure,
        Param::Contrast,
        Param::Highlights,
        Param::Shadows,
        Param::Whites,
        Param::Blacks,
        Param::Clarity,
        Param::Dehaze,
    ];
    pub const COLOR: [Param; 6] = [
        Param::Temperature,
        Param::Tint,
        Param::Vibrance,
        Param::Saturation,
        Param::Hue,
        Param::Toning,
    ];
    pub const DETAIL: [Param; 4] = [
        Param::NoiseReduction,
        Param::Grain,
        Param::Vignette,
        Param::Feather,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Param::Exposure => "Exposure",
            Param::Contrast => "Contrast",
            Param::Highlights => "Highlights",
            Param::Shadows => "Shadows",
            Param::Whites => "Whites",
            Param::Blacks => "Blacks",
            Param::Clarity => "Clarity",
            Param::Dehaze => "Dehaze",
            Param::Temperature => "Temp",
            Param::Tint => "Tint",
            Param::Vibrance => "Vibrance",
            Param::Saturation => "Saturation",
            Param::Hue => "Hue",
            Param::Toning => "Toning",
            Param::NoiseReduction => "Noise",
            Param::Grain => "Grain",
            Param::Vignette => "Vignette",
            Param::Feather => "Feather",
        }
    }

    pub fn range(self) -> (f64, f64) {
        match self {
            Param::Exposure => (-4.0, 4.0),
            Param::Temperature => (2000.0, 12000.0),
            Param::Tint => (-150.0, 150.0),
            Param::Hue => (-180.0, 180.0),
            Param::Toning | Param::NoiseReduction | Param::Grain | Param::Feather => (0.0, 100.0),
            _ => (-100.0, 100.0),
        }
    }

    /// One arrow-key step; Shift takes ten.
    pub fn step(self) -> f64 {
        match self {
            Param::Exposure => 0.05,
            Param::Temperature => 50.0,
            _ => 1.0,
        }
    }

    /// The value a photo opens with: the camera's white balance, and nothing else applied.
    pub fn default_for(self, photo: &Photo) -> f64 {
        match self {
            Param::Temperature => photo.kelvin,
            Param::Tint => photo.tint,
            Param::Feather => 50.0,
            _ => 0.0,
        }
    }

    pub fn track(self) -> Track {
        match self {
            Param::Temperature => Track::Gradient("temperature"),
            Param::Tint => Track::Gradient("tint"),
            Param::Hue => Track::Gradient("hue"),
            Param::Saturation | Param::Vibrance => Track::Gradient("saturation"),
            Param::Toning | Param::NoiseReduction | Param::Grain | Param::Feather => {
                Track::FromStart
            }
            _ => Track::Centered,
        }
    }

    /// The value as the readout shows it: a fixed number of decimals, and a sign on settings
    /// that go either way, so the slot never changes what it holds.
    pub fn format(self, value: f64) -> String {
        match self {
            Param::Exposure => format!("{value:+.2}"),
            Param::Temperature => format!("{value:.0}"),
            Param::Toning | Param::NoiseReduction | Param::Grain | Param::Feather => {
                format!("{value:.0}")
            }
            _ if value.round() == 0.0 => "0".to_owned(),
            _ => format!("{value:+.0}"),
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Param::Temperature => "K",
            Param::Hue => "°",
            Param::Exposure => "EV",
            _ => "",
        }
    }

    pub fn clamp(self, value: f64) -> f64 {
        let (min, max) = self.range();
        let step = self.step();
        ((value / step).round() * step).clamp(min, max)
    }
}

/// Every setting, in the order the panels list them.
pub const ALL: [Param; Param::COUNT] = [
    Param::Exposure,
    Param::Contrast,
    Param::Highlights,
    Param::Shadows,
    Param::Whites,
    Param::Blacks,
    Param::Clarity,
    Param::Dehaze,
    Param::Temperature,
    Param::Tint,
    Param::Vibrance,
    Param::Saturation,
    Param::Hue,
    Param::Toning,
    Param::NoiseReduction,
    Param::Grain,
    Param::Vignette,
    Param::Feather,
];
