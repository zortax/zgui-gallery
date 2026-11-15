use super::emoji_data::{EMOJIS, TONES};

/// The characters an emoji is pasted as, with the skin tone applied to one that takes it.
pub fn glyph(index: usize, tone: usize) -> String {
    let emoji = &EMOJIS[index];
    if emoji.toned {
        format!("{}{}", emoji.glyph, TONES[tone].0)
    } else {
        emoji.glyph.to_owned()
    }
}

/// `U+1F44D U+1F3FD`: the code points an emoji is made of, without its variation selector.
pub fn code_points(text: &str) -> String {
    text.chars()
        .filter(|c| *c != '\u{FE0F}')
        .map(|c| format!("U+{:04X}", u32::from(c)))
        .collect::<Vec<_>>()
        .join(" ")
}
