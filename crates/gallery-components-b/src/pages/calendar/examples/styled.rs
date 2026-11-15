use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// `--zui-calendar-cell` sizes every day; each day carries data-today, data-selected,
/// data-range and data-outside for the style sheet to select on.
const CSS: &str = include_str!("styled.css");

#[component]
pub fn CalendarStyled() -> impl IntoView {
    install_stylesheet("example-calendar-styled", CSS);

    view! {
        row(class = "doc-row calendar-styles") {
            Calendar(
                class = "calendar-large",
                default_value = Date::clamped(2026, 10, 23),
                today = Date::clamped(2026, 10, 15),
                label = "Large"
            )
            Calendar(
                class = "calendar-round",
                mode = CalendarMode::Range,
                default_range = DateRange::between(
                    Date::clamped(2026, 10, 12),
                    Date::clamped(2026, 10, 16)
                ),
                label = "Rounded range"
            )
        }
    }
}
