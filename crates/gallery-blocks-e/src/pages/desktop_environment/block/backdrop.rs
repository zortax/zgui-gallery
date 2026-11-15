use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::*;

use super::apps::App;
use super::desktop::Desktop;
use super::overview_label::OverviewLabelProps;

/// The dimmed layer itself, which fades in and out with the overview.
#[component]
pub fn Backdrop(desktop: Desktop, surface: NodeRef) -> impl IntoView {
    let presence = use_presence();
    view! {
        box(
            node_ref = surface,
            class = "de-ov",
            attr:data-presence = move || presence.map(|p| p.state_name().to_owned()),
            on:click = move |_| desktop.leave_overview()
        ) {
            for app in move || desktop.overview_slots().into_iter().map(|(app, _)| app).collect::<Vec<_>>(),
                key = |app: &App| *app
            {
                OverviewLabel(desktop = desktop, app = app)
            }
        }
    }
}
