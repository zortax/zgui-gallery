use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::history_panel::HistoryPanelProps;
use super::navigator::NavigatorProps;

/// The left-hand panel: the navigator above the history.
#[component]
pub fn LeftPanel(room: Darkroom) -> impl IntoView {
    view! {
        column(class = "pd-left") {
            Navigator(room = room)
            HistoryPanel(room = room)
        }
    }
}
