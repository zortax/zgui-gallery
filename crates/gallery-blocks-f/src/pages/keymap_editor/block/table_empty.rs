use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::*;

/// What floats over the table when the search and the filters leave no row. It is mounted
/// only then, and through its fade out (`Presence`), so it never lies over rows.
#[component]
pub fn TableEmpty(#[prop(into)] empty: Signal<bool, LocalStorage>) -> impl IntoView {
    let surface = NodeRef::new();
    view! {
        Presence(present = empty, surface = surface) {
            EmptyNote(surface = surface)
        }
    }
}

#[component]
fn EmptyNote(surface: NodeRef) -> impl IntoView {
    let presence = use_presence();
    view! {
        column(
            node_ref = surface,
            class = "keymap-empty",
            attr:data-state = move || presence.map(|p| p.state_name().to_owned())
        ) {
            text(class = "keymap-empty__title") {"No keybindings match"}
            text(class = "keymap-empty__hint") {"Try fewer words, another keystroke, or turn a filter off."}
        }
    }
}
