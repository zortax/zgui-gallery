//! A miniature window painted in a theme's colours.

use zgui::prelude::*;
use zgui::{component, view};

use crate::theme::registry::GalleryTheme;
use crate::theme::swatch::swatch;

/// The name the preview sheet is installed under.
const SHEET: &str = "gallery-theme-preview";

/// A small window drawn in `theme`'s colours: a side panel, a heading, two lines of text, a
/// button and three status dots. It reads the colours from the theme's CSS text, so it shows a
/// theme without installing it.
#[component]
pub fn ThemePreview(
    /// The theme to paint.
    theme: &'static GalleryTheme,
    /// Whether to paint the dark surface.
    #[prop(into)]
    dark: Signal<bool, zgui::reactive::LocalStorage>,
    /// Classes merged after the preview's own.
    #[prop(into, optional)]
    class: Classes,
) -> impl IntoView {
    install_stylesheet(SHEET, include_str!("preview.css"));
    let colours = Memo::new(move |_| {
        if dark.get() {
            swatch(theme.dark_css())
        } else {
            swatch(theme.light_css())
        }
    });
    let pick = move |read: fn(&crate::theme::Swatch) -> String| move || Some(colours.with(read));

    view! {
        row(
            class = "theme-preview",
            class = class,
            style:background-color = pick(|c| c.background.clone()),
            style:border-color = pick(|c| c.border.clone())
        ) {
            column(
                class = "theme-preview__side",
                style:background-color = pick(|c| c.sidebar.clone())
            ) {
                box(class = "theme-preview__dot", style:background-color = pick(|c| c.primary.clone())) {}
                box(class = "theme-preview__line", style:background-color = pick(|c| c.muted.clone())) {}
                box(class = "theme-preview__line theme-preview__line--short", style:background-color = pick(|c| c.muted.clone())) {}
            }
            column(class = "theme-preview__main") {
                box(class = "theme-preview__heading", style:background-color = pick(|c| c.foreground.clone())) {}
                box(
                    class = "theme-preview__card",
                    style:background-color = pick(|c| c.card.clone()),
                    style:border-color = pick(|c| c.border.clone())
                ) {
                    box(class = "theme-preview__line", style:background-color = pick(|c| c.muted.clone())) {}
                    box(class = "theme-preview__line theme-preview__line--short", style:background-color = pick(|c| c.muted.clone())) {}
                }
                row(class = "theme-preview__foot") {
                    box(class = "theme-preview__button", style:background-color = pick(|c| c.primary.clone())) {}
                    box(class = "theme-preview__tone", style:background-color = pick(|c| c.tones[0].clone())) {}
                    box(class = "theme-preview__tone", style:background-color = pick(|c| c.tones[1].clone())) {}
                    box(class = "theme-preview__tone", style:background-color = pick(|c| c.tones[2].clone())) {}
                }
            }
        }
    }
}
