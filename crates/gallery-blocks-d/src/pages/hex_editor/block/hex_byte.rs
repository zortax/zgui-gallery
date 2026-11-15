use zgui::prelude::*;
use zgui::{component, view};

use super::data::band_at;
use super::doc::Side;
use super::line::Line;

/// One byte in the hex column: two nibbles, so the caret can sit on either.
#[component]
pub fn HexByte(line: Line, col: usize) -> impl IntoView {
    let doc = line.doc;
    let (band, part) = band_at(line.base + col).map_or((None, None), |(band, part)| {
        (Some(band.key().to_owned()), Some(part.key().to_owned()))
    });
    let digit = move |shift: u8| {
        let byte = line.values.with(|v| v[col]);
        char::from(b"0123456789ABCDEF"[usize::from((byte >> shift) & 0x0F)]).to_string()
    };
    // The nibble the next digit overwrites, drawn as a block caret.
    let typing = move |half: u8| {
        (line.caret.get() == Some(col)
            && doc.side.get() == Side::Hex
            && doc.nibble.get() == half
            && doc.focused.get())
        .then(|| "true".to_owned())
    };

    view! {
        box(
            class = "hexed-byte",
            attr:data-band = band,
            attr:data-part = part,
            attr:data-split = (col == 7).then(|| "true".to_owned()),
            attr:data-selected = move || line.selection_at(col),
            attr:data-caret = move || line.caret_at(col, Side::Hex),
            attr:data-modified = move || Line::flag(line.modified, col),
            attr:data-found = move || Line::flag(line.found, col),
            on:pointer_down = move |ev| {
                if ev.primary {
                    line.press(col, Side::Hex, ev.modifiers.shift());
                }
            },
            on:pointer_enter = move |_| line.drag_over(col)
        ) {
            text(class = "hexed-nibble", attr:data-typing = move || typing(0)) {{move || digit(4)}}
            text(class = "hexed-nibble", attr:data-typing = move || typing(1)) {{move || digit(0)}}
        }
    }
}
