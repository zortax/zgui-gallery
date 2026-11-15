use zgui::prelude::*;
use zgui::{component, view};

use super::data::{Stage, THREADS};
use super::focus_layer::FocusLayerProps;
use super::frame_grid::FrameGridProps;
use super::geometry::tracks_height;
use super::gesture::Gesture;
use super::readout::ReadoutProps;
use super::session::Session;
use super::span_labels::SpanLabelsProps;
use super::span_layer::SpanLayerProps;
use super::span_mark::SpanMarkProps;
use super::track_row::TrackRowProps;

/// The threads' tracks, as layers in one cell: the track rows behind, the frame grid, one
/// canvas of spans per stage, the outlines of the focused function, the labels, the hover and
/// selection marks, and the floating readout.
///
/// The cell takes every gesture itself. Canvases have no hit testing, so the pointer position
/// is turned into a lane and a time by hand, and the lane's spans are searched.
#[component]
pub fn Tracks(session: Session) -> impl IntoView {
    let gesture = Gesture::new(session);
    let rows = (0..THREADS.len())
        .map(|thread| view! { TrackRow(thread = thread) }.into_view())
        .collect::<Vec<_>>();
    let layers = Stage::ALL
        .iter()
        .map(|stage| view! { SpanLayer(session = session, stage = *stage) }.into_view())
        .collect::<Vec<_>>();
    // A memo, so the ring is placed again when the pointer reaches another span, not on every
    // move over the same one.
    let span = Memo::new(move |_| session.hover.get().map(|h| h.span));
    let hovered = Signal::derive_local(move || span.get());
    let selected = Signal::derive_local(move || session.selected.get());

    view! {
        stack(
            class = "prof-tracks",
            node_ref = session.tracks,
            tabindex = Focus::Sequential,
            a11y:role = {Role::Application},
            a11y:label = "Timeline tracks",
            a11y:description = "Arrows pan, W and S zoom, Home fits the capture, Escape clears the selection",
            style:height = format!("{}px", tracks_height()),
            on:pointer_down = move |ev| gesture.down(ev),
            on:pointer_move = move |ev| gesture.moved(ev),
            on:pointer_up = move |ev| gesture.up(ev),
            on:pointer_leave = move |_| gesture.left(),
            on:double_click = move |ev| gesture.double(ev),
            on:wheel = move |ev| gesture.wheel(ev),
            on:key_down = move |ev| gesture.key(ev)
        ) {
            column(class = "prof-tracks__rows") { {rows} }
            FrameGrid(session = session)
            box(class = "prof-layer") { {layers} }
            FocusLayer(session = session)
            SpanLabels(session = session)
            SpanMark(span = hovered, session = session, class = "prof-mark prof-mark--hover")
            SpanMark(span = selected, session = session, class = "prof-mark prof-mark--selected")
            Readout(session = session)
        }
    }
}
