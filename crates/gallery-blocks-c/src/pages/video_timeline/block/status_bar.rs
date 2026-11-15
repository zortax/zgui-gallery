use zgui::prelude::*;
use zgui::{component, view};

use super::data::{FPS, TIMELINE};
use super::editor::Editor;
use super::timecode;

/// The line along the bottom: the timeline's length, the selection, the rate and proxy, and
/// how much of the timeline is in the render cache. Every figure keeps a fixed width; the
/// selection takes the slack and ellipsizes.
#[component]
pub fn StatusBar(editor: Editor) -> impl IntoView {
    let selection = move || {
        let Some(clip) = editor.selected.get().and_then(|id| editor.clip(id)) else {
            return "No clip selected".to_owned();
        };
        format!(
            "{} · {} · {}",
            clip.media().name,
            clip.track.code(),
            timecode::span(clip.len)
        )
    };
    let cached = move || {
        let total = editor.duration.get().max(1);
        (editor.cached_frames() as f64 / total as f64 * 100.0).min(100.0)
    };
    view! {
        row(class = "vt-status", a11y:role = {Role::Status}) {
            text(class = "vt-status__timeline") {{TIMELINE}}
            text(class = "vt-status__length") {{move || timecode::span(editor.duration.get())}}
            box(class = "vt-status__divider")
            text(class = "vt-status__selection") {{move || selection()}}
            box(class = "vt-status__divider")
            text(class = "vt-status__rate") {{format!("{FPS} fps")}}
            text(class = "vt-status__proxy") {{move || editor.proxy.get().label()}}
            box(class = "vt-status__divider")
            text(class = "vt-status__label") {"Cache"}
            box(class = "vt-status__meter") {
                box(
                    class = "vt-status__fill",
                    style:transform = move || Some(format!("scaleX({:.3})", cached() / 100.0))
                )
            }
            text(class = "vt-status__cached") {{move || format!("{:.0}%", cached())}}
        }
    }
}
