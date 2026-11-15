//! The tone curve: five points at fixed inputs (black, quarter tones, midtones, three-quarter
//! tones and white) whose outputs are dragged, joined by a monotone cubic so the curve never
//! overshoots between them.

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Curve(pub [f64; 5]);

/// Where each point sits along the input axis.
pub const INPUTS: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// What each point is called in the readout.
pub const NAMES: [&str; 5] = ["Blacks", "Shadows", "Midtones", "Lights", "Whites"];

impl Curve {
    pub const LINEAR: Curve = Curve(INPUTS);
    pub const MEDIUM: Curve = Curve([0.0, 0.21, 0.5, 0.79, 1.0]);
    pub const STRONG: Curve = Curve([0.0, 0.16, 0.5, 0.84, 1.0]);

    /// The output for an input in `0..=1`.
    pub fn at(&self, x: f64) -> f64 {
        let y = self.0;
        let x = x.clamp(0.0, 1.0);
        let i = ((x / 0.25).floor() as usize).min(3);
        let h = 0.25;
        let t = (x - INPUTS[i]) / h;
        let m = self.tangents();
        let (t2, t3) = (t * t, t * t * t);
        let y0 = y[i] * (2.0 * t3 - 3.0 * t2 + 1.0)
            + h * m[i] * (t3 - 2.0 * t2 + t)
            + y[i + 1] * (-2.0 * t3 + 3.0 * t2)
            + h * m[i + 1] * (t3 - t2);
        y0.clamp(0.0, 1.0)
    }

    /// Fritsch–Carlson tangents: zero where the curve turns, limited elsewhere so each segment
    /// stays monotone.
    fn tangents(&self) -> [f64; 5] {
        let y = self.0;
        let d: Vec<f64> = (0..4).map(|i| (y[i + 1] - y[i]) / 0.25).collect();
        let mut m = [0.0; 5];
        m[0] = d[0];
        m[4] = d[3];
        for i in 1..4 {
            m[i] = if d[i - 1] * d[i] <= 0.0 {
                0.0
            } else {
                (d[i - 1] + d[i]) / 2.0
            };
        }
        for i in 0..4 {
            if d[i].abs() < 1e-9 {
                m[i] = 0.0;
                m[i + 1] = 0.0;
                continue;
            }
            let (a, b) = (m[i] / d[i], m[i + 1] / d[i]);
            let s = a * a + b * b;
            if s > 9.0 {
                let k = 3.0 / s.sqrt();
                m[i] = k * a * d[i];
                m[i + 1] = k * b * d[i];
            }
        }
        m
    }

    pub fn is_linear(&self) -> bool {
        self.0
            .iter()
            .zip(INPUTS)
            .all(|(y, x)| (y - x).abs() < 0.002)
    }

    /// The preset this curve is, if it is one.
    pub fn preset(&self) -> Option<&'static str> {
        let same = |other: &Curve| {
            self.0
                .iter()
                .zip(other.0)
                .all(|(a, b)| (a - b).abs() < 0.002)
        };
        if same(&Curve::LINEAR) {
            Some("linear")
        } else if same(&Curve::MEDIUM) {
            Some("medium")
        } else if same(&Curve::STRONG) {
            Some("strong")
        } else {
            None
        }
    }

    pub fn from_preset(key: &str) -> Option<Curve> {
        match key {
            "linear" => Some(Curve::LINEAR),
            "medium" => Some(Curve::MEDIUM),
            "strong" => Some(Curve::STRONG),
            _ => None,
        }
    }

    /// Moves one point, keeping the outputs in order so the curve never folds back.
    pub fn with_point(mut self, index: usize, y: f64) -> Curve {
        let low = if index == 0 { 0.0 } else { self.0[index - 1] };
        let high = if index == 4 { 1.0 } else { self.0[index + 1] };
        self.0[index] = y.clamp(low, high).clamp(0.0, 1.0);
        self
    }
}
