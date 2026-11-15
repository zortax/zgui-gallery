//! The palette the lab opens with.

use super::paint::Paint;

/// A named colour in the library.
#[derive(Clone, PartialEq, Debug)]
pub struct Swatch {
    pub id: u32,
    pub name: String,
    pub paint: Paint,
}

/// The library's name, shown in its header.
pub const PALETTE: &str = "Harbor UI";

/// The library: brand colours, status colours and neutrals.
const LIBRARY: &[(&str, u32, f64)] = &[
    ("Harbor Blue", 0x2F6FEB, 1.0),
    ("Harbor Deep", 0x1D3A8A, 1.0),
    ("Lagoon", 0x0EA5A4, 1.0),
    ("Seafoam", 0x8FE3C8, 1.0),
    ("Kelp", 0x3F8F5B, 1.0),
    ("Sandbar", 0xE9D8B4, 1.0),
    ("Buoy Orange", 0xF59E0B, 1.0),
    ("Coral", 0xF0645A, 1.0),
    ("Signal Red", 0xDC2626, 1.0),
    ("Lilac", 0xA78BFA, 1.0),
    ("Mist", 0xE2E8F0, 1.0),
    ("Slate", 0x64748B, 1.0),
    ("Slate Dark", 0x1E293B, 1.0),
    ("Ink", 0x0B1220, 1.0),
    ("Paper", 0xFAFAF7, 1.0),
    ("Scrim", 0x0B1220, 0.6),
];

/// Colours picked earlier, newest first.
const RECENT: &[u32] = &[0x2F6FEB, 0xF0645A, 0x0EA5A4, 0x7C3AED, 0xF59E0B, 0x1E293B];

pub fn library() -> Vec<Swatch> {
    LIBRARY
        .iter()
        .zip(1..)
        .map(|(&(name, hex, alpha), id)| Swatch {
            id,
            name: name.to_owned(),
            paint: Paint {
                alpha,
                ..Paint::hex(hex)
            },
        })
        .collect()
}

pub fn recent() -> Vec<Paint> {
    RECENT.iter().map(|&hex| Paint::hex(hex)).collect()
}

/// How many recent colours are kept.
pub const RECENT_SLOTS: usize = 14;

/// The steps of a tint and shade scale.
pub const STEPS: [u16; 11] = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950];

/// The OKLCH lightness of each step, and how much of the base chroma it keeps.
pub const LADDER: [(f64, f64); 11] = [
    (0.971, 0.07),
    (0.936, 0.15),
    (0.885, 0.29),
    (0.808, 0.51),
    (0.704, 0.82),
    (0.623, 1.0),
    (0.546, 1.08),
    (0.488, 1.02),
    (0.424, 0.86),
    (0.379, 0.68),
    (0.282, 0.45),
];
