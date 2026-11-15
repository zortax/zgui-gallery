use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

use super::add_dialog::AddDialogProps;
use super::client::Client;
use super::detail_pane::DetailPaneProps;
use super::filter_pane::FilterPaneProps;
use super::header_bar::HeaderBarProps;
use super::remove_dialog::RemoveDialogProps;
use super::status_bar::StatusBarProps;
use super::transfer_list::TransferListProps;

/// A download client in the manner of qBittorrent and Transmission: torrents and plain
/// downloads in one queue, filtered from the sidebar, with the selected transfer's pieces,
/// peers, files and speed in a pane under the list.
#[component]
pub fn Transfers() -> impl IntoView {
    install_stylesheet("block-transfers", include_str!("block.css"));
    let client = Client::new();

    view! {
        column(class = "xfer") {
            HeaderBar(client = client)
            row(class = "xfer__body") {
                FilterPane(client = client)
                // The list and the details share the height. Only the user's drag of the
                // divider changes how.
                ResizablePanelGroup(
                    direction = Orientation::Vertical,
                    label = "Transfers and details",
                    class = "xfer__split"
                ) {
                    ResizablePanel(default_size = 56.0, min_size = 30.0, label = "Transfers") {
                        TransferList(client = client)
                    }
                    ResizableHandle(label = "Resize the details pane", class = "xfer__divider")
                    ResizablePanel(default_size = 44.0, min_size = 30.0, max_size = 64.0, label = "Details") {
                        DetailPane(client = client)
                    }
                }
            }
            StatusBar(client = client)
            AddDialog(client = client)
            RemoveDialog(client = client)
        }
    }
}
