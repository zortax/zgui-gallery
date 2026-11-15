//! The Scene Viewport block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::scene_viewport::SceneViewportProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/scene_viewport.rs",
    "block/editor.rs",
    "block/editing.rs",
    "block/history.rs",
    "block/navigate.rs",
    "block/motion.rs",
    "block/keys.rs",
    "block/shader.rs",
    "block/scene.wgsl",
    "block/scene_canvas.rs",
    "block/pick.rs",
    "block/camera.rs",
    "block/model.rs",
    "block/outline.rs",
    "block/toolbar.rs",
    "block/add_menu.rs",
    "block/tool_button.rs",
    "block/viewport.rs",
    "block/viewport_header.rs",
    "block/stage.rs",
    "block/stats.rs",
    "block/gizmo.rs",
    "block/pointer.rs",
    "block/outliner.rs",
    "block/outliner_row.rs",
    "block/outliner_rename.rs",
    "block/active_item.rs",
    "block/history_panel.rs",
    "block/history_row.rs",
    "block/properties.rs",
    "block/object_panel.rs",
    "block/transform_section.rs",
    "block/material_section.rs",
    "block/world_panel.rs",
    "block/camera_panel.rs",
    "block/section.rs",
    "block/scrub_field.rs",
    "block/slider_field.rs",
    "block/swatch_field.rs",
    "block/swatch_grid.rs",
    "block/format.rs",
    "block/status_bar.rs",
    "block/data.rs",
    "block/block.css",
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Drag", "Shift+drag", "Wheel"],
        action: "Orbits, pans or zooms the view. The middle button also pans.",
    },
    KeyDoc {
        keys: &["1", "3", "7"],
        action: "Front, right or top view. With Ctrl: back, left or bottom.",
    },
    KeyDoc {
        keys: &["5"],
        action: "Switches between perspective and orthographic.",
    },
    KeyDoc {
        keys: &["Home", "F"],
        action: "Frames all visible objects, or the selected one.",
    },
    KeyDoc {
        keys: &["Ctrl+D", "Delete", "H"],
        action: "Duplicates, deletes or hides the selected object.",
    },
    KeyDoc {
        keys: &["Ctrl+Z", "Ctrl+Shift+Z"],
        action: "Undoes or redoes a scene change. Camera moves are not recorded.",
    },
    KeyDoc {
        keys: &["↑", "↓", "←", "→"],
        action: "In the outliner, moves between rows and folds or unfolds them.",
    },
    KeyDoc {
        keys: &["F2", "Enter"],
        action: "In the outliner, renames the object or frames it.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Clears the selection.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Scene Viewport",
            lead = "A 3D editor with a raymarched WGSL viewport, an outliner, an undo history and \
                    a properties panel.",
            trail = vec!["Blocks", "Creative"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                SceneViewport()
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "slider") {"Slider"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "kbd") {"Kbd"}
                    PageLink(to = "button") {"Button"}
                }
                Prose(text = "The viewport is one custom element painted by a `shader!` effect. \
                    The scene is packed into the effect's 64-byte parameter block, and the \
                    viewport repaints only when that block changes.")
            }
        }
    }
}
