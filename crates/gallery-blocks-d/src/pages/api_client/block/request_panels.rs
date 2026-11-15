use zgui::prelude::*;
use zgui::{component, view};

use super::request_panel::RequestPanelProps;
use super::workspace::Workspace;

/// The Params, Headers, Body and Auth of every open tab, stacked in one cell; switching tabs
/// only changes which one is visible, so each keeps its grid, its body's caret and its scroll.
#[component]
pub fn RequestPanels(ws: Workspace) -> impl IntoView {
    view! {
        stack(class = "apic-requests") {
            for id in move || ws.open.get(), key = |id: &u32| *id {
                RequestPanel(ws = ws, id = id)
            }
        }
    }
}
