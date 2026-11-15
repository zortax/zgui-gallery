use zgui::prelude::*;
use zgui::{component, view};

use super::data::{DURATION, TRACKS, Track};
use super::geometry::pct;
use super::panel_bar::PanelBarProps;
use super::workspace::Workspace;

/// The title screen's animation: a ruler, one track per animated property with its keyframes,
/// and a playhead that a press or a drag on the ruler or the tracks moves. The selected node's
/// track is lit.
#[component]
pub fn Timeline(ws: Workspace) -> impl IntoView {
    let studio = ws.studio;
    let lane = NodeRef::new();
    let scrubbing = StoredValue::new_local(false);
    let seek = move |x: f32| {
        let Some(b) = lane.window_bounds() else {
            return;
        };
        let scale = lane.scale().max(0.1);
        let at = (x - b.origin.x.0 / scale) / (b.size.width.0 / scale).max(1.0);
        let seconds = (f64::from(at) * DURATION).clamp(0.0, DURATION);
        studio.playhead.set((seconds * 100.0).round() / 100.0);
    };
    let time = move || {
        let t = studio.playhead.get();
        format!(
            "00:{:02}.{:02} / 00:{:02}.00",
            t.trunc() as u32,
            (t.fract() * 100.0).round() as u32 % 100,
            DURATION as u32
        )
    };
    let ticks = (0..=8)
        .map(|i| {
            let at = f64::from(i) / 8.0;
            let major = i % 2 == 0;
            view! {
                box(class = "dockw-tick", attr:data-major = major.then(|| "true".to_owned()), style:left = pct(at)) {
                    {major.then(|| view! { text(class = "dockw-tick__label") {{format!("{:.0}s", at * DURATION)}} }.into_view())}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let labels = TRACKS
        .iter()
        .map(|t| view! { TrackLabel(ws = ws, track = t) }.into_view())
        .collect::<Vec<_>>();
    let lanes = TRACKS
        .iter()
        .map(|t| view! { TrackLane(ws = ws, track = t) }.into_view())
        .collect::<Vec<_>>();

    view! {
        column(class = "dockw-pane") {
            PanelBar(title = "intro · 4 s, 60 fps") {
                text(class = "dockw-timeline__time") {{time}}
            }
            row(class = "dockw-timeline") {
                column(class = "dockw-timeline__names") {
                    box(class = "dockw-timeline__corner") {}
                    {labels}
                }
                column(
                    node_ref = lane,
                    class = "dockw-timeline__lanes",
                    on:pointer_down = move |ev| {
                        if ev.button == Some(PointerButton::Primary) {
                            ev.capture_pointer();
                            scrubbing.set_value(true);
                            seek(ev.position.x.0);
                        }
                    },
                    on:pointer_move = move |ev| {
                        if scrubbing.get_value() {
                            seek(ev.position.x.0);
                        }
                    },
                    on:pointer_up = move |ev| {
                        if scrubbing.get_value() {
                            scrubbing.set_value(false);
                            ev.release_pointer();
                        }
                    }
                ) {
                    box(class = "dockw-ruler") {{ticks}}
                    {lanes}
                    box(class = "dockw-playhead", style:left = move || Some(pct(studio.playhead.get() / DURATION)))
                }
            }
        }
    }
}

#[component]
fn TrackLabel(ws: Workspace, track: &'static Track) -> impl IntoView {
    let lit = move || (ws.studio.selected.get() == track.node).then(|| "true".to_owned());
    view! {
        row(class = "dockw-track__name", attr:data-lit = lit, on:pointer_down = move |_| ws.studio.selected.set(track.node)) {
            box(class = "dockw-track__swatch", attr:data-hue = track.hue.to_string())
            text(class = "dockw-track__label") {{track.label}}
        }
    }
}

#[component]
fn TrackLane(ws: Workspace, track: &'static Track) -> impl IntoView {
    let lit = move || (ws.studio.selected.get() == track.node).then(|| "true".to_owned());
    let span = match (track.keys.first(), track.keys.last()) {
        (Some(first), Some(last)) => (first / DURATION, (last - first) / DURATION),
        _ => (0.0, 0.0),
    };
    let keys = track
        .keys
        .iter()
        .map(|k| view! { box(class = "dockw-key", style:left = pct(k / DURATION)) }.into_view())
        .collect::<Vec<_>>();
    view! {
        box(class = "dockw-track", attr:data-lit = lit, attr:data-hue = track.hue.to_string()) {
            box(class = "dockw-track__span", style:left = pct(span.0), style:width = pct(span.1)) {}
            {keys}
        }
    }
}
