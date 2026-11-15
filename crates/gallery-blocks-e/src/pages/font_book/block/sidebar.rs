use zgui::prelude::*;
use zgui::{component, view};

use super::book::Book;
use super::collection_item::CollectionItemProps;
use super::data::Collection;
use super::search_field::SearchFieldProps;

/// The search over family names, and the collections with how many families each holds.
///
/// The collections are one tab stop: the selected one takes the focus, and the arrow keys
/// move the selection (and the focus with it) up and down.
#[component]
pub fn Sidebar(book: Book) -> impl IntoView {
    let refs = StoredValue::new_local(Collection::ALL.map(|_| NodeRef::new()));
    let item = move |collection: Collection| {
        let at = Collection::ALL
            .iter()
            .position(|c| *c == collection)
            .unwrap_or(0);
        let node = refs.with_value(|refs| refs[at]);
        view! { CollectionItem(book = book, collection = collection, node = node) }.into_view()
    };
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        let all = Collection::ALL;
        let at = all
            .iter()
            .position(|c| *c == book.collection.get_untracked())
            .unwrap_or(0);
        let next = match &ev.key {
            Key::Named(NamedKey::ArrowDown) => (at + 1).min(all.len() - 1),
            Key::Named(NamedKey::ArrowUp) => at.saturating_sub(1),
            Key::Named(NamedKey::Home) => 0,
            Key::Named(NamedKey::End) => all.len() - 1,
            _ => return,
        };
        book.navigate(all[next]);
        refs.with_value(|refs| refs[next].focus());
        ev.prevent_default();
    };

    view! {
        column(class = "fb-sidebar") {
            SearchField(book = book)
            column(
                class = "fb-sidebar__places",
                a11y:role = {Role::TabList},
                a11y:label = "Collections",
                on:key_down = on_key
            ) {
                text(class = "fb-sidebar__heading") {"Library"}
                {item(Collection::All)}
                {item(Collection::Recent)}
                {item(Collection::Favourites)}
                text(class = "fb-sidebar__heading") {"Smart Collections"}
                {item(Collection::Monospace)}
                {item(Collection::Serif)}
                {item(Collection::Display)}
                text(class = "fb-sidebar__heading") {"My Collections"}
                {item(Collection::Brand)}
                text(class = "fb-sidebar__heading") {"Online"}
                {item(Collection::Discover)}
            }
        }
    }
}
