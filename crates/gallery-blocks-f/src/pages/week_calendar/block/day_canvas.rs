use zgui::prelude::*;
use zgui::{component, view};

use super::day_columns::DayColumnsProps;
use super::event_chip::EventChipProps;
use super::ghost::{CreateGhostProps, DragReadoutProps};
use super::now_line::NowLineProps;
use super::planner::Planner;
use super::selection_frame::SelectionFrameProps;

/// The day columns, a whole day tall, with the events laid over them.
///
/// Every press on it captures the pointer here, whether it landed on an event, an event's bottom
/// edge or empty space, so the moves and the release of every drag come to this one element.
/// An event's own press listener has already said what was pressed; a press that nothing claimed
/// is on empty space and starts a new event.
#[component]
pub fn DayCanvas(planner: Planner) -> impl IntoView {
    let ids = move || {
        let days = planner.days();
        planner.events.with(|events| {
            events
                .iter()
                .filter(|e| days.contains(&e.day))
                .map(|e| e.id)
                .collect::<Vec<_>>()
        })
    };

    view! {
        box(
            node_ref = planner.canvas,
            class = "wcal-canvas",
            attr:data-dragging = move || planner.live.get().map(|_| "true".to_owned()),
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    planner.press_grid(ev.position.x.0, ev.position.y.0);
                    ev.capture_pointer();
                    // The grid takes the focus itself, so the arrow keys reach it.
                    ev.prevent_default();
                }
            },
            on:pointer_move = move |ev| {
                if planner.is_pressed() {
                    planner.drag(ev.position.x.0, ev.position.y.0);
                }
            },
            on:pointer_up = move |ev| {
                if planner.is_pressed() && ev.button == Some(PointerButton::Primary) {
                    ev.release_pointer();
                    planner.release();
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                planner.release();
            },
            on:double_click = move |ev| {
                if planner.selected.get_untracked().is_none() {
                    planner.create_at(ev.position.x.0, ev.position.y.0);
                }
            }
        ) {
            DayColumns(planner = planner)
            NowLine(planner = planner)
            for id in move || ids(), key = |id: &u32| *id {
                EventChip(planner = planner, id = id)
            }
            CreateGhost(planner = planner)
            SelectionFrame(planner = planner)
            DragReadout(planner = planner)
        }
    }
}
