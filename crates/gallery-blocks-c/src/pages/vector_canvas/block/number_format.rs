use super::inspect::Field;

/// How a field writes its value.
#[derive(Copy, Clone)]
pub struct Format {
    pub decimals: usize,
    pub unit: &'static str,
    pub min: f64,
    pub max: f64,
}

impl Format {
    pub const PX: Format = Format {
        decimals: 0,
        unit: "",
        min: -100_000.0,
        max: 100_000.0,
    };
    pub const SIZE: Format = Format {
        min: 1.0,
        ..Format::PX
    };
    pub const DEGREES: Format = Format {
        unit: "°",
        min: -180.0,
        max: 180.0,
        ..Format::PX
    };
    pub const PERCENT: Format = Format {
        unit: "%",
        min: 0.0,
        max: 100.0,
        ..Format::PX
    };
    pub const POSITIVE: Format = Format {
        min: 0.0,
        ..Format::PX
    };

    pub fn show(self, field: Field) -> String {
        match field {
            Field::One(v) => format!("{:.*}{}", self.decimals, v, self.unit),
            Field::Mixed(_) => "Mixed".to_owned(),
            Field::Off => "–".to_owned(),
        }
    }

    pub fn clamp(self, v: f64) -> f64 {
        let k = 10f64.powi(self.decimals as i32);
        ((v * k).round() / k).clamp(self.min, self.max)
    }
}
