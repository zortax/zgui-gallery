use zgui::prelude::*;
use zgui::{component, view};

use super::planner::{Gesture, HOUR, Live, Planner, across};
use super::time::{length, span};

/// How tall the readout is, to keep it clear of the box it labels.
const READOUT_H: f32 = 22.0;

fn px(minutes: f32) -> String {
    format!("{}px", minutes / 60.0 * HOUR)
}

/// The event being drawn on empty space, snapped to the quarter hour as it grows.
#[component]
pub fn CreateGhost(planner: Planner) -> impl IntoView {
    let live = move || {
        planner
            .live
            .get()
            .filter(|live| live.gesture == Gesture::Create)
    };
    let place = move || live().map(|live| across(live.col, 0.0, 1.0, planner.days().len()));
    view! {
        column(
            class = "wcal-ghost",
            attr:data-shown = move || live().map(|_| "true".to_owned()),
            style:left = move || place().map(|p| p.0),
            style:width = move || place().map(|p| p.1),
            style:top = move || live().map(|live| px(live.top)),
            style:height = move || live().map(|live| px(live.bottom - live.top))
        ) {
            text(class = "wcal-ghost__title") {"New event"}
            text(class = "wcal-ghost__time") {{move || live().map(|live| range(live)).unwrap_or_default()}}
        }
    }
}

/// The times a drag will land on, in a pill beside the dragged edge: under the bottom edge while
/// resizing, over the top edge otherwise. It never reaches past the hours, which would make the
/// grid's content taller for as long as the drag lasts: near midnight or the top of the day it
/// sits inside the event instead, and over the right half of the week it is aligned to the
/// column's right edge.
#[component]
pub fn DragReadout(planner: Planner) -> impl IntoView {
    let live = move || planner.live.get();
    let place = move || {
        live().map(|live| {
            let days = planner.days().len();
            let (left, width) = across(live.col, 0.0, 1.0, days);
            (live.col * 2 >= days && days > 1, left, width)
        })
    };
    let top = move || {
        live().map(|live| {
            let (start, end) = live.snapped();
            let above = f32::from(start) / 60.0 * HOUR - READOUT_H - 4.0;
            let below = f32::from(end) / 60.0 * HOUR + 4.0;
            let at = match live.gesture {
                Gesture::Resize(_) => below,
                _ if above < 0.0 => below,
                _ => above,
            };
            format!("{}px", at.clamp(0.0, 24.0 * HOUR - READOUT_H))
        })
    };
    view! {
        box(
            class = "wcal-readout-slot",
            attr:data-end = move || place().and_then(|(end, _, _)| end.then(|| "true".to_owned())),
            style:left = move || place().map(|p| p.1),
            style:width = move || place().map(|p| p.2),
            style:top = top
        ) {
            box(class = "wcal-readout", attr:data-shown = move || live().map(|_| "true".to_owned())) {
                text(class = "wcal-readout__range") {{move || live().map(|live| range(live)).unwrap_or_default()}}
                text(class = "wcal-readout__length") {{move || {
                    live().map(|live| {
                        let (start, end) = live.snapped();
                        length(end - start)
                    }).unwrap_or_default()
                }}}
            }
        }
    }
}

fn range(live: Live) -> String {
    let (start, end) = live.snapped();
    span(start, end)
}
