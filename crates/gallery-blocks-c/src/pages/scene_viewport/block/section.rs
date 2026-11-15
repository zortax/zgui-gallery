use zgui::prelude::*;
use zgui::{component, view};

/// One part of a properties panel: a heading over its rows. Sections are never removed; a
/// panel that does not apply is replaced as a whole by the one that does.
#[component]
pub fn Section(title: &'static str, children: Children) -> impl IntoView {
    view! {
        column(class = "sv-section") {
            text(class = "sv-section__title") {{title}}
            {children.into_view_once()}
        }
    }
}

/// One labelled row of a section.
#[component]
pub fn Prop(label: &'static str, children: Children) -> impl IntoView {
    view! {
        row(class = "sv-prop") {
            box(class = "sv-prop__label") {
                text(class = "sv-prop__text") {{label}}
            }
            box(class = "sv-prop__value") {
                {children.into_view_once()}
            }
        }
    }
}
