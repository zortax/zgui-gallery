use zgui::prelude::*;
use zgui::{component, view};

use super::data::ROW_BYTES;
use super::decode::hex_offset;
use super::doc::HexDoc;
use super::hex_byte::HexByteProps;
use super::line::Line;
use super::text_byte::TextByteProps;

/// One row of sixteen bytes: the offset, the hex column and the text column.
///
/// The last row of a file is usually short. It still lays out sixteen slots, empty ones at the
/// end, so its text column starts where every other row's does.
#[component]
pub fn HexRow(doc: HexDoc, row: usize) -> impl IntoView {
    let line = Line::new(doc, row);
    let count = (doc.len() - line.base).min(ROW_BYTES);
    let current = move || line.caret.get().is_some().then(|| "true".to_owned());

    let hex = (0..ROW_BYTES)
        .map(|col| {
            if col < count {
                AnyView::new(view! { HexByte(line = line, col = col) })
            } else {
                AnyView::new(view! { box(class = "hexed-byte hexed-byte--empty") })
            }
        })
        .collect::<Vec<_>>();
    let text = (0..count)
        .map(|col| view! { TextByte(line = line, col = col) }.into_view())
        .collect::<Vec<_>>();

    view! {
        row(class = "hexed-row", attr:data-current = current) {
            text(class = "hexed-row__offset") {{hex_offset(line.base)}}
            row(class = "hexed-row__hex") {{hex}}
            row(class = "hexed-row__text") {{text}}
        }
    }
}
