use zgui::prelude::*;
use zgui::{component, view};

use super::keycap::KeycapProps;
use super::keymap::Keymap;
use super::layout::CAPS;

/// The keyboard: a grid of quarter-unit columns with every key spanning its real width.
///
/// It is a stop for Tab. While it has the focus every key pressed only lights up and shows what
/// it runs, so it doubles as a way to try a combination out: the keys go no further, the
/// window's own shortcuts included. Tab still moves on.
#[component]
pub fn Board(keymap: Keymap) -> impl IntoView {
    view! {
        box(
            class = "keymap-board",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Group},
            a11y:label = "Keyboard",
            a11y:description = "Press keys to see what they run",
            on:key_down = move |ev| {
                if matches!(ev.key, Key::Named(NamedKey::Tab)) && !ev.modifiers.control() {
                    return;
                }
                keymap.press_key(ev);
                ev.prevent_default();
                ev.stop_propagation();
            }
        ) {
            {{CAPS
                .iter()
                .map(|cap| view! { Keycap(keymap = keymap, cap = cap) }.into_view())
                .collect::<Vec<_>>()}}
        }
    }
}
