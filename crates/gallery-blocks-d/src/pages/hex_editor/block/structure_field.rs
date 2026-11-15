use zgui::prelude::*;
use zgui::{component, view};

use super::data::Node;
use super::decode::hex_offset;
use super::doc::HexDoc;

/// One field of the template: its name, its decoded value, and where it sits.
#[component]
pub fn StructureField(doc: HexDoc, node: Node, depth: usize) -> impl IntoView {
    let (start, len) = (node.start, node.len);
    // The field the caret is in, so the tree always says what is being looked at.
    let here = move || {
        let at = doc.anchor.get().min(doc.cursor.get());
        (at >= start && at < start + len).then(|| "true".to_owned())
    };
    let span = if len == 1 {
        "1 byte".to_owned()
    } else {
        format!("{len} bytes")
    };

    view! {
        control(
            class = "hexed-node hexed-node--field",
            tabindex = Focus::Sequential,
            a11y:role = {Role::TreeItem},
            a11y:label = format!("{}, {}, {span} at {}", node.name, node.value, hex_offset(start)),
            attr:data-band = Some(node.band.key().to_owned()),
            attr:data-part = Some(node.part.key().to_owned()),
            attr:data-depth = Some(depth.to_string()),
            attr:data-here = here,
            on:click = move |_| doc.select_range(start, len)
        ) {
            box(class = "hexed-node__swatch")
            text(class = "hexed-node__name") {{node.name.clone()}}
            text(class = "hexed-node__value") {{node.value.clone()}}
        }
    }
}
