use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::part_menu::PartMenuProps;
use super::part_table::PartTableProps;
use super::partition_map::PartitionMapProps;
use super::partitioner::Partitioner;

/// The bar and the table, which show the same pieces and share one selection and one context
/// menu. A right press on a piece selects it first, so the menu is about what is under the
/// pointer.
#[component]
pub fn Workspace(parts: Partitioner) -> impl IntoView {
    view! {
        ContextMenu {
            ContextMenuTrigger(class = "dpart-work") {
                PartitionMap(parts = parts)
                PartTable(parts = parts)
            }
            ContextMenuContent(class = "dpart-menu") { PartMenu(parts = parts) }
        }
    }
}
