use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::tree::Tree;

/// Narrows the tree to the names that contain the text, with every match's ancestors open.
/// Escape clears it; the down arrow goes on into the tree.
#[component]
pub fn TreeFilter(tree: Tree) -> impl IntoView {
    let empty = Signal::derive_local(move || !tree.filtering());
    let value = Binding::controlled(tree.filter, move |text: String| tree.filter.set(text));

    view! {
        InputGroup(class = "sqlw-filter") {
            InputGroupAddon { Lucide(icon = lucide::SEARCH) }
            InputGroupInput(
                value = value,
                placeholder = "Filter tables, columns…",
                class = "sqlw-filter__input",
                a11y:label = "Filter the database explorer",
                on:key_down = move |ev| match &ev.key {
                    Key::Named(NamedKey::Escape) if tree.filtering() => {
                        tree.filter.set(String::new());
                        ev.prevent_default();
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        tree.list.focus();
                        ev.prevent_default();
                    }
                    _ => {}
                }
            )
            InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                InputGroupButton(
                    size = InputGroupButtonSize::IconXs,
                    disabled = empty,
                    class = "sqlw-filter__clear",
                    a11y:label = "Clear the filter",
                    on:click = move |_| tree.filter.set(String::new())
                ) {
                    Lucide(icon = lucide::X)
                }
            }
        }
    }
}
