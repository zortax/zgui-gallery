//! The Disk Usage block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::disk_usage::DiskUsageProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/disk_usage.rs",
    "block/usage.rs",
    "block/scanning.rs",
    "block/navigation.rs",
    "block/motion.rs",
    "block/collecting.rs",
    "block/dragging.rs",
    "block/modes.rs",
    "block/tree.rs",
    "block/kind.rs",
    "block/filter.rs",
    "block/rect.rs",
    "block/squarify.rs",
    "block/frame.rs",
    "block/paint.rs",
    "block/format.rs",
    "block/title_bar.rs",
    "block/volume_meter.rs",
    "block/start_screen.rs",
    "block/volume_card.rs",
    "block/browser.rs",
    "block/toolbar.rs",
    "block/tool_button.rs",
    "block/crumbs.rs",
    "block/crumb.rs",
    "block/filter_chips.rs",
    "block/filter_chip.rs",
    "block/crowded.rs",
    "block/stage.rs",
    "block/folder_layer.rs",
    "block/kind_layer.rs",
    "block/edge_layer.rs",
    "block/collected_layer.rs",
    "block/labels.rs",
    "block/cell_label.rs",
    "block/hover_ring.rs",
    "block/sun_view.rs",
    "block/sun_layer.rs",
    "block/sun_marks.rs",
    "block/sun_names.rs",
    "block/sun_name.rs",
    "block/sunburst.rs",
    "block/view_switch.rs",
    "block/scan_track.rs",
    "block/info_bar.rs",
    "block/side_pane.rs",
    "block/item_list.rs",
    "block/item_row.rs",
    "block/collector.rs",
    "block/collected_row.rs",
    "block/delete_dialog.rs",
    "block/drag_ghost.rs",
    "block/status_bar.rs",
    "block/data.rs",
    "block/builder.rs",
    "block/home.rs",
    "block/home_files.rs",
    "block/projects.rs",
    "block/media.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Disk Usage",
            lead = "A disk usage analyser with a squarified treemap and a sunburst, folder \
                    drill-down and a collector you drag items into for cleanup.",
            trail = vec!["Blocks", "System"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                DiskUsage()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "alert-dialog") {"Alert Dialog"}
                    PageLink(to = "breadcrumb") {"Breadcrumb"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "toast") {"Toast"}
                }
                Prose(text = "The treemap and sunburst are drawn on canvases, one per file type, \
                    with `Brush::Inherited` so the stylesheet colours them. Names are elements \
                    laid over the canvas, and hit testing is done by hand.")
            }
        }
    }
}
