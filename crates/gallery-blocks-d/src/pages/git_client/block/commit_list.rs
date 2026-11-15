use zgui::prelude::*;
use zgui::vocab::NodeId;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::commit_row::CommitRowProps;
use super::graph_cell::LANE;
use super::keys::history_key;
use super::repo::{Op, ROW, Repo};

/// Every commit, newest first, one fixed-height row each with its lanes drawn beside it.
///
/// Only the rows on screen exist: `VirtualList` builds a row from its position as it scrolls
/// in. The graph column is as wide as the widest row's lanes, worked out once for the whole
/// history, so every row's subject starts at the same place.
///
/// The list is one tab stop. The arrow keys, Page Up/Down, Home and End move the selection and
/// `a11y:active_descendant` names the selected row to a reader; rows take no focus of their own.
#[component]
pub fn CommitList(repo: Repo) -> impl IntoView {
    let count = Signal::derive_local(move || repo.commits.with(Vec::len));
    let active = move || {
        let node = repo.current_row.get().and_then(|row| row.get());
        NodeId(node.map_or(0, |node| node.as_u64()))
    };
    let width = move || {
        let columns = repo.graph.with(|g| g.columns).max(1);
        Some(format!("{}px", f32::from(columns) * LANE + 12.0))
    };
    // While a fetch or a pull runs, the history it may change dims; it stays where it is.
    let stale =
        move || matches!(repo.op.get(), Some(Op::Fetch | Op::Pull)).then(|| "true".to_owned());

    view! {
        column(
            node_ref = repo.list,
            class = "gitc-commits",
            tabindex = Focus::Sequential,
            var:--gitc-graph-w = width,
            attr:data-stale = stale,
            a11y:role = {Role::Grid},
            a11y:label = "Commits",
            a11y:description = "Arrows move the selection",
            a11y:active_descendant = active,
            on:key_down = move |ev| {
                if history_key(repo, ev) {
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            }
        ) {
            row(class = "gitc-commits__head") {
                text(class = "gitc-col gitc-col--graph") {"Graph"}
                text(class = "gitc-col gitc-col--subject") {"Description"}
                text(class = "gitc-col gitc-col--author") {"Author"}
                text(class = "gitc-col gitc-col--date") {"Date"}
                text(class = "gitc-col gitc-col--hash") {"Commit"}
            }
            VirtualList(
                count = count,
                row_size = ROW,
                overscan = 6,
                label = "History",
                node_ref = repo.port,
                class = "gitc-commits__rows",
                row = move |index: usize| view! { CommitRow(repo = repo, index = index) }
            )
        }
    }
}
