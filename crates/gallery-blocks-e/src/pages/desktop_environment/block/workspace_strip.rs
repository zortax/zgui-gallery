use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::*;

use super::desktop::Desktop;
use super::workspace_row::WorkspaceRowProps;

/// The workspaces along the top of the overview. It slides down and fades in with the
/// overview, and floats over the space the overview's grid leaves free for it.
#[component]
pub fn WorkspaceStrip(desktop: Desktop) -> impl IntoView {
    let surface = NodeRef::new();
    let open = Signal::derive_local(move || desktop.overview.get());

    view! {
        Presence(present = open, surface = surface) {
            WorkspaceRow(desktop = desktop, surface = surface)
        }
    }
}
