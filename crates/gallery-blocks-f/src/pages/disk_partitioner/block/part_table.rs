use zgui::prelude::*;
use zgui::{component, view};

use super::model::SegKey;
use super::partitioner::Partitioner;
use super::table_head::TableHeadProps;
use super::table_row::{ROW_H, TableRowProps};

/// The bar's pieces as a table, in disk order. The headings stick to the top of the scrolled
/// rows; each row is placed by a transform from its index, so a partition made or deleted
/// slides the rows after it. The rows follow the queue, not a drag in progress: a drag changes
/// the sizes in them, and a piece of free space it opens or closes comes or goes when it ends.
///
/// The table is one stop for Tab and keeps the focus while the arrow keys walk its rows, which
/// it names as its active descendant; a press on the bar hands it the focus too.
///
/// Mount point, Unused and Flags are the columns to go when the table is too narrow for all.
#[component]
pub fn PartTable(parts: Partitioner) -> impl IntoView {
    let keys = move || {
        parts
            .rows
            .with(|rows| rows.iter().map(|s| s.key).collect::<Vec<_>>())
    };
    let height = move || Some(format!("{}px", parts.rows.with(Vec::len) as f32 * ROW_H));
    // The ruler is as wide as every column needs at the table's type size. When the table is
    // narrower than that (large type, a narrow window), the low-priority columns step aside
    // instead of the table scrolling sideways.
    let ruler = NodeRef::new();
    let need = ruler.observe_border_size();
    let have = parts.table_port.observe_border_size();
    let compact = move || match (need.get(), have.get()) {
        (Some(need), Some(have)) => (need.width.0 > have.width.0).then(|| "true".to_owned()),
        _ => None,
    };

    view! {
        box(class = "dpart-table__ruler", node_ref = ruler)
        scroll(
            node_ref = parts.table_port,
            class = "dpart-table",
            attr:data-compact = compact,
            tabindex = Focus::Sequential,
            a11y:role = {Role::Grid},
            a11y:label = "Partitions",
            a11y:active_descendant = move || parts.active_row.id(),
            on:key_down = move |ev| parts.on_key(ev)
        ) {
            TableHead()
            box(class = "dpart-table__rows", style:height = height) {
                for key in move || keys(), key = |k: &SegKey| *k {
                    TableRow(parts = parts, key = key)
                }
            }
        }
    }
}
