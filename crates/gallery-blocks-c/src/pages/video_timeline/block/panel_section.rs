use zgui::prelude::*;
use zgui::{component, view};

/// One part of the inspector: a heading over its fields. Sections are never removed; one that
/// does not apply to the selected clip keeps its place with its fields disabled.
#[component]
pub fn PanelSection(title: &'static str, children: Children) -> impl IntoView {
    view! {
        column(class = "vt-section") {
            text(class = "vt-section__title") {{title}}
            {children.into_view_once()}
        }
    }
}
