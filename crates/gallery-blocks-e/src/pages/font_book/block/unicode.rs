//! What the Unicode Character Database says about a code point: its name, its kind and the
//! block it belongs to.

use super::glyph_names::NAMES;

/// The broad kind of a character, from its general category.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Letter,
    Figure,
    Punctuation,
    Symbol,
}

/// The blocks the bundled families reach into, by their first and last code points.
const BLOCKS: &[(u32, u32, &str)] = &[
    (0x0000, 0x007F, "Basic Latin"),
    (0x0080, 0x00FF, "Latin-1 Supplement"),
    (0x0100, 0x017F, "Latin Extended-A"),
    (0x0180, 0x024F, "Latin Extended-B"),
    (0x0250, 0x02AF, "IPA Extensions"),
    (0x02B0, 0x02FF, "Spacing Modifier Letters"),
    (0x0370, 0x03FF, "Greek and Coptic"),
    (0x1E00, 0x1EFF, "Latin Extended Additional"),
    (0x2000, 0x206F, "General Punctuation"),
    (0x2070, 0x209F, "Superscripts and Subscripts"),
    (0x20A0, 0x20CF, "Currency Symbols"),
    (0x2100, 0x214F, "Letterlike Symbols"),
    (0x2190, 0x21FF, "Arrows"),
    (0x2200, 0x22FF, "Mathematical Operators"),
    (0x25A0, 0x25FF, "Geometric Shapes"),
    (0xFB00, 0xFB4F, "Alphabetic Presentation Forms"),
];

/// `U+00E9`: the code point as it is written, with at least four hex digits.
pub fn code(cp: u32) -> String {
    format!("U+{cp:04X}")
}

/// The character itself, as text.
pub fn glyph(cp: u32) -> String {
    char::from_u32(cp).map(String::from).unwrap_or_default()
}

/// The character's Unicode name, such as `LATIN SMALL LETTER E WITH ACUTE`.
pub fn name(cp: u32) -> &'static str {
    NAMES
        .binary_search_by_key(&cp, |(c, _, _)| *c)
        .map_or("UNNAMED CHARACTER", |at| NAMES[at].2)
}

pub fn kind(cp: u32) -> Kind {
    NAMES
        .binary_search_by_key(&cp, |(c, _, _)| *c)
        .map_or(Kind::Symbol, |at| NAMES[at].1)
}

/// The block the code point is in.
pub fn block(cp: u32) -> &'static str {
    BLOCKS
        .iter()
        .find(|(first, last, _)| (*first..=*last).contains(&cp))
        .map_or("Other", |(_, _, name)| name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_a_letter() {
        assert_eq!(code(0xE9), "U+00E9");
        assert_eq!(name(0xE9), "LATIN SMALL LETTER E WITH ACUTE");
        assert_eq!(kind(0xE9), Kind::Letter);
        assert_eq!(block(0xE9), "Latin-1 Supplement");
        assert_eq!(block(0x2191), "Arrows");
    }

    #[test]
    fn names_are_in_code_point_order() {
        assert!(NAMES.windows(2).all(|w| w[0].0 < w[1].0));
    }
}
