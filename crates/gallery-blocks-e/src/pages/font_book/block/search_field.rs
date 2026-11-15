use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::book::Book;

/// A fuzzy search over family names: `jbm` finds JetBrains Mono, `grot` Space Grotesk.
#[component]
pub fn SearchField(book: Book) -> impl IntoView {
    // The field writes through `search`, which narrows the list straight away.
    let query = Binding::controlled(
        Signal::derive_local(move || book.query.get()),
        move |text: String| book.search(text),
    );
    let empty = Signal::derive_local(move || book.query.with(String::is_empty));

    view! {
        InputGroup(class = "fb-search") {
            InputGroupAddon { Lucide(icon = lucide::SEARCH) }
            InputGroupInput(value = query, placeholder = "Search", a11y:label = "Search families")
            // Always there, so the field never changes width; disabled while empty.
            InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                InputGroupButton(
                    size = InputGroupButtonSize::IconXs,
                    disabled = empty,
                    class = "fb-search__clear",
                    a11y:label = "Clear search",
                    on:click = move |_| book.search(String::new())
                ) {
                    Lucide(icon = lucide::X)
                }
            }
        }
    }
}
