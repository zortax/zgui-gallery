//! The Transfers block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::transfers::TransfersProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/transfers.rs",
    "block/client.rs",
    "block/lifecycle.rs",
    "block/swarm.rs",
    "block/commands.rs",
    "block/transfer.rs",
    "block/pieces.rs",
    "block/peers.rs",
    "block/spec.rs",
    "block/ordering.rs",
    "block/limits.rs",
    "block/adding.rs",
    "block/draft.rs",
    "block/format.rs",
    "block/rng.rs",
    "block/header_bar.rs",
    "block/tool_button.rs",
    "block/speed_limits.rs",
    "block/limit_row.rs",
    "block/alt_row.rs",
    "block/filter_pane.rs",
    "block/filter_item.rs",
    "block/transfer_list.rs",
    "block/list_head.rs",
    "block/sort_header.rs",
    "block/transfer_row.rs",
    "block/row_facts.rs",
    "block/row_toggle.rs",
    "block/number_cell.rs",
    "block/rate_line.rs",
    "block/progress_cell.rs",
    "block/transfer_menu.rs",
    "block/remove_dialog.rs",
    "block/add_dialog.rs",
    "block/hint_line.rs",
    "block/detail_pane.rs",
    "block/general_tab.rs",
    "block/pieces_map.rs",
    "block/piece_layer.rs",
    "block/fact.rs",
    "block/peers_tab.rs",
    "block/peer_row.rs",
    "block/files_tab.rs",
    "block/file_tree.rs",
    "block/file_row.rs",
    "block/speed_tab.rs",
    "block/trace.rs",
    "block/readout.rs",
    "block/status_bar.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Transfers",
            lead = "A download client: a live queue with filters and counts, and a resizable pane with \
                    the selected transfer's pieces, peers, files and speed graph.",
            trail = vec!["Blocks", "System"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                Transfers()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "resizable") {"Resizable"}
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "menu") {"Menu"}
                    PageLink(to = "alert-dialog") {"Alert Dialog"}
                    PageLink(to = "dialog") {"Dialog"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "slider") {"Slider"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "checkbox") {"Checkbox"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "toast") {"Toast"}
                    PageLink(to = "button") {"Button"}
                }
                Prose(text = "Rows are placed with `translateY` and a transition, so re-sorting \
                    and filtering animate.")
            }
        }
    }
}
