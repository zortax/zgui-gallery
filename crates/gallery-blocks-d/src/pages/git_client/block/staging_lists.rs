use zgui::prelude::*;
use zgui::vocab::NodeId;
use zgui::{component, view};

use super::keys::staging_key;
use super::repo::Repo;
use super::staging::Slot;
use super::staging_row::StagingRowProps;

/// The unstaged and the staged files, as one column of fixed-height rows.
///
/// Every row is absolutely placed with `translateY` and keyed by its file, so a file that is
/// staged keeps its row, and the row slides down into the staged list while the rows after it
/// close up and the staged heading moves to make room; each list's height follows the same
/// way. The column scrolls in a region that keeps its scrollbar gutter at all times.
///
/// The column is one tab stop: the arrow keys move the selection through both lists, Space or
/// Enter moves the selected file to the other list, and `a11y:active_descendant` names it.
#[component]
pub fn StagingLists(repo: Repo) -> impl IntoView {
    let slots = Memo::new(move |_| repo.slots());
    let height = move || slots.with(|s| s.last().map_or(0.0, |last| last.y + 40.0));
    let active = move || {
        let node = repo.picked_row.get().and_then(|row| row.get());
        NodeId(node.map_or(0, |node| node.as_u64()))
    };

    view! {
        column(
            node_ref = repo.files,
            class = "gitc-stage",
            tabindex = Focus::Sequential,
            a11y:role = {Role::ListBox},
            a11y:label = "Changed files",
            a11y:description = "Arrows move the selection, Space stages or unstages",
            a11y:active_descendant = active,
            on:key_down = move |ev| {
                if staging_key(repo, ev) {
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            }
        ) {
            box(node_ref = repo.files_port, class = "gitc-stage__scroll") {
                box(class = "gitc-stage__rows", style:height = move || Some(format!("{}px", height()))) {
                    for slot in move || slots.get(), key = |slot: &Slot| slot.key.clone() {
                        StagingRow(repo = repo, slots = slots, key = slot.key.clone())
                    }
                }
            }
        }
    }
}
