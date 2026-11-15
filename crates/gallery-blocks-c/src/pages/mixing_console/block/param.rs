//! What a rotary knob turns: a channel's pan, or one of its sends. Each knows its range, its
//! default, how far one step goes and how its readout reads.

use super::taper::{self, MAX_DB, MIN_DB};

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Param {
    /// A channel's place in the stereo field, from 50 left to 50 right.
    Pan(usize),
    /// A channel's level into one of the two sends, in dB.
    Send(usize, usize),
}

/// The knob's travel, from the hard stop on the left to the one on the right.
pub const SWEEP_DEGREES: f64 = 270.0;

impl Param {
    pub fn range(self) -> (f64, f64) {
        match self {
            Param::Pan(_) => (-50.0, 50.0),
            Param::Send(..) => (MIN_DB, MAX_DB),
        }
    }

    pub fn default_value(self) -> f64 {
        match self {
            Param::Pan(_) => 0.0,
            Param::Send(..) => MIN_DB,
        }
    }

    /// One arrow-key or wheel step; Shift takes a tenth of it.
    pub fn step(self) -> f64 {
        match self {
            Param::Pan(_) => 1.0,
            Param::Send(..) => 1.0,
        }
    }

    /// Whether the knob's arc grows from the middle (pan) or from the left stop (sends).
    pub fn centered(self) -> bool {
        matches!(self, Param::Pan(_))
    }

    /// Where a value sits along the knob's travel. Sends follow the fader law, so −12 dB on a
    /// send is where it is on a fader.
    pub fn fraction(self, value: f64) -> f64 {
        match self {
            Param::Pan(_) => (value + 50.0) / 100.0,
            Param::Send(..) => taper::position(value),
        }
    }

    pub fn value_at(self, fraction: f64) -> f64 {
        let fraction = fraction.clamp(0.0, 1.0);
        match self {
            Param::Pan(_) => fraction * 100.0 - 50.0,
            Param::Send(..) => taper::level(fraction),
        }
    }

    pub fn clamp(self, value: f64) -> f64 {
        match self {
            Param::Pan(_) => value.round().clamp(-50.0, 50.0),
            Param::Send(..) => taper::snap(value),
        }
    }

    /// The readout: `C`, `12L` or `30R` for pan, a gain for sends. Both fit a fixed slot.
    pub fn format(self, value: f64) -> String {
        match self {
            Param::Pan(_) => {
                let at = value.round() as i64;
                match at {
                    0 => "C".to_owned(),
                    at if at < 0 => format!("{}L", -at),
                    at => format!("{at}R"),
                }
            }
            Param::Send(..) => taper::format_gain(value),
        }
    }

    /// What a reader hears the knob called.
    pub fn label(self, channel: &str) -> String {
        match self {
            Param::Pan(_) => format!("{channel} pan"),
            Param::Send(_, bus) => format!("{channel} send {}", super::data::SENDS[bus].1),
        }
    }
}
