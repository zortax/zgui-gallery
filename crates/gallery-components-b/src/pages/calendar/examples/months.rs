use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("frame.css");

#[component]
pub fn CalendarMonths() -> impl IntoView {
    install_stylesheet("example-calendar-frame", CSS);

    view! {
        // Three months from a chosen first month. The arrows step all three together.
        Calendar(
            months = 3_usize,
            default_month = Date::clamped(2026, 11, 1),
            today = Date::clamped(2026, 10, 15),
            label = "Quarter",
            class = "calendar-frame"
        )
    }
}
