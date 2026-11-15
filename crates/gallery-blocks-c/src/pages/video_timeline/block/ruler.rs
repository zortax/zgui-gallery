use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;
use zgui::{component, view};

use super::data::FPS;
use super::editor::Editor;
use super::pointer::{flag, local};
use super::timecode;

/// The steps a ruler counts in, in frames: frames, parts of a second, seconds, minutes.
const STEPS: [i64; 15] = [
    1, 2, 3, 6, 12, 24, 48, 120, 240, 480, 720, 1440, 2880, 7200, 14400,
];

/// The labelled and the plain tick spacing at a zoom: labels at least `room` pixels apart, ticks
/// at least 7, each tick a whole part of a label's step.
pub fn spacing(ppf: f64, room: f64) -> (i64, i64) {
    let major = STEPS
        .into_iter()
        .find(|s| *s as f64 * ppf >= room)
        .unwrap_or(STEPS[STEPS.len() - 1]);
    let minor = STEPS
        .into_iter()
        .filter(|s| *s < major && major % s == 0 && *s as f64 * ppf >= 7.0)
        .min()
        .unwrap_or(major);
    (major, minor)
}

/// The ruler over the lanes: ticks that adapt to the zoom, timecode labels, the marked range
/// and the render cache. Pressing and dragging on it moves the playhead. `sample` is a timecode
/// in the labels' face and size; the labels keep its width and a margin apart in every theme.
#[component]
pub fn Ruler(editor: Editor, sample: NodeRef) -> impl IntoView {
    let node = NodeRef::new();
    let measured = sample.observe_content_size();
    let room = Memo::new(move |_| {
        let width = f64::from(measured.get().width.0) / f64::from(sample.scale().max(0.01));
        width.max(60.0) + 24.0
    });
    let scrubbing = StoredValue::new_local(false);
    let ticks = zgui::elements::canvas()
        .class("vt-ruler__ticks")
        .draw(move |cx| {
            let view = editor.view.get();
            let (width, height) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            let (major, minor) = spacing(view.ppf, room.get());
            let first = (view.frame_at(0.0) as i64 / minor) * minor;
            let mut long = BezPath::new();
            let mut short = BezPath::new();
            let mut frame = first;
            while view.x(frame) <= width {
                let x = view.x(frame).round() + 0.5;
                let (path, length) = if frame % major == 0 {
                    (&mut long, 10.0)
                } else {
                    (&mut short, 4.0)
                };
                path.move_to((x, height - length));
                path.line_to((x, height));
                frame += minor;
            }
            for (path, alpha) in [(short, 0.35), (long, 0.75)] {
                let ink = Brush::Inherited { alpha };
                cx.scene
                    .push(ShapeBuilder::new(path).stroke(ink, 1.0).build());
            }
        })
        .into_view();
    // The labelled frames in view, and one either side.
    let labels = Memo::new(move |_| {
        let view = editor.view.get();
        let (major, _) = spacing(view.ppf, room.get());
        let first = (view.frame_at(0.0) as i64 / major - 1).max(0) * major;
        let last = view.frame_at(editor.width.get()) as i64 + major;
        (first..=last).step_by(major as usize).collect::<Vec<_>>()
    });
    let with_frames = move || spacing(editor.ppf.get(), room.get()).0 < FPS;
    let place = move |frame: i64| {
        move || {
            Some(format!(
                "translateX({}px)",
                editor.view.get().x(frame).round() + 4.0
            ))
        }
    };
    let range = move || {
        let m = editor.marks.get();
        let view = editor.view.get();
        let (a, b) = (m.mark_in?, m.mark_out?);
        Some((view.x(a), (b - a) as f64 * view.ppf))
    };
    let scrub = move |at: Option<(f64, f64)>| {
        if let Some((x, _)) = at {
            let frame = editor.view.get_untracked().frame_at(x).round() as i64;
            editor.seek(frame);
        }
    };

    view! {
        box(
            node_ref = node,
            class = "vt-ruler",
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    ev.capture_pointer();
                    scrubbing.set_value(true);
                    editor.stop();
                    scrub(local(node, ev.position));
                }
            },
            on:pointer_move = move |ev| {
                if scrubbing.get_value() {
                    scrub(local(node, ev.position));
                }
            },
            on:pointer_up = move |ev| {
                ev.release_pointer();
                scrubbing.set_value(false);
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                scrubbing.set_value(false);
            }
        ) {
            box(
                class = "vt-ruler__range",
                attr:data-shown = move || flag(range().is_some()),
                style:transform = move || range().map(|(x, _)| format!("translateX({x}px)")),
                style:width = move || range().map(|(_, w)| format!("{}px", w.max(1.0)))
            )
            for span in move || editor.cached.get(), key = |span: &(i64, i64)| *span {
                box(
                    class = "vt-ruler__cached",
                    style:transform = move || Some(format!("translateX({}px)", editor.view.get().x(span.0))),
                    style:width = move || Some(format!("{}px", (span.1 - span.0) as f64 * editor.ppf.get()))
                )
            }
            {ticks}
            for frame in move || labels.get(), key = |frame: &i64| *frame {
                text(class = "vt-ruler__label", style:transform = place(frame)) {
                    {move || timecode::ruler(frame, with_frames())}
                }
            }
        }
    }
}
