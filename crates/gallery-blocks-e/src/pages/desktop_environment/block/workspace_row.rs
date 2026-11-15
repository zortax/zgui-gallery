use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::*;

use super::desktop::{Desktop, WORKSPACES};
use super::workspace_thumb::WorkspaceThumbProps;

/// The row of workspace thumbnails. A press between them closes the overview, as a press on
/// the background does.
#[component]
pub fn WorkspaceRow(desktop: Desktop, surface: NodeRef) -> impl IntoView {
    let presence = use_presence();
    let thumbs = (0..WORKSPACES)
        .map(|n| view! { WorkspaceThumb(desktop = desktop, workspace = n) }.into_view())
        .collect::<Vec<_>>();

    view! {
        row(
            node_ref = surface,
            class = "de-strip",
            attr:data-presence = move || presence.map(|p| p.state_name().to_owned()),
            a11y:role = {Role::Toolbar},
            a11y:label = "Workspaces",
            on:click = move |_| desktop.leave_overview()
        ) {
            {thumbs}
        }
    }
}
