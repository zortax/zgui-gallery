//! One theme in the gallery: its name, tags, description, shape and two previews.

use gallery_kit::theme::{GalleryTheme, Schemes, use_theme_state};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::mini::MiniPreviewProps;
use crate::pages::theme_facts::Facts;

/// A card about one theme.
#[component]
pub(super) fn ThemeTile(theme: &'static GalleryTheme) -> impl IntoView {
    let state = use_theme_state();
    let active = Memo::new(move |_| state.theme.get().id == theme.id);
    let facts = Facts::of(theme);
    let summary = facts.summary(theme);
    let heading = format!("\"{}\", sans-serif", facts.heading);
    // A face with one weight is drawn at that weight rather than smeared into a fake bold.
    let weight = (facts.heading == "VT323").then(|| "400".to_owned());
    let apply = move |_: &mut EventCx<'_, events::Click>| state.theme.set(theme);
    let tags = theme
        .tags
        .iter()
        .map(|tag| view! { Badge(variant = BadgeVariant::Outline) {{*tag}} }.into_view())
        .collect::<Vec<_>>();
    let both = theme.schemes == Schemes::Both;

    view! {
        column(
            class = "theme-tile",
            attr:data-active = move || active.get().then(|| "true".to_owned())
        ) {
            row(class = "theme-tile__head") {
                column(class = "theme-tile__title") {
                    text(class = "theme-tile__name", style:font-family = Some(heading), style:font-weight = weight) {{theme.name}}
                    row(class = "theme-tile__tags") { {tags} }
                }
                if move || active.get() {
                    Badge(variant = BadgeVariant::Success, class = "theme-tile__active") {"Active"}
                } else {
                    Button(size = ButtonSize::Sm, class = "theme-tile__apply", on:click = apply) {"Apply"}
                }
            }
            text(class = "theme-tile__description") {{theme.description}}
            text(class = "theme-tile__facts") {{summary}}
            row(class = "theme-tile__previews") {
                if move || both {
                    MiniPreview(theme = theme, dark = false)
                } else {}
                MiniPreview(theme = theme, dark = true)
            }
        }
    }
}
