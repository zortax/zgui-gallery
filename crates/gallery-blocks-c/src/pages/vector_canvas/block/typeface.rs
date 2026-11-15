//! The type settings of a text layer.

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Family {
    Inter,
    Geist,
    SpaceGrotesk,
    Newsreader,
}

impl Family {
    pub const ALL: [Family; 4] = [
        Family::Inter,
        Family::Geist,
        Family::SpaceGrotesk,
        Family::Newsreader,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Family::Inter => "Inter",
            Family::Geist => "Geist",
            Family::SpaceGrotesk => "Space Grotesk",
            Family::Newsreader => "Newsreader",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.name() == name)
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Align {
    Start,
    Center,
    End,
}

impl Align {
    pub fn key(self) -> &'static str {
        match self {
            Align::Start => "start",
            Align::Center => "center",
            Align::End => "end",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        [Align::Start, Align::Center, Align::End]
            .into_iter()
            .find(|a| a.key() == key)
    }

    pub fn css(self) -> &'static str {
        match self {
            Align::Start => "left",
            Align::Center => "center",
            Align::End => "right",
        }
    }
}

/// The type settings of a text layer. Sizes are in world units.
#[derive(Clone, PartialEq, Debug)]
pub struct Text {
    pub content: String,
    pub family: Family,
    pub size: f64,
    pub weight: u16,
    pub align: Align,
    /// Line height as a multiple of the size.
    pub leading: f64,
}
