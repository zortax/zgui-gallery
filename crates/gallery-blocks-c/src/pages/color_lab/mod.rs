//! The Color Lab block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::color_lab::ColorLabProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/color_lab.rs",
    "block/lab.rs",
    "block/editing.rs",
    "block/history.rs",
    "block/swatches.rs",
    "block/toolbar.rs",
    "block/tool_button.rs",
    "block/copy_menu.rs",
    "block/library_pane.rs",
    "block/swatch_row.rs",
    "block/swatch_menu.rs",
    "block/rename_field.rs",
    "block/recent_strip.rs",
    "block/recent_chip.rs",
    "block/picker_pane.rs",
    "block/color_plane.rs",
    "block/channel_row.rs",
    "block/channel_track.rs",
    "block/scrub_label.rs",
    "block/number_field.rs",
    "block/checkerboard.rs",
    "block/scale_strip.rs",
    "block/scale_cell.rs",
    "block/scale.rs",
    "block/inspector_pane.rs",
    "block/color_preview.rs",
    "block/hex_field.rs",
    "block/channel_models.rs",
    "block/channel_group.rs",
    "block/gamut_hint.rs",
    "block/contrast_panel.rs",
    "block/contrast_badge.rs",
    "block/background_menu.rs",
    "block/background_items.rs",
    "block/status_bar.rs",
    "block/pointer.rs",
    "block/channel.rs",
    "block/color.rs",
    "block/models.rs",
    "block/paint.rs",
    "block/data.rs",
    "block/block.css",
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["←", "→", "↑", "↓"],
        action: "Moves the plane's handle or steps a slider. Shift steps by ten.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Moves a slider to either end.",
    },
    KeyDoc {
        keys: &["↑", "↓"],
        action: "Steps a number field.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Applies a typed value, or uses the focused swatch.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Reverts the field.",
    },
    KeyDoc {
        keys: &["F2", "Ctrl+D", "Delete"],
        action: "Renames, duplicates or deletes the focused swatch.",
    },
    KeyDoc {
        keys: &["Ctrl+Z", "Ctrl+Shift+Z"],
        action: "Undoes or redoes a colour change.",
    },
    KeyDoc {
        keys: &["Ctrl+C"],
        action: "Copies the colour in the toolbar's format.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Color Lab",
            lead = "A colour picker with an HSV plane, HSV, RGB and OKLCH channels, a tint and \
                    shade scale, a WCAG contrast checker and a swatch library.",
            trail = vec!["Blocks", "Creative"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "780px") {
                ColorLab()
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "badge") {"Badge"}
                    PageLink(to = "toast") {"Toast"}
                    PageLink(to = "scroll-area") {"Scroll Area"}
                    PageLink(to = "button") {"Button"}
                }
                Prose(text = "The plane, the strips and the channel sliders are custom controls, \
                    because their tracks show the colours each channel reaches.")
            }
        }
    }
}
