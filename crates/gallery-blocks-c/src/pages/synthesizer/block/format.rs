//! How readouts read. Every format has a fixed shape (a whole number with a sign, two decimals,
//! a unit), so a readout's slot only ever changes its figures.

use super::param::{OscKnob, Param, Stage};

/// The note values a synced LFO steps through, slowest first, with their length in beats.
pub const DIVISIONS: [(&str, f64); 10] = [
    ("4 bars", 16.0),
    ("2 bars", 8.0),
    ("1 bar", 4.0),
    ("1/2", 2.0),
    ("1/4", 1.0),
    ("1/8", 0.5),
    ("1/8T", 1.0 / 3.0),
    ("1/16", 0.25),
    ("1/16T", 1.0 / 6.0),
    ("1/32", 0.125),
];

/// The project tempo the synced LFO and the delay follow.
pub const TEMPO: f64 = 120.0;

/// The LFO's rate in hertz, from its knob, free or synced to the tempo.
pub fn lfo_hertz(knob: f64, sync: bool) -> f64 {
    if sync {
        TEMPO / 60.0 / DIVISIONS[division(knob)].1
    } else {
        0.05 * 400_f64.powf(knob.clamp(0.0, 1.0))
    }
}

/// Which note value a synced LFO's knob points at.
pub fn division(knob: f64) -> usize {
    (knob.clamp(0.0, 1.0) * (DIVISIONS.len() - 1) as f64).round() as usize
}

pub fn format(param: Param, value: f64, sync: bool) -> String {
    match param {
        Param::Osc(_, OscKnob::Octave) => signed(value.round(), ""),
        Param::Osc(_, OscKnob::Semi) => signed(value.round(), " st"),
        Param::Osc(_, OscKnob::Fine) => signed(value.round(), " ct"),
        Param::Osc(_, OscKnob::Pan) => pan(value),
        Param::Osc(_, OscKnob::Voices | OscKnob::Position) => format!("{:.0}", value),
        Param::Cutoff => hertz(value),
        Param::FilterEnv => signed(value.round(), " %"),
        Param::Env(_, Stage::Sustain) => percent(value),
        Param::Env(..) => time(value),
        Param::LfoRate if sync => DIVISIONS[division(value)].0.to_owned(),
        Param::LfoRate => format!("{:.2} Hz", lfo_hertz(value, false)),
        Param::Fx(0, 0) => format!("{:.2} Hz", value),
        Param::Fx(1, 0) => time(value),
        Param::Master => decibels(value),
        _ => percent(value),
    }
}

pub fn percent(value: f64) -> String {
    format!("{:.0} %", value)
}

/// A whole number with its sign, and a bare `0`.
pub fn signed(value: f64, unit: &str) -> String {
    if value == 0.0 {
        format!("0{unit}")
    } else {
        format!("{value:+.0}{unit}")
    }
}

/// `C`, `12 L` or `30 R`.
pub fn pan(value: f64) -> String {
    let at = value.round() as i64;
    match at {
        0 => "C".to_owned(),
        at if at < 0 => format!("{} L", -at),
        at => format!("{at} R"),
    }
}

/// `820 Hz`, `2.40 kHz` or `12.0 kHz`.
pub fn hertz(value: f64) -> String {
    if value < 999.5 {
        format!("{value:.0} Hz")
    } else if value < 9_995.0 {
        format!("{:.2} kHz", value / 1_000.0)
    } else {
        format!("{:.1} kHz", value / 1_000.0)
    }
}

/// `0.5 ms`, `12 ms`, `1.24 s`, `12.0 s`: never more than six characters.
pub fn time(ms: f64) -> String {
    // Each bound is where the shorter format would round up into the next one.
    if ms < 9.95 {
        format!("{ms:.1} ms")
    } else if ms < 999.5 {
        format!("{ms:.0} ms")
    } else if ms < 9_995.0 {
        format!("{:.2} s", ms / 1_000.0)
    } else {
        format!("{:.1} s", ms / 1_000.0)
    }
}

/// `-6.0 dB`, and `-inf` at the bottom stop.
pub fn decibels(db: f64) -> String {
    if db <= -59.95 {
        "-inf dB".to_owned()
    } else {
        format!("{db:.1} dB")
    }
}
