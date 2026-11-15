//! The Photo Developer block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::photo_developer::PhotoDeveloperProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/photo_developer.rs",
    "block/darkroom.rs",
    "block/editing.rs",
    "block/culling.rs",
    "block/history.rs",
    "block/modes.rs",
    "block/keys.rs",
    "block/toolbar.rs",
    "block/tool_button.rs",
    "block/star_rating.rs",
    "block/label_picker.rs",
    "block/flag_buttons.rs",
    "block/left_panel.rs",
    "block/navigator.rs",
    "block/history_panel.rs",
    "block/history_row.rs",
    "block/viewer.rs",
    "block/developed.rs",
    "block/grain.rs",
    "block/before_layer.rs",
    "block/split_divider.rs",
    "block/crop_overlay.rs",
    "block/crop_handle.rs",
    "block/crop_bar.rs",
    "block/viewer_tags.rs",
    "block/placement.rs",
    "block/inspector.rs",
    "block/histogram.rs",
    "block/levels.rs",
    "block/panel_section.rs",
    "block/slider_row.rs",
    "block/scrub_label.rs",
    "block/slider_track.rs",
    "block/tone_curve.rs",
    "block/curve_point.rs",
    "block/curve.rs",
    "block/filmstrip.rs",
    "block/film_frame.rs",
    "block/status_bar.rs",
    "block/pointer.rs",
    "block/look.rs",
    "block/edit.rs",
    "block/param.rs",
    "block/marks.rs",
    "block/data.rs",
    "block/block.css",
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["←", "→"],
        action: "Moves to the previous or next photo. On a slider, steps the value (Shift steps by \
                 ten).",
    },
    KeyDoc {
        keys: &["0", "1", "2", "3", "4", "5"],
        action: "Rates the photo.",
    },
    KeyDoc {
        keys: &["6", "7", "8", "9"],
        action: "Sets or clears the red, yellow, green or blue label.",
    },
    KeyDoc {
        keys: &["P", "X", "U"],
        action: "Flags the photo as a pick, rejects it, or clears the flag.",
    },
    KeyDoc {
        keys: &["\\"],
        action: "Toggles the before/after split.",
    },
    KeyDoc {
        keys: &["R"],
        action: "Toggles crop mode. Enter or Escape also leaves it.",
    },
    KeyDoc {
        keys: &["Z"],
        action: "Toggles between fit and 100%.",
    },
    KeyDoc {
        keys: &["Home", "End", "Delete"],
        action: "Sets a slider to its minimum, maximum or default.",
    },
    KeyDoc {
        keys: &["Ctrl+Z", "Ctrl+Shift+Z"],
        action: "Undoes or redoes a step in the photo's history.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Photo Developer",
            lead = "A photo editor's develop view: a filmstrip with ratings and flags, a zoomable \
                    viewer with before/after and crop, a live histogram, a tone curve and \
                    adjustment panels.",
            trail = vec!["Blocks", "Creative"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                PhotoDeveloper()
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "collapsible") {"Collapsible"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "select") {"Select"}
                }
                Prose(text = "No pixels are processed. Each edit is a CSS `filter` chain plus a \
                    few blended overlays on the image.")
            }
        }
    }
}
