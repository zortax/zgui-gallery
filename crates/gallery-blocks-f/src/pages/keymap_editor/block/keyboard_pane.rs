use zgui::prelude::*;
use zgui::{component, view};

use super::board::BoardProps;
use super::inspector::InspectorProps;
use super::keymap::Keymap;
use super::legend::LegendProps;

/// The drawn keyboard with its colour key under it, and the panel that says what the key
/// pointed at or pressed runs.
#[component]
pub fn KeyboardPane(keymap: Keymap) -> impl IntoView {
    view! {
        row(class = "keymap-deck") {
            column(class = "keymap-deck__main") {
                Board(keymap = keymap)
                Legend()
            }
            Inspector(keymap = keymap)
        }
    }
}
