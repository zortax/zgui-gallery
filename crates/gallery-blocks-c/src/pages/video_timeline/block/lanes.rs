use zgui::prelude::*;
use zgui::{component, view};

use super::clip::Track;
use super::clip_block::ClipBlockProps;
use super::drop_preview::DropPreviewProps;
use super::editor::Editor;
use super::lane_marks::LaneMarksProps;
use super::pointer::{flag, local, wheel_pixels};
use super::razor_line::RazorLineProps;
use super::trim_readout::TrimReadoutProps;

/// The tracks' lanes and the clips on them. One element takes every press, drag and wheel
/// turn, works out which clip and which part of it is under the pointer, and captures the
/// pointer for the drag. The clips sit in one layer moved by `transform` as the view scrolls.
#[component]
pub fn Lanes(editor: Editor) -> impl IntoView {
    let node = editor.lanes_node;
    let ids = Memo::new(move |_| {
        editor
            .clips
            .with(|c| c.iter().map(|c| c.id).collect::<Vec<_>>())
    });
    let scroll = move || {
        Some(format!(
            "translateX({}px)",
            -editor.view.get().scroll.round()
        ))
    };
    let rows = Track::ALL
        .map(|track| {
            view! {
                box(
                    node_ref = editor.rows[track.index()],
                    class = "vt-lane",
                    attr:data-track = track.code(),
                    attr:data-locked = move || flag(editor.lane(track).locked)
                )
            }
            .into_view()
        })
        .into_iter()
        .collect::<Vec<_>>();

    view! {
        box(
            node_ref = node,
            class = "vt-lanes",
            tabindex = Focus::Sequential,
            a11y:label = "Timeline lanes",
            a11y:description = "Space plays, B picks the razor, Delete removes the selected clip",
            attr:data-cursor = move || editor.cursor.get().map(str::to_owned),
            on:pointer_down = move |ev| {
                if ev.button != Some(PointerButton::Primary) {
                    return;
                }
                let Some((x, y)) = local(node, ev.position) else { return };
                node.focus();
                if editor.press(x, y) {
                    ev.capture_pointer();
                }
            },
            on:pointer_move = move |ev| {
                let Some((x, y)) = local(node, ev.position) else { return };
                if editor.gesture.with_value(Option::is_some) {
                    editor.drag(x, y);
                } else {
                    editor.hover(x, y);
                }
            },
            on:pointer_up = move |ev| {
                ev.release_pointer();
                editor.release();
                if let Some((x, y)) = local(node, ev.position) {
                    editor.hover(x, y);
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                editor.cancel();
            },
            on:pointer_leave = move |_| editor.leave(),
            on:wheel = move |ev| {
                let Some((x, _)) = local(node, ev.position) else { return };
                let (across, down) = wheel_pixels(ev.delta);
                ev.prevent_default();
                ev.stop_propagation();
                if ev.modifiers.control() {
                    // Zoom about the frame under the pointer: a notch is a quarter closer.
                    editor.zoom_by(1.25_f64.powf(-down / 40.0), Some(x));
                } else {
                    editor.scroll_by(if across != 0.0 { across } else { down });
                }
            }
        ) {
            column(class = "vt-lanes__rows") {
                {rows}
            }
            box(class = "vt-lanes__world", style:transform = scroll) {
                LaneMarks(editor = editor)
                for id in move || ids.get(), key = |id: &u32| *id {
                    ClipBlock(editor = editor, id = id)
                }
                DropPreview(editor = editor)
                RazorLine(editor = editor)
                TrimReadout(editor = editor)
            }
        }
    }
}
