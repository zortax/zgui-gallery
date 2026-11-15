//! The Theme Gallery page: every theme, previewed with real components in its own token set.

mod mini;
mod tile;

use gallery_kit::prelude::*;
use gallery_kit::theme::{GalleryTheme, THEMES};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use tile::ThemeTileProps;

/// The name the page sheet is installed under.
const SHEET: &str = "gallery-tools-themes";

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

/// The themes whose name, tags or description hold every word of `query`.
fn matching(query: &str) -> Vec<&'static GalleryTheme> {
    let query = query.to_lowercase();
    THEMES
        .iter()
        .filter(|theme| {
            query.split_whitespace().all(|word| {
                theme.name.to_lowercase().contains(word)
                    || theme.description.to_lowercase().contains(word)
                    || theme.tags.iter().any(|tag| tag.contains(word))
            })
        })
        .collect()
}

#[component]
fn Page() -> impl IntoView {
    install_stylesheet(SHEET, include_str!("themes.css"));
    let query = RwSignal::new_local(String::new());
    let shown = Memo::new(move |_| matching(&query.get()));
    let count = move || {
        let shown = shown.with(Vec::len);
        if shown == THEMES.len() {
            format!("{shown} themes")
        } else {
            format!("{shown} of {} themes", THEMES.len())
        }
    };

    view! {
        DocPage(
            title = "Theme Gallery",
            lead = "Every gallery theme, previewed with live components. Themes change radius, density, type, shadows and motion as well as colour.",
            trail = vec!["Tools"],
            wide = true
        ) {
            column(class = "themes") {
                row(class = "themes__toolbar") {
                    Input(
                        value = query,
                        placeholder = "Filter by name or tag: glass, serif, dense, neon…",
                        label = "Filter themes",
                        class = "themes__filter"
                    )
                    text(class = "themes__count") {{count}}
                }
                Callout(kind = CalloutKind::Note, title = "Previews") {
                    Prose(text = "Each preview is wrapped in its own `ThemeProvider`. A theme's `extras.css` rules only take effect after you **Apply** it.")
                }
                box(class = "themes__grid") {
                    for theme in move || shown.get(), key = |theme: &&'static GalleryTheme| theme.id {
                        ThemeTile(theme = theme)
                    }
                }
                if move || shown.with(Vec::is_empty) {
                    column(class = "themes__empty") {
                        text(class = "themes__empty-title") {"No theme matches"}
                        Button(variant = ButtonVariant::Outline, on:click = move |_| query.set(String::new())) {"Clear the filter"}
                    }
                } else {}
            }
        }
    }
}
