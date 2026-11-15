use zgui::prelude::*;
use zgui::{component, view};

use super::item_row::{ItemRowProps, ROW};
use super::tree::Id;
use super::usage::Usage;

/// No more rows than this; the rest of a folder is too small to matter here.
const MOST: usize = 60;

/// The entries of the folder shown, largest first. Rows have one height and are placed by
/// `translateY` with a transition, so when sizes change during a scan, or an entry is
/// deleted, the rows slide to their new places instead of jumping.
#[component]
pub fn ItemList(usage: Usage) -> impl IntoView {
    let order = Memo::new(move |_| {
        let tree = usage.tree();
        let folder = usage.folder.get();
        usage.sizes.with(|s| {
            let mut ids: Vec<Id> = tree
                .node(folder)
                .children
                .iter()
                .copied()
                .filter(|&c| s.bytes(c) > 0)
                .collect();
            ids.sort_by(|a, b| s.bytes(*b).cmp(&s.bytes(*a)).then(a.cmp(b)));
            ids.truncate(MOST);
            ids
        })
    });
    // Keyed by identity (the volume and the entry), in a stable order, so a row is never
    // rebuilt when it only moves.
    let rows = Memo::new(move |_| {
        let volume = usage.volume.get();
        let mut ids: Vec<(usize, Id)> = order.get().into_iter().map(|id| (volume, id)).collect();
        ids.sort_unstable();
        ids
    });
    let height = move || format!("{}px", order.with(Vec::len) as f64 * ROW);

    view! {
        box(class = "dusage-list", a11y:role = {Role::List}, a11y:label = "Largest items") {
            box(class = "dusage-list__rows", style:height = move || Some(height())) {
                for row in move || rows.get(), key = |row: &(usize, Id)| *row {
                    ItemRow(usage = usage, id = row.1, order = order)
                }
            }
        }
    }
}
