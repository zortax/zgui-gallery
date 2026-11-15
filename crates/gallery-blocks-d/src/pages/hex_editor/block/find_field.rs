use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::decode::{grouped, pattern};
use super::doc::HexDoc;

/// Find bytes: hex pairs such as `49 44 41 54`, or text such as `IDAT`.
///
/// Enter moves to the next match and Shift+Enter to the one before. The count to the right is a
/// slot of fixed width, so "No matches" and "12 of 140" take the same room.
#[component]
pub fn FindField(doc: HexDoc) -> impl IntoView {
    let summary = move || {
        if pattern(&doc.query.get()).is_none() {
            return String::new();
        }
        let total = doc.matches.with(Vec::len);
        match (total, doc.found.get()) {
            (0, _) => "No match".to_owned(),
            (n, Some(i)) if i < n => format!("{} / {}", grouped(i + 1), grouped(n)),
            (n, _) => format!("{} found", grouped(n)),
        }
    };
    let none = Signal::derive_local(move || doc.matches.with(Vec::is_empty));

    view! {
        InputGroup(class = "hexed-find") {
            InputGroupAddon { Lucide(icon = lucide::SEARCH) }
            InputGroupInput(
                value = doc.query,
                placeholder = "Find",
                node_ref = doc.find_field,
                class = "hexed-find__input",
                a11y:label = "Find bytes",
                a11y:description = "Hex pairs such as 49 44 41 54, or text such as IDAT",
                on:key_down = move |ev| {
                    if ev.key == Key::Named(NamedKey::Enter) {
                        doc.find(!ev.modifiers.shift());
                        ev.prevent_default();
                    }
                }
            )
            InputGroupAddon(align = InputGroupAddonAlign::InlineEnd, class = "hexed-find__end") {
                text(class = "hexed-find__summary") {{move || summary()}}
                InputGroupButton(
                    size = InputGroupButtonSize::IconXs,
                    disabled = none,
                    class = "hexed-find__prev",
                    a11y:label = "Previous match",
                    on:click = move |_| doc.find(false)
                ) {
                    Lucide(icon = lucide::CHEVRON_UP)
                }
                InputGroupButton(
                    size = InputGroupButtonSize::IconXs,
                    disabled = none,
                    class = "hexed-find__next",
                    a11y:label = "Next match",
                    on:click = move |_| doc.find(true)
                ) {
                    Lucide(icon = lucide::CHEVRON_DOWN)
                }
            }
        }
    }
}
