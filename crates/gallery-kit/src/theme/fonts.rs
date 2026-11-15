//! The fonts the themes name, compiled into the binary.
//!
//! A CSS `@font-face` rule registers nothing in zgui. A family becomes available by registering
//! its bytes under a family name, before the window opens.

use std::sync::Arc;

use zgui::prelude::*;

macro_rules! font {
    ($file:literal) => {
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/fonts/",
            $file
        ))
    };
}

/// Every vendored face, with the family it registers under. The faces are static instances at
/// weights 400, 500, 600 and 700: a family then has a real face for each weight a theme names. All
/// of them are under the SIL Open Font License; the license texts are in `assets/fonts/licenses`.
pub const FONT_FAMILIES: &[(&str, &[u8])] = &[
    ("Geist", font!("Geist-400.ttf")),
    ("Geist", font!("Geist-500.ttf")),
    ("Geist", font!("Geist-600.ttf")),
    ("Geist", font!("Geist-700.ttf")),
    ("Geist Mono", font!("GeistMono-400.ttf")),
    ("Geist Mono", font!("GeistMono-500.ttf")),
    ("Geist Mono", font!("GeistMono-600.ttf")),
    ("Geist Mono", font!("GeistMono-700.ttf")),
    ("Inter", font!("Inter-400.ttf")),
    ("Inter", font!("Inter-500.ttf")),
    ("Inter", font!("Inter-600.ttf")),
    ("Inter", font!("Inter-700.ttf")),
    ("JetBrains Mono", font!("JetBrainsMono-400.ttf")),
    ("JetBrains Mono", font!("JetBrainsMono-500.ttf")),
    ("JetBrains Mono", font!("JetBrainsMono-600.ttf")),
    ("JetBrains Mono", font!("JetBrainsMono-700.ttf")),
    ("Space Grotesk", font!("SpaceGrotesk-400.ttf")),
    ("Space Grotesk", font!("SpaceGrotesk-500.ttf")),
    ("Space Grotesk", font!("SpaceGrotesk-600.ttf")),
    ("Space Grotesk", font!("SpaceGrotesk-700.ttf")),
    ("Newsreader", font!("Newsreader-400.ttf")),
    ("Newsreader", font!("Newsreader-500.ttf")),
    ("Newsreader", font!("Newsreader-600.ttf")),
    ("Newsreader", font!("Newsreader-700.ttf")),
    ("Nunito", font!("Nunito-400.ttf")),
    ("Nunito", font!("Nunito-500.ttf")),
    ("Nunito", font!("Nunito-600.ttf")),
    ("Nunito", font!("Nunito-700.ttf")),
    ("Newsreader", font!("Newsreader-400-italic.ttf")),
    ("VT323", font!("VT323.ttf")),
];

/// The system fonts, with every vendored family registered on top.
///
/// # Panics
///
/// Panics when a vendored file does not parse, which a test rules out.
#[must_use]
pub fn gallery_fonts() -> Fonts {
    let fonts = Fonts::system();
    for (family, bytes) in FONT_FAMILIES {
        fonts
            .register(Arc::new(*bytes), Some(family))
            .unwrap_or_else(|error| panic!("the {family} font does not load: {error}"));
    }
    fonts
}
