//! The Video Timeline block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::video_timeline::VideoTimelineProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/video_timeline.rs",
    "block/editor.rs",
    "block/kinds.rs",
    "block/editing.rs",
    "block/cut.rs",
    "block/hit.rs",
    "block/gesture.rs",
    "block/trim.rs",
    "block/snap.rs",
    "block/bin_drop.rs",
    "block/history.rs",
    "block/view.rs",
    "block/playback.rs",
    "block/cache.rs",
    "block/keys.rs",
    "block/program.rs",
    "block/producer.rs",
    "block/raster.rs",
    "block/looks.rs",
    "block/scenes.rs",
    "block/glyphs.rs",
    "block/strip.rs",
    "block/app_bar.rs",
    "block/tool_button.rs",
    "block/media_bin.rs",
    "block/bin_source.rs",
    "block/bin_row.rs",
    "block/bin_tile.rs",
    "block/thumb.rs",
    "block/bin_ghost.rs",
    "block/viewer.rs",
    "block/transport.rs",
    "block/inspector.rs",
    "block/clip_panel.rs",
    "block/project_panel.rs",
    "block/panel_section.rs",
    "block/scrub_field.rs",
    "block/settings.rs",
    "block/timeline.rs",
    "block/timeline_toolbar.rs",
    "block/track_header.rs",
    "block/lane_switch.rs",
    "block/ruler.rs",
    "block/lanes.rs",
    "block/clip_block.rs",
    "block/clip_picture.rs",
    "block/lane_marks.rs",
    "block/drop_preview.rs",
    "block/razor_line.rs",
    "block/trim_readout.rs",
    "block/playhead.rs",
    "block/scrollbar.rs",
    "block/status_bar.rs",
    "block/clip.rs",
    "block/media.rs",
    "block/timecode.rs",
    "block/pointer.rs",
    "block/data.rs",
    "block/block.css",
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Space"],
        action: "Plays from the playhead, or stops.",
    },
    KeyDoc {
        keys: &["J", "K", "L"],
        action: "Shuttles backward, stops or shuttles forward. Repeat J or L to double the speed, \
                 up to 8×.",
    },
    KeyDoc {
        keys: &["←", "→"],
        action: "Steps one frame, or one second with Shift.",
    },
    KeyDoc {
        keys: &["↑", "↓"],
        action: "Jumps to the previous or next cut.",
    },
    KeyDoc {
        keys: &["Home", "End"],
        action: "Goes to the start or end of the timeline.",
    },
    KeyDoc {
        keys: &["I", "O", "Alt+X"],
        action: "Marks in or out at the playhead, or clears both marks.",
    },
    KeyDoc {
        keys: &["A", "B"],
        action: "Picks the selection tool or the razor.",
    },
    KeyDoc {
        keys: &["N"],
        action: "Turns snapping on or off.",
    },
    KeyDoc {
        keys: &["Ctrl+B"],
        action: "Cuts the selected clip, or every clip, at the playhead.",
    },
    KeyDoc {
        keys: &["Delete", "Shift+Delete"],
        action: "Deletes the selected clip and its linked clip. Shift closes the gap.",
    },
    KeyDoc {
        keys: &["Ctrl+Z", "Ctrl+Shift+Z"],
        action: "Undoes or redoes an edit. A drag is one step.",
    },
    KeyDoc {
        keys: &["Ctrl+=", "Ctrl+−", "Shift+Z"],
        action: "Zooms in, out, or to fit the whole timeline.",
    },
    KeyDoc {
        keys: &["Ctrl+Wheel", "Wheel"],
        action: "Over the lanes, zooms around the pointer or scrolls sideways.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Cancels a drag or clears the selection.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Video Timeline",
            lead = "A video editor with a media bin, a program viewer, an inspector and a \
                    four-track timeline with snapping, trimming, a razor and linked audio.",
            trail = vec!["Blocks", "Media"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                VideoTimeline()
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "slider") {"Slider"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "kbd") {"Kbd"}
                    PageLink(to = "toast") {"Toast"}
                }
                Prose(text = "The viewer is a `surface` rendered by a producer thread through a \
                    `SurfaceHandle`. It renders only when the picture changes.")
            }
        }
    }
}
