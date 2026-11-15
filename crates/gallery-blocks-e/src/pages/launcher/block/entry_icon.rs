use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

/// An app's, a command's or a file's icon: a glyph on a tile of the thing's own colour.
#[component]
pub fn EntryIcon(
    #[prop(into)] icon: Signal<&'static str, LocalStorage>,
    #[prop(into)] tint: Signal<&'static str, LocalStorage>,
    #[prop(default = false)] large: bool,
) -> impl IntoView {
    view! {
        box(
            class = "launcher-icon",
            attr:data-large = large.then(|| "true".to_owned()),
            style:background-color = move || Some(tint.get().to_owned())
        ) {
            Lucide(icon = icon, size = if large { IconSize::Lg } else { IconSize::Sm })
        }
    }
}
