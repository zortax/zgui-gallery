use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::{RenderEffect, UnsyncCallback};
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::prelude::*;

use super::reader::{Reader, flag};
use super::tool_button::ToolButtonProps;

/// The find bar, floating over the top of the pages, so opening it moves nothing.
///
/// It is mounted while it is open and through its fade out (`Presence`). The count has a slot
/// as wide as "No matches" with "3 of 17" in the same cell, so the arrows beside it never move.
#[component]
pub fn SearchBar(reader: Reader) -> impl IntoView {
    let surface = NodeRef::new();
    view! {
        Presence(present = reader.search.open, surface = surface) {
            FindBar(reader = reader, surface = surface)
        }
    }
}

#[component]
fn FindBar(reader: Reader, surface: NodeRef) -> impl IntoView {
    let presence = use_presence();
    let field = reader.search.field;
    // The field takes the focus, with its text selected, as soon as it exists.
    let focus = RenderEffect::new(move |_| {
        if field.get().is_some() {
            field.focus();
            field.select_all();
        }
    });
    on_cleanup_local(move || drop(focus));
    let query = Binding::controlled(
        Signal::derive_local(move || reader.search.query.get()),
        move |text: String| reader.set_query(text),
    );
    let none = move || reader.hit_count().is_none_or(|c| c != "No matches");
    let count = move || {
        reader
            .hit_count()
            .filter(|c| c != "No matches")
            .unwrap_or_default()
    };
    let no_hits = Signal::derive_local(move || reader.search.hits.with(Vec::is_empty));

    view! {
        row(
            class = "reader-find",
            node_ref = surface,
            attr:data-state = move || presence.map(|p| p.state_name().to_owned()),
            a11y:role = {Role::Search},
            on:key_down = move |ev| match &ev.key {
                Key::Named(NamedKey::Enter) => {
                    reader.step_hit(!ev.modifiers.shift());
                    ev.prevent_default();
                }
                Key::Named(NamedKey::Escape) => {
                    reader.close_search();
                    ev.prevent_default();
                    ev.stop_propagation();
                }
                _ => {}
            }
        ) {
            Lucide(icon = lucide::SEARCH, size = IconSize::Sm)
            Input(
                node_ref = field,
                value = query,
                placeholder = "Find in document",
                label = "Find in document",
                class = "reader-find__input"
            )
            // "No matches" and the count share one cell.
            box(class = "reader-find__count", a11y:live = zgui::vocab::Live::Polite) {
                text(attr:data-shown = move || flag(none())) {{count}}
                text(class = "reader-find__none", attr:data-shown = move || flag(!none())) {"No matches"}
            }
            ToolButton(
                icon = lucide::CHEVRON_UP,
                label = "Previous match",
                keys = "Shift+Enter",
                disabled = no_hits,
                on_press = UnsyncCallback::new(move |()| reader.step_hit(false))
            )
            ToolButton(
                icon = lucide::CHEVRON_DOWN,
                label = "Next match",
                keys = "Enter",
                disabled = no_hits,
                on_press = UnsyncCallback::new(move |()| reader.step_hit(true))
            )
            ToolButton(
                icon = lucide::X,
                label = "Close",
                keys = "Esc",
                on_press = UnsyncCallback::new(move |()| reader.close_search())
            )
        }
    }
}
