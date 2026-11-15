//! The viewer's modes: how far it is zoomed, and the shape a crop is held to.

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Zoom {
    Fit,
    /// One preview pixel to one CSS pixel.
    Actual,
}

/// The shapes the crop can be held to.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Aspect {
    Free,
    Original,
    Square,
    Wide,
    Portrait,
}

impl Aspect {
    pub const ALL: [Aspect; 5] = [
        Aspect::Free,
        Aspect::Original,
        Aspect::Square,
        Aspect::Wide,
        Aspect::Portrait,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Aspect::Free => "free",
            Aspect::Original => "original",
            Aspect::Square => "square",
            Aspect::Wide => "wide",
            Aspect::Portrait => "portrait",
        }
    }

    /// Width over height, when the shape is held.
    pub fn ratio(self) -> Option<f64> {
        match self {
            Aspect::Free => None,
            Aspect::Original => Some(3.0 / 2.0),
            Aspect::Square => Some(1.0),
            Aspect::Wide => Some(16.0 / 9.0),
            Aspect::Portrait => Some(4.0 / 5.0),
        }
    }
}
