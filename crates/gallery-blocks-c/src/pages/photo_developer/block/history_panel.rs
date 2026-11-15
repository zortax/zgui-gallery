use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::history::Step;
use super::history_row::{HistoryRowProps, ROW};

/// The current photo's steps, newest on top. Rows have a fixed height and are placed by
/// `transform` from their position, so a new step slides the others down instead of pushing
/// them. The list's length changes, so it keeps its scrollbar gutter at all times.
#[component]
pub fn HistoryPanel(room: Darkroom) -> impl IntoView {
    let count = move || {
        let history = room.history();
        format!("{:02} / {:02}", history.at + 1, history.steps.len())
    };
    let height = move || Some(format!("{}px", room.history().steps.len() as f64 * ROW));

    view! {
        column(class = "pd-history") {
            row(class = "pd-pane-head") {
                text(class = "pd-pane-head__title") {"History"}
                text(class = "pd-pane-head__meta pd-history__count") {{move || count()}}
            }
            column(class = "pd-history__scroll") {
                box(class = "pd-history__rows", style:height = height) {
                    for step in move || room.history().steps, key = |step: &Step| step.id {
                        HistoryRow(room = room, step = step)
                    }
                }
            }
        }
    }
}
