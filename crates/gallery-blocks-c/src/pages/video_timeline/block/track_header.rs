use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::clip::Track;
use super::editor::Editor;
use super::lane_switch::{Face, LaneSwitchProps};
use super::pointer::flag;

/// A track's header, level with its lane: its code and name, and its switches. Every track
/// locks; video tracks show and hide, sound tracks mute and solo.
#[component]
pub fn TrackHeader(editor: Editor, track: Track) -> impl IntoView {
    let count = move || {
        let n = editor
            .clips
            .with(|c| c.iter().filter(|c| c.track == track).count());
        format!("{n} {}", if n == 1 { "clip" } else { "clips" })
    };
    let switches = if track.is_video() {
        AnyView::new(view! {
            LaneSwitch(
                editor = editor,
                track = track,
                label = "Hide",
                read = |l| l.hidden,
                flip = |l| l.hidden = !l.hidden,
                face = Face::Icons(lucide::EYE, lucide::EYE_OFF),
                class = "vt-switch--eye"
            )
        })
    } else {
        AnyView::new(view! {
            LaneSwitch(
                editor = editor,
                track = track,
                label = "Mute",
                read = |l| l.muted,
                flip = |l| l.muted = !l.muted,
                face = Face::Letter("M"),
                class = "vt-switch--mute"
            )
            LaneSwitch(
                editor = editor,
                track = track,
                label = "Solo",
                read = |l| l.solo,
                flip = |l| l.solo = !l.solo,
                face = Face::Letter("S"),
                class = "vt-switch--solo"
            )
        })
    };
    view! {
        row(
            class = "vt-head",
            attr:data-track = track.code(),
            attr:data-kind = if track.is_video() { "video" } else { "audio" },
            attr:data-locked = move || flag(editor.lane(track).locked)
        ) {
            text(class = "vt-head__code") {{track.code()}}
            column(class = "vt-head__titles") {
                text(class = "vt-head__name") {{track.name()}}
                text(class = "vt-head__count") {{move || count()}}
            }
            row(class = "vt-head__switches") {
                {switches}
                LaneSwitch(
                    editor = editor,
                    track = track,
                    label = "Lock",
                    read = |l| l.locked,
                    flip = |l| l.locked = !l.locked,
                    face = Face::Icons(lucide::LOCK_OPEN, lucide::LOCK),
                    class = "vt-switch--lock"
                )
            }
        }
    }
}
