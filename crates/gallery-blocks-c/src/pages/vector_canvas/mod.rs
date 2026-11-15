//! The Vector Canvas block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::vector_canvas::VectorCanvasProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/vector_canvas.rs",
    "block/studio.rs",
    "block/query.rs",
    "block/selection.rs",
    "block/editing.rs",
    "block/commands.rs",
    "block/create.rs",
    "block/arrange.rs",
    "block/history.rs",
    "block/view.rs",
    "block/keys.rs",
    "block/toolbar.rs",
    "block/tool_picker.rs",
    "block/tool_button.rs",
    "block/zoom_menu.rs",
    "block/layers_panel.rs",
    "block/layer_row.rs",
    "block/layer_rename.rs",
    "block/viewport.rs",
    "block/ruler.rs",
    "block/stage.rs",
    "block/press.rs",
    "block/gesture.rs",
    "block/resize.rs",
    "block/stretch.rs",
    "block/rotate.rs",
    "block/snap.rs",
    "block/targets.rs",
    "block/world.rs",
    "block/shape_view.rs",
    "block/text_edit.rs",
    "block/overlay.rs",
    "block/frame_contents.rs",
    "block/frame_labels.rs",
    "block/frame_label.rs",
    "block/hover_outline.rs",
    "block/selection_box.rs",
    "block/picked_outlines.rs",
    "block/picked_outline.rs",
    "block/handle.rs",
    "block/rotate_handle.rs",
    "block/guides.rs",
    "block/marquee.rs",
    "block/pen_preview.rs",
    "block/inspector.rs",
    "block/inspect.rs",
    "block/page_panel.rs",
    "block/document_colours.rs",
    "block/design_panel.rs",
    "block/section.rs",
    "block/scrub_field.rs",
    "block/number_format.rs",
    "block/layer_toggles.rs",
    "block/paint_row.rs",
    "block/swatch_grid.rs",
    "block/text_section.rs",
    "block/type_options.rs",
    "block/status_bar.rs",
    "block/camera.rs",
    "block/geometry.rs",
    "block/placed.rs",
    "block/pointer.rs",
    "block/tool.rs",
    "block/shape.rs",
    "block/rgb.rs",
    "block/typeface.rs",
    "block/tree.rs",
    "block/data.rs",
    "block/block.css",
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["V", "F", "R", "O", "T", "P", "H"],
        action: "Picks the Move, Frame, Rectangle, Ellipse, Text, Pen or Hand tool.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "Hold and drag to pan with any tool.",
    },
    KeyDoc {
        keys: &["Ctrl+wheel"],
        action: "Zooms around the pointer. The wheel pans, Shift+wheel pans sideways.",
    },
    KeyDoc {
        keys: &["←", "→", "↑", "↓"],
        action: "Nudges the selection by 1 px, or 10 px with Shift.",
    },
    KeyDoc {
        keys: &["Ctrl+D", "Delete"],
        action: "Duplicates or deletes the selection.",
    },
    KeyDoc {
        keys: &["Ctrl+G", "Ctrl+Shift+G"],
        action: "Groups or ungroups the selection.",
    },
    KeyDoc {
        keys: &["Ctrl+]", "Ctrl+["],
        action: "Moves the selection one step forward or backward.",
    },
    KeyDoc {
        keys: &["Ctrl+Z", "Ctrl+Shift+Z"],
        action: "Undoes or redoes a change.",
    },
    KeyDoc {
        keys: &["Shift+0", "Shift+1", "Shift+2"],
        action: "Zooms to 100%, to fit the page, or to the selection.",
    },
    KeyDoc {
        keys: &["Ctrl+=", "Ctrl+−"],
        action: "Zooms in or out one step.",
    },
    KeyDoc {
        keys: &["Enter", "F2"],
        action: "Edits the selected text layer, or renames the selected layer.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Finishes a pen path, returns to Move, then clears the selection.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Vector Canvas",
            lead = "A design tool with a pan-and-zoom canvas, rulers, resize and rotation handles, \
                    smart guides, a layers tree and an inspector.",
            trail = vec!["Blocks", "Creative"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                VectorCanvas()
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "textarea") {"Textarea"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "kbd") {"Kbd"}
                    PageLink(to = "button") {"Button"}
                }
                Prose(text = "Panning and zooming change a single `transform` on the world layer. \
                    Handles and guides live in a screen-space overlay, so they keep their size at \
                    any zoom.")
            }
        }
    }
}
