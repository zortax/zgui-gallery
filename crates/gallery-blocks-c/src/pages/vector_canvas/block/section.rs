use zgui::prelude::*;
use zgui::{component, view};

/// One part of the inspector: a heading over its fields. Sections are never removed; a
/// section that does not apply keeps its place with its fields disabled.
#[component]
pub fn Section(
    title: &'static str,
    #[prop(into, optional)] class: Classes,
    children: Children,
) -> impl IntoView {
    view! {
        column(class = "vc-section", class = class) {
            text(class = "vc-section__title") {{title}}
            {children.into_view_once()}
        }
    }
}
