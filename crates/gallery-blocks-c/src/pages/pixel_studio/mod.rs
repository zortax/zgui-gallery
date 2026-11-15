//! The Pixel Studio block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::pixel_studio::PixelStudioProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/pixel_studio.rs",
    "block/studio.rs",
    "block/sprite.rs",
    "block/paint.rs",
    "block/selection.rs",
    "block/gesture.rs",
    "block/raster.rs",
    "block/layers.rs",
    "block/frames.rs",
    "block/colours.rs",
    "block/history.rs",
    "block/view.rs",
    "block/playback.rs",
    "block/export.rs",
    "block/keys.rs",
    "block/toolbar.rs",
    "block/brush_options.rs",
    "block/tool_rail.rs",
    "block/tool_button.rs",
    "block/stage.rs",
    "block/sprite_canvas.rs",
    "block/render.rs",
    "block/pixel_grid.rs",
    "block/selection_ants.rs",
    "block/brush_cursor.rs",
    "block/side_panel.rs",
    "block/preview.rs",
    "block/scrub_field.rs",
    "block/colour_wells.rs",
    "block/colour_editor.rs",
    "block/channel_row.rs",
    "block/palette_grid.rs",
    "block/palette_swatch.rs",
    "block/timeline.rs",
    "block/timeline_bar.rs",
    "block/frame_head.rs",
    "block/layer_row.rs",
    "block/layer_toggle.rs",
    "block/layer_rename.rs",
    "block/cel_cell.rs",
    "block/status_bar.rs",
    "block/camera.rs",
    "block/tool.rs",
    "block/rgb.rs",
    "block/pointer.rs",
    "block/data.rs",
    "block/block.css",
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["B", "E", "G", "I", "L", "U", "M"],
        action: "Picks the Pencil, Eraser, Fill, Eyedropper, Line, Rectangle or Marquee tool.",
    },
    KeyDoc {
        keys: &["Alt"],
        action: "Hold to pick colours with any tool.",
    },
    KeyDoc {
        keys: &["Space"],
        action: "Hold and drag to pan. The middle button also pans.",
    },
    KeyDoc {
        keys: &["Wheel"],
        action: "Zooms around the pointer, from 400% to 2400%.",
    },
    KeyDoc {
        keys: &["X"],
        action: "Swaps the primary and secondary colours.",
    },
    KeyDoc {
        keys: &["[", "]"],
        action: "Shrinks or grows the brush (1 to 4 px).",
    },
    KeyDoc {
        keys: &["←", "→", ",", "."],
        action: "Goes to the previous or next frame.",
    },
    KeyDoc {
        keys: &["↑", "↓"],
        action: "Selects the layer above or below.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Plays or pauses the preview.",
    },
    KeyDoc {
        keys: &["Shift+N", "Alt+N"],
        action: "Adds a layer, or duplicates the current frame.",
    },
    KeyDoc {
        keys: &["F2", "F3"],
        action: "Renames the active layer, or toggles the onion skin.",
    },
    KeyDoc {
        keys: &["Ctrl+A", "Ctrl+D", "Escape"],
        action: "Selects the whole canvas, or clears the selection.",
    },
    KeyDoc {
        keys: &["Delete"],
        action: "Clears the selected pixels of the active layer.",
    },
    KeyDoc {
        keys: &["Ctrl+Z", "Ctrl+Shift+Z"],
        action: "Undoes or redoes a change. A stroke is one step.",
    },
    KeyDoc {
        keys: &["Ctrl+=", "Ctrl+−", "Ctrl+0"],
        action: "Zooms in, out, or to fit.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Pixel Studio",
            lead = "A pixel art editor with drawing tools, a 32-colour palette, layers and frames \
                    on a timeline, an onion skin and an animated preview.",
            trail = vec!["Blocks", "Creative"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "780px") {
                PixelStudio()
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "slider") {"Slider"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "kbd") {"Kbd"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "toast") {"Toast"}
                }
                Prose(text = "The canvas draws in sprite pixels through a 32 × 32 `view_box`, so \
                    zooming only scales it. Strokes read `EventCx::coalesced()` samples, so fast \
                    strokes have no gaps.")
            }
        }
    }
}
