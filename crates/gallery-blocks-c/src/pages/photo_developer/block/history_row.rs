use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::history::Step;

/// The height of one row, in CSS pixels. Rows are placed in multiples of it.
pub const ROW: f64 = 28.0;

/// One step. Steps after the current one stay, dimmed, until a new change replaces them;
/// pressing any step goes back or forward to it.
#[component]
pub fn HistoryRow(room: Darkroom, step: Step) -> impl IntoView {
    let id = step.id;
    let index = move || {
        room.history()
            .steps
            .iter()
            .position(|s| s.id == id)
            .unwrap_or(0)
    };
    let place = move || {
        let history = room.history();
        let from_top = history.steps.len().saturating_sub(index() + 1);
        Some(format!("translateY({:.0}px)", from_top as f64 * ROW))
    };
    let state = move || {
        let at = room.history().at;
        let i = index();
        Some(
            if i == at {
                "current"
            } else if i > at {
                "undone"
            } else {
                "done"
            }
            .to_owned(),
        )
    };

    view! {
        control(
            class = "pd-step",
            tabindex = Focus::Sequential,
            style:transform = place,
            attr:data-state = state,
            a11y:role = {Role::Button},
            a11y:label = format!("{} {}", step.label, step.value),
            on:click = move |_| room.jump(index())
        ) {
            text(class = "pd-step__label") {{step.label.clone()}}
            text(class = "pd-step__value") {{step.value.clone()}}
        }
    }
}
