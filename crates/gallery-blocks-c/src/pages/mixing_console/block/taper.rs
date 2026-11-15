//! The fader law: where a level in dB sits along a fader or a meter, and back. Faders and
//! meters share it, so one dB scale labels both.

/// The bottom of the fader, shown as −∞.
pub const MIN_DB: f64 = -70.0;
/// The top of the fader and of the meters.
pub const MAX_DB: f64 = 6.0;

/// Points of the law, from the bottom up: a level and the fraction of the travel it sits at.
/// Between them the law is linear, which spreads the useful range (−24 to +6) over most of the
/// travel, as a console fader does.
const KNOTS: [(f64, f64); 10] = [
    (MIN_DB, 0.0),
    (-60.0, 0.05),
    (-48.0, 0.13),
    (-36.0, 0.24),
    (-24.0, 0.385),
    (-18.0, 0.48),
    (-12.0, 0.59),
    (-6.0, 0.715),
    (0.0, 0.85),
    (MAX_DB, 1.0),
];

/// The marks the dB scale beside each fader shows, with their labels.
pub const MARKS: [(f64, &str); 10] = [
    (6.0, "+6"),
    (0.0, "0"),
    (-6.0, "-6"),
    (-12.0, "-12"),
    (-18.0, "-18"),
    (-24.0, "-24"),
    (-36.0, "-36"),
    (-48.0, "-48"),
    (-60.0, "-60"),
    (MIN_DB, "-∞"),
];

/// Where `db` sits along the travel, from 0 at the bottom to 1 at the top.
pub fn position(db: f64) -> f64 {
    let db = db.clamp(MIN_DB, MAX_DB);
    KNOTS
        .windows(2)
        .find(|pair| db <= pair[1].0)
        .map_or(1.0, |pair| {
            let ((d0, p0), (d1, p1)) = (pair[0], pair[1]);
            p0 + (db - d0) / (d1 - d0) * (p1 - p0)
        })
}

/// The level at a fraction of the travel.
pub fn level(position: f64) -> f64 {
    let position = position.clamp(0.0, 1.0);
    KNOTS
        .windows(2)
        .find(|pair| position <= pair[1].1)
        .map_or(MAX_DB, |pair| {
            let ((d0, p0), (d1, p1)) = (pair[0], pair[1]);
            d0 + (position - p0) / (p1 - p0) * (d1 - d0)
        })
}

/// A gain in dB as a linear amplitude; the bottom of the fader is silence.
pub fn amplitude(db: f64) -> f64 {
    if db <= MIN_DB {
        0.0
    } else {
        10f64.powf(db / 20.0)
    }
}

/// A linear amplitude in dB, floored at the bottom of the scale.
pub fn decibels(amplitude: f64) -> f64 {
    if amplitude <= 1e-9 {
        MIN_DB
    } else {
        (20.0 * amplitude.log10()).max(MIN_DB)
    }
}

/// A gain as a readout shows it: one decimal, a sign above unity, and −∞ at the bottom, so it
/// fits the same five-character slot whatever it is.
pub fn format_gain(db: f64) -> String {
    if db <= MIN_DB + 0.05 {
        "-∞".to_owned()
    } else if db.abs() < 0.05 {
        "0.0".to_owned()
    } else {
        format!("{db:+.1}")
    }
}

/// Rounds a gain to the tenth of a dB a readout can show, and keeps it on the fader.
pub fn snap(db: f64) -> f64 {
    if db <= MIN_DB + 0.05 {
        MIN_DB
    } else {
        ((db * 10.0).round() / 10.0).clamp(MIN_DB, MAX_DB)
    }
}
