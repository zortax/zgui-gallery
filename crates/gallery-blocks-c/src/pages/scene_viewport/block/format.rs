/// How a number field shows and keeps its value: decimals, a unit, a range, and the step the
/// shader stores it in.
#[derive(Copy, Clone)]
pub struct Format {
    pub decimals: usize,
    pub unit: &'static str,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    /// An angle: past one end it comes round from the other.
    pub wraps: bool,
}

impl Format {
    pub const METRES: Format = Format {
        decimals: 2,
        unit: " m",
        min: -16.0,
        max: 16.0,
        step: 0.01,
        wraps: false,
    };
    pub const HEIGHT: Format = Format {
        min: -4.0,
        max: 12.0,
        ..Format::METRES
    };
    pub const DEGREES: Format = Format {
        decimals: 0,
        unit: "°",
        min: -180.0,
        max: 180.0,
        step: 1.0,
        wraps: true,
    };
    pub const PITCH: Format = Format {
        decimals: 1,
        min: -90.0,
        max: 90.0,
        step: 0.1,
        wraps: false,
        ..Format::DEGREES
    };
    pub const YAW: Format = Format {
        decimals: 1,
        step: 0.1,
        ..Format::DEGREES
    };
    pub const DISTANCE: Format = Format {
        min: 1.0,
        max: 60.0,
        ..Format::METRES
    };
    pub const SCALE: Format = Format {
        decimals: 2,
        unit: "×",
        min: 0.1,
        max: 5.0,
        step: 0.05,
        wraps: false,
    };

    pub const UNIT: Format = Format {
        decimals: 2,
        unit: "",
        min: 0.0,
        max: 1.0,
        step: 0.05,
        wraps: false,
    };
    pub const ELEVATION: Format = Format {
        decimals: 0,
        unit: "°",
        min: 2.0,
        max: 90.0,
        step: 1.0,
        wraps: false,
    };
    pub const AZIMUTH: Format = Format {
        min: 0.0,
        max: 359.0,
        ..Format::ELEVATION
    };

    pub fn show(self, value: Option<f64>) -> String {
        match value {
            Some(v) => format!("{:.*}{}", self.decimals, v, self.unit),
            None => "–".to_owned(),
        }
    }

    /// The value as it is kept: on a step, and in range or wrapped into it.
    pub fn keep(self, v: f64) -> f64 {
        let v = if self.wraps {
            let span = self.max - self.min;
            (v - self.min).rem_euclid(span) + self.min
        } else {
            v.clamp(self.min, self.max)
        };
        let snapped = (v / self.step).round() * self.step;
        // Rounded again to the decimals shown, so 0.1 + 0.2 reads as 0.30 and compares equal.
        let k = 10f64.powi(self.decimals as i32);
        (snapped * k).round() / k
    }

    /// What was typed, read leniently: the unit may be left off.
    pub fn parse(self, typed: &str) -> Option<f64> {
        typed
            .trim()
            .trim_end_matches(self.unit.trim())
            .trim_end_matches(['°', '×', 'm', '%'])
            .trim()
            .parse::<f64>()
            .ok()
    }
}
