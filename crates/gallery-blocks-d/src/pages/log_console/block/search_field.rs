use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::console::Console;
use super::line::grouped;

/// A count in at most five characters: `9,999`, then `12k`.
fn compact(n: usize) -> String {
    if n < 10_000 {
        grouped(n)
    } else {
        format!("{}k", n / 1000)
    }
}

/// Search the messages the list shows. Matches are highlighted in the rows; Enter selects the
/// next one and Shift+Enter the one before.
///
/// The count to the right has a slot of fixed width, sized for "9,999 / 9,999"; larger counts
/// are given in thousands ("12k / 65k"), so "No matches" and every count take the same room
/// and the arrows never move.
#[component]
pub fn SearchField(console: Console) -> impl IntoView {
    let summary = move || {
        if console.query.with(String::is_empty) {
            return String::new();
        }
        let total = console.matches.with(Vec::len);
        match (total, console.found.get()) {
            (0, _) => "No matches".to_owned(),
            (n, Some(i)) => format!("{} / {}", compact(i + 1), compact(n)),
            (n, None) => format!("{} found", compact(n)),
        }
    };
    let none = Signal::derive_local(move || console.matches.with(Vec::is_empty));
    let value = Binding::controlled(console.query, move |query: String| console.set_query(query));

    view! {
        InputGroup(class = "logcon-find") {
            InputGroupAddon { Lucide(icon = lucide::SEARCH) }
            InputGroupInput(
                value = value,
                placeholder = "Search messages",
                node_ref = console.search,
                class = "logcon-find__input",
                a11y:label = "Search messages",
                a11y:description = "Enter moves to the next match, Shift+Enter to the previous one",
                on:key_down = move |ev| match &ev.key {
                    Key::Named(NamedKey::Enter) => {
                        console.find(!ev.modifiers.shift());
                        ev.prevent_default();
                    }
                    Key::Named(NamedKey::Escape) if !console.query.with_untracked(String::is_empty) => {
                        console.set_query(String::new());
                        ev.prevent_default();
                    }
                    _ => {}
                }
            )
            InputGroupAddon(align = InputGroupAddonAlign::InlineEnd, class = "logcon-find__end") {
                text(class = "logcon-find__count") {{move || summary()}}
                InputGroupButton(
                    size = InputGroupButtonSize::IconXs,
                    disabled = none,
                    class = "logcon-find__prev",
                    a11y:label = "Previous match",
                    on:click = move |_| console.find(false)
                ) {
                    Lucide(icon = lucide::CHEVRON_UP)
                }
                InputGroupButton(
                    size = InputGroupButtonSize::IconXs,
                    disabled = none,
                    class = "logcon-find__next",
                    a11y:label = "Next match",
                    on:click = move |_| console.find(true)
                ) {
                    Lucide(icon = lucide::CHEVRON_DOWN)
                }
            }
        }
    }
}
