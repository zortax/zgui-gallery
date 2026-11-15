//! The library: the families bundled with the application, and the ones Discover offers.

use gallery_kit::icons::lucide;

use super::repertoire::{
    GEIST, GEIST_MONO, INTER, JETBRAINS_MONO, LATIN_1, NEWSREADER, NUNITO, SPACE_GROTESK, VT323,
};

/// How a family is classified, as its badge shows.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Class {
    Sans,
    Serif,
    Mono,
    Display,
    Script,
}

impl Class {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sans => "Sans",
            Self::Serif => "Serif",
            Self::Mono => "Mono",
            Self::Display => "Display",
            Self::Script => "Script",
        }
    }
}

/// One family, as its fonts describe it.
pub struct Spec {
    pub name: &'static str,
    /// The `font-family` that sets it. A family that is not installed names a generic family
    /// after itself, so it previews in a system font until it is.
    pub stack: &'static str,
    pub class: Class,
    /// Monospaced, serif or display, for the smart collections; the class is only one of them.
    pub mono: bool,
    pub serif: bool,
    pub display: bool,
    pub weights: &'static [u16],
    /// The weights that also have an italic.
    pub italics: &'static [u16],
    pub designer: &'static str,
    pub version: &'static str,
    pub format: &'static str,
    /// The OpenType features a reader can switch, in the order the info panel lists them.
    pub features: &'static [&'static str],
    pub repertoire: &'static [(u32, u32)],
    /// Whether it ships with the application (or else is on offer in Discover).
    pub bundled: bool,
}

impl Spec {
    pub fn styles(&self) -> usize {
        self.weights.len() + self.italics.len()
    }

    /// "1 style", "5 styles".
    pub fn styles_label(&self) -> String {
        match self.styles() {
            1 => "1 style".to_owned(),
            n => format!("{n} styles"),
        }
    }

    /// How many characters the family maps.
    pub fn glyph_count(&self) -> usize {
        self.repertoire
            .iter()
            .map(|(first, last)| (last - first + 1) as usize)
            .sum()
    }

    pub fn has_italic(&self, weight: u16) -> bool {
        self.italics.contains(&weight)
    }

    /// The available weight nearest to `weight`, the lighter one on a tie.
    pub fn nearest_weight(&self, weight: u16) -> u16 {
        self.weights
            .iter()
            .copied()
            .min_by_key(|w| (w.abs_diff(weight), *w))
            .unwrap_or(400)
    }
}

const FOUR: &[u16] = &[400, 500, 600, 700];
const BOTH: &[u16] = &[400, 700];

pub const FAMILIES: &[Spec] = &[
    Spec {
        name: "Geist",
        stack: "\"Geist\"",
        class: Class::Sans,
        mono: false,
        serif: false,
        display: false,
        weights: FOUR,
        italics: &[],
        designer: "Vercel with Basement Studio",
        version: "1.800",
        format: "TrueType, 4 static faces",
        features: &["kern", "liga", "frac", "pnum", "tnum"],
        repertoire: GEIST,
        bundled: true,
    },
    Spec {
        name: "Geist Mono",
        stack: "\"Geist Mono\"",
        class: Class::Mono,
        mono: true,
        serif: false,
        display: false,
        weights: FOUR,
        italics: &[],
        designer: "Vercel with Basement Studio",
        version: "1.701",
        format: "TrueType, 4 static faces",
        features: &["frac"],
        repertoire: GEIST_MONO,
        bundled: true,
    },
    Spec {
        name: "Inter",
        stack: "\"Inter\"",
        class: Class::Sans,
        mono: false,
        serif: false,
        display: false,
        weights: FOUR,
        italics: &[],
        designer: "Rasmus Andersson",
        version: "4.001",
        format: "TrueType, 4 static faces",
        features: &["kern", "calt", "frac", "pnum", "tnum"],
        repertoire: INTER,
        bundled: true,
    },
    Spec {
        name: "JetBrains Mono",
        stack: "\"JetBrains Mono\"",
        class: Class::Mono,
        mono: true,
        serif: false,
        display: false,
        weights: FOUR,
        italics: &[],
        designer: "Philipp Nurullin, Konstantin Bulenkov",
        version: "2.211",
        format: "TrueType, 4 static faces",
        features: &["calt", "frac"],
        repertoire: JETBRAINS_MONO,
        bundled: true,
    },
    Spec {
        name: "Newsreader",
        stack: "\"Newsreader\"",
        class: Class::Serif,
        mono: false,
        serif: true,
        display: false,
        weights: FOUR,
        italics: &[400],
        designer: "Production Type",
        version: "1.003",
        format: "TrueType, 5 static faces",
        features: &["kern", "liga", "pnum", "tnum"],
        repertoire: NEWSREADER,
        bundled: true,
    },
    Spec {
        name: "Nunito",
        stack: "\"Nunito\"",
        class: Class::Sans,
        mono: false,
        serif: false,
        display: false,
        weights: FOUR,
        italics: &[],
        designer: "Vernon Adams, Jacques Le Bailly",
        version: "3.602",
        format: "TrueType, 4 static faces",
        features: &["kern", "liga", "calt", "frac"],
        repertoire: NUNITO,
        bundled: true,
    },
    Spec {
        name: "Space Grotesk",
        stack: "\"Space Grotesk\"",
        class: Class::Display,
        mono: false,
        serif: false,
        display: true,
        weights: FOUR,
        italics: &[],
        designer: "Florian Karsten",
        version: "2.000",
        format: "TrueType, 4 static faces",
        features: &["kern", "liga", "frac", "pnum", "tnum"],
        repertoire: SPACE_GROTESK,
        bundled: true,
    },
    Spec {
        name: "VT323",
        stack: "\"VT323\"",
        class: Class::Mono,
        mono: true,
        serif: false,
        display: true,
        weights: &[400],
        italics: &[],
        designer: "Peter Hull",
        version: "2.000",
        format: "TrueType, 1 face",
        features: &["liga", "dlig", "frac", "sups", "ordn", "zero"],
        repertoire: VT323,
        bundled: true,
    },
    Spec {
        name: "Atkinson Hyperlegible",
        stack: "\"Atkinson Hyperlegible\", sans-serif",
        class: Class::Sans,
        mono: false,
        serif: false,
        display: false,
        weights: BOTH,
        italics: BOTH,
        designer: "Applied Design Works for the Braille Institute",
        version: "1.006",
        format: "TrueType, 4 static faces",
        features: &["kern", "frac", "tnum"],
        repertoire: LATIN_1,
        bundled: false,
    },
    Spec {
        name: "Caveat",
        stack: "\"Caveat\", cursive",
        class: Class::Script,
        mono: false,
        serif: false,
        display: true,
        weights: FOUR,
        italics: &[],
        designer: "Pablo Impallari",
        version: "1.500",
        format: "TrueType, 4 static faces",
        features: &["kern", "liga", "calt"],
        repertoire: LATIN_1,
        bundled: false,
    },
    Spec {
        name: "Fira Code",
        stack: "\"Fira Code\", monospace",
        class: Class::Mono,
        mono: true,
        serif: false,
        display: false,
        weights: FOUR,
        italics: &[],
        designer: "Nikita Prokopov, after Carrois Apostrophe",
        version: "6.200",
        format: "TrueType, 4 static faces",
        features: &["calt", "zero", "ss01", "ss02", "frac"],
        repertoire: LATIN_1,
        bundled: false,
    },
    Spec {
        name: "IBM Plex Sans",
        stack: "\"IBM Plex Sans\", sans-serif",
        class: Class::Sans,
        mono: false,
        serif: false,
        display: false,
        weights: FOUR,
        italics: FOUR,
        designer: "Mike Abbink with Bold Monday",
        version: "3.200",
        format: "TrueType, 8 static faces",
        features: &["kern", "liga", "zero", "ss01", "tnum", "pnum"],
        repertoire: LATIN_1,
        bundled: false,
    },
    Spec {
        name: "Lora",
        stack: "\"Lora\", serif",
        class: Class::Serif,
        mono: false,
        serif: true,
        display: false,
        weights: FOUR,
        italics: FOUR,
        designer: "Olga Karpushina, Cyreal",
        version: "3.008",
        format: "TrueType, 8 static faces",
        features: &["kern", "liga", "onum", "lnum"],
        repertoire: LATIN_1,
        bundled: false,
    },
    Spec {
        name: "Playfair Display",
        stack: "\"Playfair Display\", serif",
        class: Class::Display,
        mono: false,
        serif: true,
        display: true,
        weights: FOUR,
        italics: FOUR,
        designer: "Claus Eggers Sørensen",
        version: "1.202",
        format: "TrueType, 8 static faces",
        features: &["kern", "liga", "dlig", "onum", "lnum", "smcp"],
        repertoire: LATIN_1,
        bundled: false,
    },
    Spec {
        name: "Source Serif 4",
        stack: "\"Source Serif 4\", serif",
        class: Class::Serif,
        mono: false,
        serif: true,
        display: false,
        weights: FOUR,
        italics: FOUR,
        designer: "Frank Grießhammer for Adobe",
        version: "4.005",
        format: "TrueType, 8 static faces",
        features: &["kern", "liga", "onum", "tnum", "smcp", "frac"],
        repertoire: LATIN_1,
        bundled: false,
    },
    Spec {
        name: "Space Mono",
        stack: "\"Space Mono\", monospace",
        class: Class::Mono,
        mono: true,
        serif: false,
        display: false,
        weights: BOTH,
        italics: BOTH,
        designer: "Colophon Foundry",
        version: "1.001",
        format: "TrueType, 4 static faces",
        features: &["kern", "zero"],
        repertoire: LATIN_1,
        bundled: false,
    },
];

/// Every family is under the SIL Open Font License.
pub const LICENSE: &str = "SIL OFL 1.1";

/// The user's own collection, by family index.
pub const BRAND_NAME: &str = "Halcyon brand";
pub const BRAND: &[usize] = &[0, 1, 4];

/// Families added recently, oldest first, and the user's favourites, by family index.
pub const RECENT: &[usize] = &[6, 7];
pub const FAVOURITES: &[usize] = &[2, 3, 4];

/// What the preview first says.
pub const SAMPLE: &str = "Sphinx of black quartz, judge my vow.";

/// The waterfall's sizes, in pixels.
pub const WATERFALL: &[u16] = &[12, 16, 24, 36, 48, 72];

pub const SIZE_RANGE: (f64, f64) = (8.0, 144.0);

/// What each weight is called.
pub fn weight_name(weight: u16) -> &'static str {
    match weight {
        500 => "Medium",
        600 => "Semibold",
        700 => "Bold",
        _ => "Regular",
    }
}

/// What an OpenType feature does, and whether a shaper applies it without being asked.
pub fn feature(tag: &str) -> (&'static str, bool) {
    match tag {
        "kern" => ("Kerning", true),
        "liga" => ("Standard ligatures", true),
        "calt" => ("Contextual alternates", true),
        "dlig" => ("Discretionary ligatures", false),
        "frac" => ("Fractions", false),
        "tnum" => ("Tabular figures", false),
        "pnum" => ("Proportional figures", false),
        "onum" => ("Old-style figures", false),
        "lnum" => ("Lining figures", false),
        "zero" => ("Slashed zero", false),
        "sups" => ("Superscript", false),
        "ordn" => ("Ordinals", false),
        "smcp" => ("Small capitals", false),
        "ss01" => ("Stylistic set 1", false),
        "ss02" => ("Stylistic set 2", false),
        _ => ("Feature", false),
    }
}

/// The sidebar's places.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Collection {
    All,
    Recent,
    Favourites,
    Monospace,
    Serif,
    Display,
    Brand,
    Discover,
}

impl Collection {
    pub const ALL: [Self; 8] = [
        Self::All,
        Self::Recent,
        Self::Favourites,
        Self::Monospace,
        Self::Serif,
        Self::Display,
        Self::Brand,
        Self::Discover,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::All => "All Fonts",
            Self::Recent => "Recently Added",
            Self::Favourites => "Favorites",
            Self::Monospace => "Monospace",
            Self::Serif => "Serif",
            Self::Display => "Display",
            Self::Brand => BRAND_NAME,
            Self::Discover => "Discover",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::All => lucide::LIBRARY_BIG,
            Self::Recent => lucide::CLOCK_3,
            Self::Favourites => lucide::STAR,
            Self::Monospace => lucide::SQUARE_TERMINAL,
            Self::Serif => lucide::FEATHER,
            Self::Display => lucide::SPARKLES,
            Self::Brand => lucide::FOLDER,
            Self::Discover => lucide::CLOUD_DOWNLOAD,
        }
    }
}
