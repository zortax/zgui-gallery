use zgui::prelude::*;

use super::data::{ACCENTS, WALLPAPERS};

/// Which side of a title bar the window buttons are on.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Buttons {
    /// Round buttons on the right, as GNOME draws them.
    Right,
    /// Coloured lights on the left, as macOS draws them.
    Left,
}

/// What Settings changes. The desktop reads these as it draws, so a change shows at once.
#[derive(Copy, Clone)]
pub struct Prefs {
    /// Index into `WALLPAPERS`.
    pub wallpaper: RwSignal<usize, LocalStorage>,
    /// Index into `ACCENTS`.
    pub accent: RwSignal<usize, LocalStorage>,
    pub buttons: RwSignal<Buttons, LocalStorage>,
    pub magnify: RwSignal<bool, LocalStorage>,
    pub show_icons: RwSignal<bool, LocalStorage>,
}

impl Prefs {
    pub fn new() -> Self {
        Self {
            wallpaper: RwSignal::new_local(0),
            accent: RwSignal::new_local(0),
            buttons: RwSignal::new_local(Buttons::Right),
            magnify: RwSignal::new_local(true),
            show_icons: RwSignal::new_local(true),
        }
    }

    /// The next background, from the desktop's menu.
    pub fn next_wallpaper(self) {
        self.wallpaper.update(|w| *w = (*w + 1) % WALLPAPERS.len());
    }

    /// The accent colour, or `None` for the theme's own.
    pub fn accent_color(self) -> Option<&'static str> {
        ACCENTS[self.accent.get()].color
    }
}
