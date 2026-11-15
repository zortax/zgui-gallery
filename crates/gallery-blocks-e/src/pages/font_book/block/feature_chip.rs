use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;
use super::data::feature;

/// One feature, by its four-letter tag: pressed while it is on.
#[component]
pub fn FeatureChip(book: Book, tag: &'static str) -> impl IntoView {
    let on = Binding::controlled(
        Signal::derive_local(move || book.feature_on(tag)),
        move |_: bool| book.toggle_feature(tag),
    );

    view! {
        Toggle(
            pressed = on,
            variant = ToggleVariant::Outline,
            size = ToggleSize::Sm,
            label = format!("{tag}, {}", feature(tag).0),
            class = "fb-features__chip"
        ) {
            {tag}
        }
    }
}
