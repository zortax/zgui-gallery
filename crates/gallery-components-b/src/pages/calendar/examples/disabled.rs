use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("frame.css");

#[component]
pub fn CalendarDisabled() -> impl IntoView {
    install_stylesheet("example-calendar-frame", CSS);

    view! {
        Calendar(
            default_value = Date::clamped(2026, 10, 9),
            disabled = true,
            label = "Invoice date",
            class = "calendar-frame"
        )
    }
}
