//! The Profiler block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::profiler::ProfilerProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/profiler.rs",
    "block/session.rs",
    "block/navigate.rs",
    "block/picking.rs",
    "block/toolbar.rs",
    "block/tool_button.rs",
    "block/find_field.rs",
    "block/frame_strip.rs",
    "block/strip_plot.rs",
    "block/strip_bars.rs",
    "block/timeline.rs",
    "block/timeline_head.rs",
    "block/ruler.rs",
    "block/ticks.rs",
    "block/frame_band.rs",
    "block/tracks.rs",
    "block/track_row.rs",
    "block/gesture.rs",
    "block/pointer.rs",
    "block/geometry.rs",
    "block/frame_grid.rs",
    "block/span_layer.rs",
    "block/focus_layer.rs",
    "block/span_labels.rs",
    "block/span_label.rs",
    "block/span_mark.rs",
    "block/readout.rs",
    "block/bottom_panel.rs",
    "block/stats_table.rs",
    "block/stats_head.rs",
    "block/stats_row.rs",
    "block/flame_graph.rs",
    "block/flame_node.rs",
    "block/span_details.rs",
    "block/span_family.rs",
    "block/status_bar.rs",
    "block/capture.rs",
    "block/generate.rs",
    "block/stats.rs",
    "block/icicle.rs",
    "block/format.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Profiler",
            lead = "A frame profiler with a frame-time strip, a zoomable flame chart per thread, \
                    statistics and an aggregated flame graph.",
            trail = vec!["Blocks", "Developer"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "780px") {
                Profiler()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "button-group") {"Button Group"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "kbd") {"Kbd"}
                    PageLink(to = "separator") {"Separator"}
                    PageLink(to = "motion") {"Motion"}
                }
                Prose(text = "The flame chart is drawn on canvases that only receive the spans in view. \
                    Canvas draws no text, so span names and ruler labels are elements laid \
                    over it.")
            }
        }
    }
}
