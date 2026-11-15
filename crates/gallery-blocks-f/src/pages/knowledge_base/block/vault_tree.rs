use zgui::prelude::*;
use zgui::{component, view};

use super::kb::Kb;
use super::keys::on_tree_key;
use super::tree_row::TreeRowProps;
use super::vault::{ROW, Row};

/// The folders and notes of the vault, one row each.
///
/// Every row has the same height and is placed at its index with a transform, so unfolding a
/// folder, a new note and a rename that sorts a note elsewhere slide the rows to their places.
/// The region keeps its scrollbar's gutter at all times, so the rows do not narrow when the
/// tree grows taller than it.
///
/// The tree is one stop for Tab. It keeps the focus while the keys walk its rows, and names the
/// row they are on to a screen reader.
#[component]
pub fn VaultTree(kb: Kb) -> impl IntoView {
    let height = move || Some(format!("{}px", kb.rows.with(Vec::len) as f32 * ROW));
    view! {
        scroll(
            node_ref = kb.tree,
            class = "kb-tree",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Tree},
            a11y:label = "Vault",
            a11y:description = "Arrows move between notes, Enter opens, F2 renames",
            a11y:active_descendant = move || kb.tree_item.id(),
            on:key_down = move |ev| on_tree_key(kb, ev)
        ) {
            box(class = "kb-tree__rows", style:height = height) {
                for row in move || kb.rows.get(), key = |row: &Row| row.entry {
                    TreeRow(kb = kb, row = row)
                }
            }
        }
    }
}
