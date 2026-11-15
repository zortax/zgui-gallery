use zgui::prelude::*;
use zgui::{component, view};

use super::clip::Track;
use super::editor::Editor;
use super::lanes::LanesProps;
use super::playhead::PlayheadProps;
use super::ruler::RulerProps;
use super::scrollbar::ScrollbarProps;
use super::timecode;
use super::timeline_toolbar::TimelineToolbarProps;
use super::track_header::TrackHeaderProps;

/// The timeline: its bar, the track headers beside the ruler and the lanes, and the scroll bar.
/// The playhead and the snap line float over the ruler and the lanes together.
#[component]
pub fn Timeline(editor: Editor) -> impl IntoView {
    let length = NodeRef::new();
    let heads = Track::ALL
        .into_iter()
        .map(|track| view! { TrackHeader(editor = editor, track = track) }.into_view())
        .collect::<Vec<_>>();
    view! {
        column(class = "vt-tl") {
            TimelineToolbar(editor = editor)
            row(class = "vt-tl__body") {
                column(class = "vt-tl__heads") {
                    row(class = "vt-tl__corner") {
                        text(class = "vt-tl__corner-label") {"Timeline"}
                        text(node_ref = length, class = "vt-tl__corner-tc") {
                            {move || timecode::span(editor.duration.get())}
                        }
                    }
                    {heads}
                }
                column(class = "vt-tl__stage") {
                    Ruler(editor = editor, sample = length)
                    Lanes(editor = editor)
                    Playhead(editor = editor)
                }
            }
            row(class = "vt-tl__foot") {
                box(class = "vt-tl__foot-corner")
                Scrollbar(editor = editor)
            }
        }
    }
}
