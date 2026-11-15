//! The Document Reader block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::document_reader::DocumentReaderProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/document_reader.rs",
    "block/reader.rs",
    "block/geometry.rs",
    "block/zoom.rs",
    "block/navigate.rs",
    "block/gesture.rs",
    "block/annotate.rs",
    "block/search.rs",
    "block/keys.rs",
    "block/active_item.rs",
    "block/toolbar.rs",
    "block/tool_button.rs",
    "block/ink_menu.rs",
    "block/page_nav.rs",
    "block/zoom_menu.rs",
    "block/sidebar.rs",
    "block/thumbnails.rs",
    "block/outline.rs",
    "block/annotation_list.rs",
    "block/annotation_row.rs",
    "block/viewer.rs",
    "block/page_slot.rs",
    "block/page_sheet.rs",
    "block/page_block.rs",
    "block/marked.rs",
    "block/highlight_layer.rs",
    "block/note_pin.rs",
    "block/note_editor.rs",
    "block/search_bar.rs",
    "block/hints.rs",
    "block/presentation.rs",
    "block/figure.rs",
    "block/plot.rs",
    "block/bars.rs",
    "block/heatmap.rs",
    "block/overview.rs",
    "block/table.rs",
    "block/annotation.rs",
    "block/seed.rs",
    "block/model.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Document Reader",
            lead = "A PDF reader with thumbnails, an outline, zoom, rotation, find, highlights, \
                    sticky notes and a presentation mode.",
            trail = vec!["Blocks", "Productivity"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                DocumentReader()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "textarea") {"Textarea"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "separator") {"Separator"}
                    PageLink(to = "button") {"Button"}
                }
                Prose(text = "Each page is laid out once at 100% and scaled with a `transform`, \
                    so zooming never re-wraps text.")
            }
        }
    }
}
