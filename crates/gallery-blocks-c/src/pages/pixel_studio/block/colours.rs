//! The primary and secondary colours, and the palette.

use zgui::prelude::*;

use super::rgb::Rgb;
use super::studio::Studio;

impl Studio {
    pub fn set_primary(self, ink: u8) {
        Studio::put(self.primary, ink);
    }

    pub fn set_secondary(self, ink: u8) {
        Studio::put(self.secondary, ink);
    }

    /// Trades the primary and the secondary colour.
    pub fn swap_colours(self) {
        let primary = self.primary.get_untracked();
        self.primary.set(self.secondary.get_untracked());
        self.secondary.set(primary);
    }

    pub fn colour(self, ink: u8) -> Rgb {
        self.palette
            .with(|p| p.get(usize::from(ink)).copied())
            .unwrap_or(Rgb(0))
    }

    /// Changes a palette entry. Every pixel that uses it changes with it, because pixels hold
    /// palette indices. The editor commits once, when it closes.
    pub fn set_colour(self, ink: u8, rgb: Rgb) {
        let same = self
            .sprite
            .with_untracked(|s| s.palette.get(usize::from(ink)) == Some(&rgb));
        if !same {
            self.sprite.update(|s| s.palette[usize::from(ink)] = rgb);
        }
    }
}
