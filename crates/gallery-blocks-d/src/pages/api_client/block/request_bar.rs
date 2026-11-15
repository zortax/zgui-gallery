use zgui::prelude::*;
use zgui::{component, view};

use super::request_line::RequestLineProps;
use super::workspace::Workspace;

/// The method, the URL, Send and Save of the tab showing.
///
/// Every open tab has its own line, stacked in one cell, so each URL keeps its caret, its
/// selection and its undo history while another tab shows.
#[component]
pub fn RequestBar(ws: Workspace) -> impl IntoView {
    view! {
        stack(class = "apic-bar") {
            for id in move || ws.open.get(), key = |id: &u32| *id {
                RequestLine(ws = ws, id = id)
            }
        }
    }
}
