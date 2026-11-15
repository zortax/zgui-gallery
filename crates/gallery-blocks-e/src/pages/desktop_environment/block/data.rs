//! What the desktop shows that never changes: the user, the clock's start, the pictures, the
//! accent colours, the machine and the files in the home folder.

pub const USER: &str = "Ada Lindqvist";
pub const INITIALS: &str = "AL";
pub const LOGIN: &str = "ada";
pub const HOST: &str = "zbox";

pub const DAY: &str = "Sat 17 Oct";
pub const LONG_DAY: &str = "Saturday, 17 October 2026";
/// The time the clock starts at, in seconds since midnight.
pub const START_TIME: u32 = 14 * 3_600 + 32 * 60 + 5;
/// How long the machine had been up when the clock started, in seconds.
pub const START_UPTIME: u32 = 3 * 3_600 + 12 * 60 + 40;

/// A desktop background, drawn with gradients. `id` names its rules in the style sheet.
pub struct Wallpaper {
    pub id: &'static str,
    pub name: &'static str,
}

pub const WALLPAPERS: &[Wallpaper] = &[
    Wallpaper {
        id: "fjord",
        name: "Fjord at Dusk",
    },
    Wallpaper {
        id: "aurora",
        name: "Aurora",
    },
    Wallpaper {
        id: "dunes",
        name: "Dunes",
    },
    Wallpaper {
        id: "tide",
        name: "Deep Tide",
    },
];

/// An accent colour. The first one, `None`, leaves the theme's own primary colour.
pub struct Accent {
    pub name: &'static str,
    pub color: Option<&'static str>,
}

pub const ACCENTS: &[Accent] = &[
    Accent {
        name: "Theme",
        color: None,
    },
    Accent {
        name: "Blue",
        color: Some("#3584e4"),
    },
    Accent {
        name: "Teal",
        color: Some("#2190a4"),
    },
    Accent {
        name: "Green",
        color: Some("#3a944a"),
    },
    Accent {
        name: "Yellow",
        color: Some("#c88800"),
    },
    Accent {
        name: "Orange",
        color: Some("#ed5b00"),
    },
    Accent {
        name: "Red",
        color: Some("#e62d42"),
    },
    Accent {
        name: "Pink",
        color: Some("#d56199"),
    },
    Accent {
        name: "Purple",
        color: Some("#9141ac"),
    },
];

/// One line of the About window: what it is, and what this machine has.
pub const SPECS: &[(&str, &str)] = &[
    ("Device name", "zbox"),
    ("Processor", "AMD Ryzen 7 7840U × 16"),
    ("Memory", "32.0 GiB"),
    ("Graphics", "AMD Radeon 780M"),
    ("Disk", "1.0 TB"),
    ("OS type", "64-bit"),
    ("Kernel", "Linux 6.17.2"),
    ("Windowing system", "zgui compositor"),
];

pub const OS_NAME: &str = "zgui OS";
pub const OS_VERSION: &str = "1.0 (Lighthouse)";

/// The first text in the Notes window.
pub const NOTE: &str = "Release checklist for zgui 0.2

Tag the release after the gallery passes every stability probe. \
Write the changelog from the merged pull requests, and thank the people \
who reported the layout bugs.

Ask Jonas to record the window manager demo for the announcement.";
