use zgui::prelude::*;
use zgui::{component, view};

use super::chord_chips::ChordChipsProps;
use super::keymap::Keymap;
use super::model::Row;

/// One keybinding of the inspected key. Those of the layer shown are filled in; a press
/// selects its row in the table.
#[component]
pub fn InspectorItem(keymap: Keymap, row: Row) -> impl IntoView {
    let command = Keymap::command(&row);
    let chord = row.chord.expect("the panel lists keys' keybindings");
    let id = row.id;
    let here = move || {
        let layer = keymap.layer();
        let key = keymap.inspected.get();
        (chord.first.mods == layer && Some(chord.first.key) == key).then(|| "true".to_owned())
    };

    view! {
        control(
            class = "keymap-insp-item",
            attr:data-here = here,
            a11y:label = {format!("{}, {}", command.title, chord.text())},
            on:click = move |_| keymap.focus_row(id)
        ) {
            row(class = "keymap-insp-item__top") {
                box(class = "keymap-dot", attr:data-cat = {Some(command.category.slug().to_owned())})
                box(class = "keymap-insp-item__title") {{command.title}}
            }
            ChordChips(chord = chord)
        }
    }
}
