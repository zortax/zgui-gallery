//! The component that installs the selected theme.

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui_tokens::prelude::*;

use crate::theme::registry::GalleryTheme;
use crate::theme::state::{Overrides, ThemeState};

/// The sheet with the gallery's defaults for every non-token custom property.
const BASE_SHEET: &str = "gallery-theme-base";
/// The sheet with the active theme's declarations.
const VARS_SHEET: &str = "gallery-theme-vars";
/// The sheet with the active theme's component rules.
const EXTRAS_SHEET: &str = "gallery-theme-extras";

/// Puts the selected theme into the window, and keeps it there when the selection changes.
///
/// It provides a [`ThemeState`] for everything below it and wraps the children in a
/// `ThemeProvider`. Beside the provider's token sheet it keeps two sheets of its own: the theme's
/// full declarations on `:root`, and the theme's `extras.css`. Both are replaced in place, so a
/// switch keeps their position in the cascade and remounts nothing.
#[component]
pub fn GalleryThemeProvider(
    /// The selection to install.
    state: ThemeState,
    /// The window content.
    children: Children,
) -> impl IntoView {
    provide_local_context(state);
    install_stylesheet(BASE_SHEET, include_str!("base.css"));

    let sheets = |state: &ThemeState| {
        let theme = state.theme.get();
        let scheme = state.scheme.get();
        let overrides = state.overrides.get();
        (
            vars_sheet(theme, scheme, &overrides),
            theme.extras.to_owned(),
        )
    };
    let (vars, extras) = sheets(&state);
    let vars_guard = Stylesheet::install(VARS_SHEET, &vars);
    let extras_guard = Stylesheet::install(EXTRAS_SHEET, &extras);
    let following = RenderEffect::new(move |previous: Option<()>| {
        let (vars, extras) = sheets(&state);
        if previous.is_some() {
            if let Some(guard) = vars_guard.as_ref() {
                guard.replace(&vars);
            }
            if let Some(guard) = extras_guard.as_ref() {
                guard.replace(&extras);
            }
        }
    });
    on_cleanup_local(move || drop(following));

    let light = Signal::derive_local(move || state.light());
    let dark = Signal::derive_local(move || state.dark());
    let scheme = Signal::derive_local(move || state.scheme.get());
    let theme_id = move || Some(state.theme.get().id.to_owned());
    let scheme_name = move || Some(state.scheme.get().name().to_owned());

    view! {
        ThemeProvider(light = light, dark = dark, scheme = scheme) {
            box(class = "gallery-theme", attr:data-theme = theme_id, attr:data-scheme = scheme_name) {
                {children.into_view_once()}
            }
        }
    }
}

/// The `:root` sheet that carries every declaration of `theme` for `scheme`.
#[must_use]
pub fn vars_sheet(theme: &GalleryTheme, scheme: ColorScheme, overrides: &Overrides) -> String {
    let block = |declarations: &str, extra: &str| {
        format!(
            ":root {{\n{declarations}\n{}\n{extra}\n}}\n",
            overrides.both
        )
    };
    let mut css = String::new();
    if scheme.wants_light() {
        css.push_str(&block(theme.light_css(), &overrides.light));
    }
    if scheme.wants_dark() {
        let dark = block(theme.dark_css(), &overrides.dark);
        if scheme == ColorScheme::System {
            css.push_str("@media (prefers-color-scheme: dark) {\n");
            css.push_str(&dark);
            css.push_str("}\n");
        } else {
            css.push_str(&dark);
        }
    }
    css
}
