use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::format::grouped;
use super::session::Session;

/// Find spans by function name or source path. Matching spans keep their colour and the rest
/// dim; Enter selects the next match and Shift+Enter the one before.
///
/// The count is a slot of fixed width, so "No match" and "1,204 spans" take the same room.
#[component]
pub fn FindField(session: Session) -> impl IntoView {
    let summary = move || {
        if session.matches.with(Option::is_none) {
            return String::new();
        }
        match session.match_count.get() {
            0 => "No match".to_owned(),
            1 => "1 span".to_owned(),
            n => format!("{} spans", grouped(n)),
        }
    };
    let none = Signal::derive_local(move || session.match_count.get() == 0);

    view! {
        InputGroup(class = "prof-find") {
            InputGroupAddon { Lucide(icon = lucide::SEARCH) }
            InputGroupInput(
                value = session.query,
                placeholder = "Find spans",
                node_ref = session.find_field,
                class = "prof-find__input",
                a11y:label = "Find spans",
                a11y:description = "A function name such as layout, or part of a source path",
                on:key_down = move |ev| match &ev.key {
                    Key::Named(NamedKey::Enter) => {
                        session.find(!ev.modifiers.shift());
                        ev.prevent_default();
                    }
                    Key::Named(NamedKey::Escape) => {
                        session.query.set(String::new());
                        ev.prevent_default();
                    }
                    _ => {}
                }
            )
            InputGroupAddon(align = InputGroupAddonAlign::InlineEnd, class = "prof-find__end") {
                text(class = "prof-find__summary") {{move || summary()}}
                InputGroupButton(
                    size = InputGroupButtonSize::IconXs,
                    disabled = none,
                    class = "prof-find__prev",
                    a11y:label = "Previous match",
                    on:click = move |_| session.find(false)
                ) {
                    Lucide(icon = lucide::CHEVRON_UP)
                }
                InputGroupButton(
                    size = InputGroupButtonSize::IconXs,
                    disabled = none,
                    class = "prof-find__next",
                    a11y:label = "Next match",
                    on:click = move |_| session.find(true)
                ) {
                    Lucide(icon = lucide::CHEVRON_DOWN)
                }
            }
        }
    }
}
