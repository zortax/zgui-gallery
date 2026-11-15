//! The monospace family of the active gallery theme, for zgui-terminal, which takes its fonts
//! from its configuration rather than from CSS.

use gallery_kit::theme::use_theme_state;
use zgui::prelude::*;

/// A reader of the theme's families that can be called from an effect.
#[must_use]
pub(crate) fn theme_mono_signal() -> Signal<Vec<String>, LocalStorage> {
    let theme = use_theme_state().theme;
    Signal::derive_local(move || families(theme.get().mono_font))
}

fn families(first: &str) -> Vec<String> {
    let mut families = vec![first.to_owned()];
    for fallback in ["JetBrains Mono", "Geist Mono", "monospace"] {
        if fallback != first {
            families.push(fallback.to_owned());
        }
    }
    families
}
