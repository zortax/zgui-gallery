//! The colour the lab edits, and how it is written down as text.

use super::color::{Hsv, Rgb};

/// A colour and its opacity. Kept as HSV, so a hue survives a trip through grey.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Paint {
    pub hsv: Hsv,
    pub alpha: f64,
}

/// The three ways a colour is copied and listed.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Format {
    Hex,
    Rgb,
    Oklch,
}

impl Format {
    pub const ALL: [Format; 3] = [Format::Hex, Format::Rgb, Format::Oklch];

    pub fn key(self) -> &'static str {
        match self {
            Format::Hex => "hex",
            Format::Rgb => "rgb",
            Format::Oklch => "oklch",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Format::Hex => "HEX",
            Format::Rgb => "RGB",
            Format::Oklch => "OKLCH",
        }
    }
}

impl Paint {
    pub fn new(rgb: Rgb, alpha: f64) -> Self {
        let keep = Hsv {
            h: 0.0,
            s: 0.0,
            v: 0.0,
        };
        Self {
            hsv: Hsv::from_rgb(rgb, keep),
            alpha,
        }
    }

    /// An opaque colour from a `0xRRGGBB` literal.
    pub fn hex(value: u32) -> Self {
        Self::new(Rgb::hex(value), 1.0)
    }

    pub fn rgb(self) -> Rgb {
        self.hsv.to_rgb()
    }

    /// Whether two paints look the same once written as 8-bit hex.
    pub fn same(self, other: Paint) -> bool {
        self.to_hex() == other.to_hex()
    }

    /// `#RRGGBB`, or `#RRGGBBAA` when it is not opaque.
    pub fn to_hex(self) -> String {
        let [r, g, b] = self.rgb().bytes();
        let a = (self.alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        if a == 255 {
            format!("#{r:02X}{g:02X}{b:02X}")
        } else {
            format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
        }
    }

    /// The colour for a style sheet: `rgb(r g b / a)`.
    pub fn css(self) -> String {
        let [r, g, b] = self.rgb().bytes();
        format!("rgb({r} {g} {b} / {:.3})", self.alpha)
    }

    pub fn format(self, format: Format) -> String {
        let alpha = (self.alpha < 0.999).then(|| format!(" / {:.0}%", self.alpha * 100.0));
        let alpha = alpha.unwrap_or_default();
        match format {
            Format::Hex => self.to_hex(),
            Format::Rgb => {
                let [r, g, b] = self.rgb().bytes();
                format!("rgb({r} {g} {b}{alpha})")
            }
            Format::Oklch => {
                let o = self.rgb().to_oklch();
                format!("oklch({:.1}% {:.3} {:.1}{alpha})", o.l * 100.0, o.c, o.h)
            }
        }
    }

    /// The same values without the notation around them, for a narrow column of a list.
    pub fn format_short(self, format: Format) -> String {
        match format {
            Format::Hex => self.to_hex(),
            Format::Rgb => {
                let [r, g, b] = self.rgb().bytes();
                format!("{r} {g} {b}")
            }
            Format::Oklch => {
                let o = self.rgb().to_oklch();
                format!("{:.0}% {:.2} {:.0}", o.l * 100.0, o.c, o.h)
            }
        }
    }
}

/// Reads `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`, with or without the `#`.
pub fn parse_hex(text: &str) -> Result<Paint, &'static str> {
    let digits = text.trim().trim_start_matches('#');
    if digits.is_empty() {
        return Err("Type a hex colour, such as #2F6FEB.");
    }
    if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Only 0–9 and A–F are hex digits.");
    }
    let full: String = match digits.len() {
        3 | 4 => digits.chars().flat_map(|c| [c, c]).collect(),
        6 | 8 => digits.to_owned(),
        _ => return Err("Use 3, 4, 6 or 8 hex digits."),
    };
    let byte = |i: usize| u8::from_str_radix(&full[i..i + 2], 16).unwrap_or(0);
    let channel = |i: usize| f64::from(byte(i)) / 255.0;
    let alpha = if full.len() == 8 { channel(6) } else { 1.0 };
    Ok(Paint::new(
        Rgb::new(channel(0), channel(2), channel(4)),
        alpha,
    ))
}
