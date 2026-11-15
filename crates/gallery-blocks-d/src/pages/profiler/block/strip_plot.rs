use zgui::prelude::*;
use zgui::{component, view};

use super::capture::{Micros, capture};
use super::data::FUNCS;
use super::format::duration;
use super::pointer::local;
use super::session::Session;
use super::strip_bars::{Speed, bars, budget_lines};

/// Where time `t` falls along the strip, counted in frames.
fn frame_position(t: Micros) -> f64 {
    let capture = capture();
    let index = capture.frame_at(t.max(0.0));
    let frame = capture.frames[index];
    let into = ((t - frame.start) / frame.time()).clamp(0.0, 1.0);
    index as f64 + into
}

fn percent(share: f64) -> Option<String> {
    Some(format!("{:.3}%", share * 100.0))
}

/// The frame-time bars, the budget lines, and what lies over them: the timeline's window, the
/// picked frames and the readout of the frame under the pointer.
///
/// A press picks the frame under it and a drag widens the pick; letting go hands the pick to the
/// session, which glides the timeline to it.
#[component]
pub fn StripPlot(session: Session) -> impl IntoView {
    let plot = NodeRef::new();
    let anchor = StoredValue::new_local(None::<usize>);
    let count = capture().frames.len();
    let frame_under = move |x: f32, y: f32| {
        local(plot, x, y).map(|at| {
            let index = (at.x / at.width.max(1.0) * count as f64).floor();
            index.clamp(0.0, (count - 1) as f64) as usize
        })
    };
    let n = count as f64;
    let window = move || {
        let view = session.view.get();
        let (from, to) = (frame_position(view.start), frame_position(view.end));
        (from / n, (to - from).max(0.0) / n)
    };
    let pick = move || session.picking.get().or(session.frames.get());
    let tip = move || session.strip_hover.get();
    let tip_at = move || tip().map(|i| (i as f64 + 0.5) / n);

    view! {
        stack(
            class = "prof-plot",
            node_ref = plot,
            a11y:role = {Role::Group},
            a11y:label = "Frame times",
            on:pointer_down = move |ev| {
                if ev.button != Some(PointerButton::Primary) {
                    return;
                }
                let Some(frame) = frame_under(ev.position.x.0, ev.position.y.0) else { return };
                ev.capture_pointer();
                anchor.set_value(Some(frame));
                session.picking.set(Some((frame, frame)));
            },
            on:pointer_move = move |ev| {
                let Some(frame) = frame_under(ev.position.x.0, ev.position.y.0) else { return };
                if session.strip_hover.get_untracked() != Some(frame) {
                    session.strip_hover.set(Some(frame));
                }
                if let Some(first) = anchor.get_value() {
                    session.picking.set(Some((first.min(frame), first.max(frame))));
                }
            },
            on:pointer_up = move |ev| {
                ev.release_pointer();
                if anchor.get_value().is_some() {
                    anchor.set_value(None);
                    if let Some(frames) = session.picking.get_untracked() {
                        session.pick(frames);
                    }
                    session.picking.set(None);
                }
            },
            on:pointer_leave = move |_| session.strip_hover.set(None)
        ) {
            {bars(Speed::Fast)}
            {bars(Speed::Late)}
            {bars(Speed::Slow)}
            {budget_lines()}
            text(class = "prof-plot__budget prof-plot__budget--60") {"16.7 ms · 60 Hz"}
            text(class = "prof-plot__budget prof-plot__budget--120") {"8.3 ms · 120 Hz"}
            box(
                class = "prof-plot__window",
                style:left = move || percent(window().0),
                style:width = move || percent(window().1)
            )
            box(
                class = "prof-plot__pick",
                attr:data-on = move || pick().map(|_| "true".to_owned()),
                style:left = move || pick().and_then(|(first, _)| percent(first as f64 / n)),
                style:width = move || pick().and_then(|(first, last)| percent((last - first + 1) as f64 / n))
            )
            // The readout's anchor moves along the strip by the same share it slides back by, so
            // it stays inside the strip at both ends.
            row(
                class = "prof-plot__tip",
                attr:data-on = move || tip().map(|_| "true".to_owned()),
                style:left = move || tip_at().and_then(percent),
                style:transform = move || tip_at().map(|share| format!("translateX(-{:.2}%)", share * 100.0))
            ) {
                text(class = "prof-plot__tip-frame") {{move || tip().map(|i| format!("Frame {i}")).unwrap_or_default()}}
                text(class = "prof-plot__tip-time") {{move || tip().map(|i| duration(capture().frames[i].time())).unwrap_or_default()}}
                text(class = "prof-plot__tip-cause") {{move || {
                    tip().map(|i| FUNCS[usize::from(capture().frames[i].heaviest)].name).unwrap_or_default()
                }}}
            }
        }
    }
}
