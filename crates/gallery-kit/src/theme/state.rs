//! Which theme and scheme the window shows.

use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui_ui_tokens::{ColorScheme, Theme};

use crate::theme::registry::{GalleryTheme, THEMES};

/// Declarations laid over the active theme, written by the theme builder.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Overrides {
    /// Declarations for both schemes.
    pub both: String,
    /// Declarations for the light scheme only.
    pub light: String,
    /// Declarations for the dark scheme only.
    pub dark: String,
}

impl Overrides {
    /// Whether nothing is overridden.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.both.is_empty() && self.light.is_empty() && self.dark.is_empty()
    }
}

/// The theme selection, shared through context by everything below the provider.
#[derive(Copy, Clone)]
pub struct ThemeState {
    /// The active theme.
    pub theme: RwSignal<&'static GalleryTheme, LocalStorage>,
    /// The scheme the window presents in.
    pub scheme: RwSignal<ColorScheme, LocalStorage>,
    /// Declarations from the theme builder, laid over the theme.
    pub overrides: RwSignal<Overrides, LocalStorage>,
}

impl ThemeState {
    /// A selection that starts at `theme` in `scheme`.
    #[must_use]
    pub fn new(theme: &'static GalleryTheme, scheme: ColorScheme) -> Self {
        Self {
            theme: RwSignal::new_local(theme),
            scheme: RwSignal::new_local(scheme),
            overrides: RwSignal::new_local(Overrides::default()),
        }
    }

    /// The light token set, with the overrides applied. Tracks the theme and the overrides.
    #[must_use]
    pub fn light(&self) -> Theme {
        let theme = self.theme.get();
        self.overrides.with(|extra| {
            Theme::light()
                .with_css(theme.light_css())
                .with_css(&extra.both)
                .with_css(&extra.light)
        })
    }

    /// The dark token set, with the overrides applied. Tracks the theme and the overrides.
    #[must_use]
    pub fn dark(&self) -> Theme {
        let theme = self.theme.get();
        self.overrides.with(|extra| {
            Theme::dark()
                .with_css(theme.dark_css())
                .with_css(&extra.both)
                .with_css(&extra.dark)
        })
    }

    /// Moves to the theme `step` places along the registry, wrapping at either end.
    pub fn cycle(&self, step: isize) {
        let current = self.theme.get_untracked();
        let index = THEMES
            .iter()
            .position(|theme| theme == current)
            .unwrap_or(0);
        let count = THEMES.len() as isize;
        let next = (index as isize + step).rem_euclid(count) as usize;
        self.theme.set(&THEMES[next]);
    }

    /// Moves Light → Dark → System → Light.
    pub fn cycle_scheme(&self) {
        self.scheme.update(|scheme| {
            *scheme = match scheme {
                ColorScheme::Light => ColorScheme::Dark,
                ColorScheme::Dark => ColorScheme::System,
                _ => ColorScheme::Light,
            };
        });
    }
}

/// The selection from the nearest [`GalleryThemeProvider`](crate::theme::GalleryThemeProvider).
///
/// # Panics
///
/// Panics outside a provider.
#[must_use]
pub fn use_theme_state() -> ThemeState {
    use_local_context::<ThemeState>().expect("a GalleryThemeProvider is above this component")
}
