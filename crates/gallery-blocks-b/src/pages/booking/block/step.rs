use zgui::prelude::*;
use zgui::{component, view};

/// One numbered part of the form: a heading, a hint and the controls.
#[component]
pub fn Step(
    number: u32,
    #[prop(into)] title: String,
    #[prop(into)] hint: String,
    children: Children,
) -> impl IntoView {
    view! {
        column(class = "booking-step", a11y:role = {Role::Group}, a11y:label = title.clone()) {
            row(class = "booking-step__head") {
                box(class = "booking-step__number") {{number.to_string()}}
                column(class = "booking-step__titles") {
                    text(class = "booking-step__title") {{title}}
                    text(class = "booking-step__hint") {{hint}}
                }
            }
            column(class = "booking-step__body") {{children.into_view_once()}}
        }
    }
}
