//! What a photo is marked with while culling: stars, a colour label and a flag. These are not
//! develop settings, so they are not part of the history.

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum ColorLabel {
    Red,
    Yellow,
    Green,
    Blue,
    Purple,
}

impl ColorLabel {
    pub const ALL: [ColorLabel; 5] = [
        ColorLabel::Red,
        ColorLabel::Yellow,
        ColorLabel::Green,
        ColorLabel::Blue,
        ColorLabel::Purple,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ColorLabel::Red => "Red",
            ColorLabel::Yellow => "Yellow",
            ColorLabel::Green => "Green",
            ColorLabel::Blue => "Blue",
            ColorLabel::Purple => "Purple",
        }
    }

    /// What style sheets select the label's colour by.
    pub fn key(self) -> &'static str {
        match self {
            ColorLabel::Red => "red",
            ColorLabel::Yellow => "yellow",
            ColorLabel::Green => "green",
            ColorLabel::Blue => "blue",
            ColorLabel::Purple => "purple",
        }
    }

    /// The digit that sets it, as in Lightroom: 6 to 9, and Purple has none.
    pub fn shortcut(self) -> Option<char> {
        match self {
            ColorLabel::Red => Some('6'),
            ColorLabel::Yellow => Some('7'),
            ColorLabel::Green => Some('8'),
            ColorLabel::Blue => Some('9'),
            ColorLabel::Purple => None,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Flag {
    None,
    Pick,
    Reject,
}

impl Flag {
    pub fn key(self) -> &'static str {
        match self {
            Flag::None => "none",
            Flag::Pick => "pick",
            Flag::Reject => "reject",
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Marks {
    pub stars: u8,
    pub label: Option<ColorLabel>,
    pub flag: Flag,
}
