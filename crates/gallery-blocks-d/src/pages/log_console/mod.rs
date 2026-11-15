//! The Log Console block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::log_console::LogConsoleProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/log_console.rs",
    "block/console.rs",
    "block/scope.rs",
    "block/filter.rs",
    "block/follow.rs",
    "block/search.rs",
    "block/stream.rs",
    "block/keys.rs",
    "block/copy.rs",
    "block/toolbar.rs",
    "block/stream_toggle.rs",
    "block/time_range.rs",
    "block/search_field.rs",
    "block/level_bar.rs",
    "block/sources.rs",
    "block/source_item.rs",
    "block/log_list.rs",
    "block/log_row.rs",
    "block/level_chip.rs",
    "block/message.rs",
    "block/row_menu.rs",
    "block/tail_pill.rs",
    "block/no_lines.rs",
    "block/detail_pane.rs",
    "block/entry_summary.rs",
    "block/field_table.rs",
    "block/status_bar.rs",
    "block/line.rs",
    "block/fields.rs",
    "block/generate.rs",
    "block/fill.rs",
    "block/rng.rs",
    "block/templates.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Log Console",
            lead = "A log viewer with a hundred thousand streaming lines, source and level filters \
                    with live counts, search with highlights, follow-tail and a detail pane.",
            trail = vec!["Blocks", "Developer"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                LogConsole()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "virtual-list") {"Virtual List"}
                    PageLink(to = "resizable") {"Resizable"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "empty") {"Empty"}
                    PageLink(to = "toast") {"Toast"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "separator") {"Separator"}
                }
                Prose(text = "The log is a `VirtualList`. New lines are appended to the filtered list \
                    and counts incrementally, so filtering stays fast while the stream runs.")
            }
        }
    }
}
