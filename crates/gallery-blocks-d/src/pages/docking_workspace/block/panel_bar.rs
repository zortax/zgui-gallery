use zgui::prelude::*;
use zgui::{component, view};

/// The thin bar at the top of a panel: what it shows, and its own few tools on the right.
#[component]
pub fn PanelBar(
    #[prop(into)] title: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        row(class = "dockw-bar") {
            text(class = "dockw-bar__title") {{title}}
            spacer()
            row(class = "dockw-bar__tools") {
                {children.map(Children::into_view_once)}
            }
        }
    }
}
