use zgui::prelude::*;
use zgui::{component, view};

use super::decode::Reading;
use super::doc::HexDoc;

/// One reading of the inspector: its type, and the value of the bytes at the selection's start.
#[component]
pub fn InspectorRow(doc: HexDoc, reading: Reading) -> impl IntoView {
    let value = move || {
        let at = doc.selection().0;
        let little = doc.little_endian.get();
        doc.bytes.with(|b| reading.read(&b[at..], little))
    };

    view! {
        row(
            class = "hexed-reading",
            attr:data-missing = move || value().is_none().then(|| "true".to_owned())
        ) {
            text(class = "hexed-reading__label") {{reading.label()}}
            text(class = "hexed-reading__value") {{move || value().unwrap_or_else(|| "—".to_owned())}}
        }
    }
}
