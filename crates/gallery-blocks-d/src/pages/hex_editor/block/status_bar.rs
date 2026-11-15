use zgui::prelude::*;
use zgui::{component, view};

use super::data::location;
use super::decode::{grouped, hex_offset};
use super::doc::{HexDoc, Side};

/// The line under the editor: where the caret is, how much is selected, and the editing mode.
///
/// Every number has a slot sized for its widest value and tabular figures. The two words that
/// alternate — the mode and the column — are stacked in one cell each, with the inactive word
/// hidden, so the bar is as wide in every state.
#[component]
pub fn StatusBar(doc: HexDoc) -> impl IntoView {
    let offset = move || {
        let at = doc.cursor.get();
        format!("0x{} · {}", hex_offset(at), grouped(at))
    };
    let selection = move || {
        let n = doc.selected_len();
        if n == 1 {
            "1 byte".to_owned()
        } else {
            format!("{} bytes", grouped(n))
        }
    };
    let place = move || match location(doc.cursor.get()) {
        Some((chunk, Some(field))) => format!("{chunk} › {field}"),
        Some((chunk, None)) => chunk,
        None => String::new(),
    };
    let modified = move || match doc.modified_count() {
        0 => "No changes".to_owned(),
        1 => "1 byte modified".to_owned(),
        n => format!("{} bytes modified", grouped(n)),
    };
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let editing = move || on(!doc.read_only.get());
    let locked = move || on(doc.read_only.get());
    let hex = move || on(doc.side.get() == Side::Hex);
    let text = move || on(doc.side.get() == Side::Text);

    view! {
        row(class = "hexed-status", a11y:role = {Role::Status}) {
            row(class = "hexed-status__item") {
                text(class = "hexed-status__label") {"Offset"}
                text(class = "hexed-status__value hexed-status__value--offset") {{move || offset()}}
            }
            row(class = "hexed-status__item") {
                text(class = "hexed-status__label") {"Selection"}
                text(class = "hexed-status__value hexed-status__value--selection") {{move || selection()}}
            }
            text(class = "hexed-status__value hexed-status__value--place") {{move || place()}}
            text(class = "hexed-status__value hexed-status__value--modified") {{move || modified()}}
            stack(class = "hexed-status__slot") {
                text(class = "hexed-status__word", attr:data-on = hex) {"Hex"}
                text(class = "hexed-status__word", attr:data-on = text) {"Text"}
            }
            stack(class = "hexed-status__slot hexed-status__mode") {
                text(class = "hexed-status__word", attr:data-on = editing) {"Overwrite"}
                text(class = "hexed-status__word", attr:data-on = locked) {"Read-only"}
            }
        }
    }
}
