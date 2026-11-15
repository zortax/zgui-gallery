/// One song.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Track {
    pub title: &'static str,
    /// In seconds.
    pub length: u32,
}

/// An album. Its cover is a gradient between two colours, which are content and so are
/// written out rather than taken from the theme.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Album {
    pub title: &'static str,
    pub artist: &'static str,
    pub year: u16,
    pub cover: (&'static str, &'static str),
    pub tracks: &'static [Track],
}

const fn t(title: &'static str, length: u32) -> Track {
    Track { title, length }
}

pub const ALBUMS: &[Album] = &[
    Album {
        title: "Midnight Arcade",
        artist: "Neon Harbor",
        year: 2026,
        cover: ("oklch(0.62 0.25 340)", "oklch(0.35 0.2 280)"),
        tracks: &[
            t("Insert Coin", 204),
            t("High Score Heart", 231),
            t("Pixel Rain", 187),
            t("Continue?", 248),
            t("Last Life", 296),
        ],
    },
    Album {
        title: "Salt & Static",
        artist: "The Low Tides",
        year: 2025,
        cover: ("oklch(0.7 0.13 190)", "oklch(0.3 0.08 250)"),
        tracks: &[
            t("Undertow", 222),
            t("Radio Silence", 265),
            t("Harbour Lights", 199),
            t("Brine", 241),
        ],
    },
    Album {
        title: "Paper Lanterns",
        artist: "Mika Sato",
        year: 2026,
        cover: ("oklch(0.82 0.15 75)", "oklch(0.58 0.2 20)"),
        tracks: &[
            t("Kites over Kamo", 213),
            t("Summer Festival", 238),
            t("Ink & Water", 176),
            t("Lantern Walk", 254),
            t("Morning Train", 201),
        ],
    },
    Album {
        title: "Field Notes",
        artist: "Ezra Vale",
        year: 2024,
        cover: ("oklch(0.75 0.14 140)", "oklch(0.38 0.08 120)"),
        tracks: &[
            t("Dew Point", 187),
            t("Hedgerow", 223),
            t("Wildflower Map", 245),
        ],
    },
    Album {
        title: "Glass Garden",
        artist: "Lumen Choir",
        year: 2025,
        cover: ("oklch(0.78 0.12 210)", "oklch(0.45 0.2 300)"),
        tracks: &[
            t("Greenhouse", 232),
            t("Refraction", 208),
            t("Orchid Hours", 271),
            t("Prism", 195),
        ],
    },
    Album {
        title: "Slow Burn",
        artist: "Ada Kova",
        year: 2026,
        cover: ("oklch(0.75 0.18 55)", "oklch(0.45 0.2 25)"),
        tracks: &[t("Ember", 214), t("Kindling", 236), t("Afterglow", 262)],
    },
    Album {
        title: "North Window",
        artist: "Fjell",
        year: 2023,
        cover: ("oklch(0.7 0.06 240)", "oklch(0.32 0.04 260)"),
        tracks: &[
            t("Fog Bank", 247),
            t("Ice Road", 219),
            t("Polar Night", 305),
        ],
    },
];

/// `187` becomes `3:07`.
pub fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
