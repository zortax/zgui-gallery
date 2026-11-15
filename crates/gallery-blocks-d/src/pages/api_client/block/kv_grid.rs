use zgui::prelude::*;
use zgui::{component, view};

use super::kv::{KV_ROW, KvList};
use super::kv_row::KvRowProps;

/// Which grid this is: the key column of Headers completes header names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GridKind {
    Params,
    Headers,
}

/// A key/value grid: a heading row, then one row per line and the empty line to type a new one
/// into.
///
/// The rows have one height and are placed by their transforms, so a new line slides in under
/// the one being typed and the lines under a removed one slide up. The port keeps its
/// scrollbar gutter, so the columns never narrow when the grid grows past it.
#[component]
pub fn KvGrid(list: KvList, kind: GridKind, on_edit: UnsyncCallback<()>) -> impl IntoView {
    let height = move || Some(format!("{}px", list.count() as f32 * KV_ROW));
    let (key, value) = match kind {
        GridKind::Params => ("Parameter", "Value"),
        GridKind::Headers => ("Header", "Value"),
    };

    view! {
        column(class = "apic-kv", a11y:role = {Role::Table}, a11y:label = key) {
            row(class = "apic-kv__head", a11y:role = {Role::Row}) {
                box(class = "apic-kv__check")
                text(class = "apic-kv__th") {{key}}
                text(class = "apic-kv__th") {{value}}
                text(class = "apic-kv__th") {"Description"}
                box(class = "apic-kv__action")
            }
            box(class = "apic-kv__port") {
                box(class = "apic-kv__rows", style:height = height) {
                    for id in move || list.mounted.get(), key = |id: &u32| *id {
                        KvRow(list = list, id = id, kind = kind, on_edit = on_edit)
                    }
                }
            }
        }
    }
}
