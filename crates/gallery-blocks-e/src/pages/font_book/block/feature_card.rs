use zgui::prelude::*;
use zgui::{component, view};

use super::book::Book;
use super::feature_chip::FeatureChipProps;

/// The OpenType features the family has that a reader can switch, as toggles that try them
/// in the sample. Kerning and the standard ligatures start on, because a shaper applies them
/// unless told otherwise.
#[component]
pub fn FeatureCard(book: Book) -> impl IntoView {
    let tags = move || book.spec().features.to_vec();

    view! {
        column(class = "fb-info__card fb-features") {
            text(class = "fb-info__title") {"OpenType features"}
            row(class = "fb-features__chips", a11y:role = {Role::Toolbar}, a11y:label = "Features") {
                for tag in move || tags(), key = |tag: &&'static str| *tag {
                    FeatureChip(book = book, tag = tag)
                }
            }
        }
    }
}
