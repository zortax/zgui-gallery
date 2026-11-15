use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::surface::SurfaceElementExt;
use zgui::{component, view};

use super::data::{FORMAT, TIMELINE};
use super::editor::Editor;
use super::pointer::flag;
use super::producer::Producer;
use super::transport::TransportProps;

/// The program monitor. Its picture is a `surface` filled by a producer thread: the editor
/// sends the picture at the playhead whenever it changes, and the thread renders and presents
/// it at its own pace.
#[component]
pub fn Viewer(editor: Editor) -> impl IntoView {
    let producer = Producer::start();
    let picture = zgui::elements::surface()
        .class("vt-viewer__picture")
        .source(&producer.handle)
        .into_view();
    let producer = StoredValue::new_local(producer);
    // The picture is a memo, so a playhead step inside a gap, or a change on a sound track,
    // sends nothing.
    let program = Memo::new(move |_| editor.picture());
    let send = RenderEffect::new(move |_| {
        let picture = program.get();
        producer.with_value(|p| p.show(picture));
    });
    on_cleanup_local(move || drop(send));
    let gap = move || program.with(|p| p.layers.is_empty());
    // The picture is the largest 16:9 box the screen holds, letterboxed in black.
    let screen = NodeRef::new();
    let measured = screen.observe_content_size();
    let frame = move || {
        let size = measured.get();
        let scale = screen.scale().max(0.01);
        let (w, h) = (size.width.0 / scale, size.height.0 / scale);
        let width = w.min(h * 16.0 / 9.0).floor();
        (width, (width * 9.0 / 16.0).floor())
    };
    let shuttle = move || {
        let rate = editor.rate.get();
        if rate > 0.0 {
            format!("Play {rate:.0}×")
        } else if rate < 0.0 {
            format!("Back {:.0}×", -rate)
        } else {
            "Stopped".to_owned()
        }
    };

    view! {
        column(class = "vt-viewer") {
            row(class = "vt-pane-head vt-viewer__head") {
                text(class = "vt-pane-head__title") {"Program"}
                text(class = "vt-pane-head__meta") {{TIMELINE}}
                spacer()
                text(
                    class = "vt-viewer__shuttle",
                    attr:data-playing = move || flag(editor.playing())
                ) {{move || shuttle()}}
                text(class = "vt-viewer__proxy") {{move || editor.proxy.get().label()}}
            }
            box(node_ref = screen, class = "vt-viewer__screen", a11y:label = FORMAT) {
                box(
                    class = "vt-viewer__frame",
                    style:width = move || Some(format!("{}px", frame().0)),
                    style:height = move || Some(format!("{}px", frame().1))
                ) {
                    {picture}
                }
                // Over a gap the picture is black; the label floats over it and fades.
                text(class = "vt-viewer__gap", attr:data-shown = move || flag(gap())) {
                    "No clip at the playhead"
                }
            }
            Transport(editor = editor)
        }
    }
}
