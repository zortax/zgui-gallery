use zgui::prelude::*;
use zgui::{component, view};

use super::gesture::Grip;
use super::planner::{Gesture, HOUR, Planner, across};
use super::time::{long_day, span};

/// One event on the grid, placed from its slot beside the events it overlaps, or wherever a drag
/// has it. Pressing it starts a move; pressing its bottom edge starts a resize. Either way the
/// grid behind it captures the pointer and does the rest.
#[component]
pub fn EventChip(planner: Planner, id: u32) -> impl IntoView {
    let place = move || planner.place(id);
    let px = |minutes: f32| format!("{}px", minutes / 60.0 * HOUR);
    let across_days = move || {
        place().map(|(col, lane, width, _, _)| across(col, lane, width, planner.days().len()))
    };
    let dragged = move || {
        planner.live.get().filter(
            |live| matches!(live.gesture, Gesture::Move(at) | Gesture::Resize(at) if at == id),
        )
    };
    // The times it shows: where it will land while it is dragged, else its own.
    let times = move || match dragged() {
        Some(live) => Some(live.snapped()),
        None => planner.read(id, |e| (e.start, e.end)),
    };
    let size = move || {
        let (start, end) = times()?;
        match end - start {
            0..=30 => Some("short".to_owned()),
            31..=59 => Some("medium".to_owned()),
            _ => None,
        }
    };
    let flag = |on: bool| on.then(|| "true".to_owned());
    let cal = move || planner.read(id, |e| e.cal);
    let selected = move || planner.selected.get() == Some(id);
    let hidden = move || !cal().is_some_and(|cal| planner.is_shown(cal));
    // The grid keeps the focus and names the selected event to a screen reader, in full.
    let node = NodeRef::new();
    planner.active_event.track(node, selected);
    let label = move || {
        planner
            .read(id, |e| {
                let when = format!("{}, {}", long_day(e.day), span(e.start, e.end));
                match e.location.as_str() {
                    "" => format!("{}, {when}", e.title),
                    place => format!("{}, {when}, {place}", e.title),
                }
            })
            .unwrap_or_default()
    };

    view! {
        box(
            node_ref = node,
            class = "wcal-event",
            attr:data-cal = move || cal().map(|cal| cal.key().to_owned()),
            attr:data-size = size,
            attr:data-selected = move || flag(selected()),
            attr:data-dragging = move || flag(dragged().is_some()),
            attr:data-hidden = move || flag(hidden()),
            style:left = move || across_days().map(|(left, _)| left),
            style:width = move || across_days().map(|(_, width)| width),
            style:top = move || place().map(|p| px(p.3)),
            style:height = move || place().map(|p| px(p.4 - p.3)),
            a11y:role = {Role::GridCell},
            a11y:label = label,
            a11y:selected = selected,
            a11y:hidden = hidden,
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    planner.press_event(id, Grip::Body, ev.position.x.0, ev.position.y.0);
                }
            }
        ) {
            column(class = "wcal-event__card") {
                text(class = "wcal-event__title") {{move || planner.read(id, |e| e.title.clone()).unwrap_or_default()}}
                text(class = "wcal-event__time") {{move || times().map(|(start, end)| span(start, end)).unwrap_or_default()}}
                text(class = "wcal-event__place") {{move || planner.read(id, |e| e.location.clone()).unwrap_or_default()}}
            }
            box(
                class = "wcal-event__grip",
                on:pointer_down = move |ev| {
                    if ev.button == Some(PointerButton::Primary) {
                        planner.press_event(id, Grip::Bottom, ev.position.x.0, ev.position.y.0);
                    }
                }
            )
        }
    }
}
