use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::book::Book;
use super::data::Collection;

/// One collection in the sidebar, with how many families it holds whatever the search.
///
/// Only the selected collection is a tab stop; the sidebar's arrow keys reach the others.
#[component]
pub fn CollectionItem(book: Book, collection: Collection, node: NodeRef) -> impl IntoView {
    let selected = move || book.collection.get() == collection;
    let count = move || book.count(collection);

    view! {
        control(
            class = "fb-place",
            node_ref = node,
            tabindex = move || if selected() { Focus::Sequential } else { Focus::Programmatic },
            attr:data-selected = move || selected().then(|| "true".to_owned()),
            a11y:role = {Role::Tab},
            a11y:label = collection.name(),
            a11y:selected = move || selected(),
            on:click = move |_| book.navigate(collection)
        ) {
            Lucide(icon = collection.icon(), size = IconSize::Sm, class = "fb-place__icon")
            text(class = "fb-place__label") {{collection.name()}}
            text(class = "fb-place__count") {{move || count().to_string()}}
        }
    }
}
