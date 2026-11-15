use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::decode::{Reading, hex_offset};
use super::doc::HexDoc;
use super::inspector_row::InspectorRowProps;
use super::png::crc32;

/// The bytes at the start of the selection, read as every common type.
///
/// Every row is always there. A reading the file is too short for says so in its own row, and
/// the values sit in columns of fixed width with tabular figures, so moving the caret changes
/// text and nothing else.
#[component]
pub fn Inspector(doc: HexDoc) -> impl IntoView {
    // The byte order is a two-way choice, so the toggle group is controlled from a bool.
    let order = Binding::controlled(
        Signal::derive_local(move || {
            vec![if doc.little_endian.get() { "le" } else { "be" }.to_owned()]
        }),
        move |value: Vec<String>| match value.first().map(String::as_str) {
            Some("le") => doc.little_endian.set(true),
            Some("be") => doc.little_endian.set(false),
            _ => {}
        },
    );
    let at = move || format!("0x{}", hex_offset(doc.selection().0));
    let checksum = move || {
        let (lo, hi) = doc.selection();
        format!("0x{:08X}", doc.bytes.with(|b| crc32(&b[lo..=hi])))
    };
    let rows = Reading::ALL
        .iter()
        .map(|reading| view! { InspectorRow(doc = doc, reading = *reading) }.into_view())
        .collect::<Vec<_>>();

    view! {
        column(class = "hexed-inspector") {
            row(class = "hexed-pane-head") {
                text(class = "hexed-pane-head__title") {"Inspector"}
                text(class = "hexed-inspector__at") {{move || at()}}
                spacer()
                text(class = "hexed-pane-head__meta") {"Selection CRC-32"}
                text(class = "hexed-inspector__crc") {{move || checksum()}}
                ToggleGroup(
                    value = order,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Byte order",
                    class = "hexed-order"
                ) {
                    ToggleGroupItem(value = "le", label = "Little-endian", class = "hexed-order__le") {"LE"}
                    ToggleGroupItem(value = "be", label = "Big-endian", class = "hexed-order__be") {"BE"}
                }
            }
            box(class = "hexed-inspector__grid", a11y:role = {Role::Table}, a11y:label = "Values") {
                {rows}
            }
        }
    }
}
