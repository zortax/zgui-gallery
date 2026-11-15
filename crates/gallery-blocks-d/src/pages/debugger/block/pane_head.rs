use zgui::prelude::*;
use zgui::{component, view};

/// The heading of a side-bar section: its title, and its actions on the right.
#[component]
pub fn PaneHead(
    title: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        row(class = "dbg-pane-head") {
            text(class = "dbg-pane-head__title") {{title}}
            spacer()
            row(class = "dbg-pane-head__actions") {
                {children.map(|c| c.into_view_once())}
            }
        }
    }
}
