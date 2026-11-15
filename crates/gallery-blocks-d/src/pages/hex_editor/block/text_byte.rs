use zgui::prelude::*;
use zgui::{component, view};

use super::data::band_at;
use super::decode::glyph;
use super::doc::Side;
use super::line::Line;

/// One byte in the text column: the character it is, or a dot when it is not printable.
#[component]
pub fn TextByte(line: Line, col: usize) -> impl IntoView {
    let band = band_at(line.base + col).map(|(band, _)| band.key().to_owned());
    let byte = move || line.values.with(|v| v[col]);

    view! {
        box(
            class = "hexed-char",
            attr:data-band = band,
            attr:data-dot = move || (glyph(byte()) == '·').then(|| "true".to_owned()),
            attr:data-selected = move || line.selection_at(col),
            attr:data-caret = move || line.caret_at(col, Side::Text),
            attr:data-modified = move || Line::flag(line.modified, col),
            attr:data-found = move || Line::flag(line.found, col),
            on:pointer_down = move |ev| {
                if ev.primary {
                    line.press(col, Side::Text, ev.modifiers.shift());
                }
            },
            on:pointer_enter = move |_| line.drag_over(col)
        ) {
            text {{move || glyph(byte()).to_string()}}
        }
    }
}
