use std::rc::Rc;

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("wide.css");
const TODAY: Date = Date::clamped(2026, 10, 15);

#[component]
pub fn DatePickerAvailable() -> impl IntoView {
    install_stylesheet("example-date-picker-wide", CSS);
    // Collection runs Tuesday to Friday, from tomorrow, for the next three weeks.
    let collection: DateFilter = Rc::new(|date: Date| {
        let ahead = date.to_days() - TODAY.to_days();
        let weekday = date.weekday();
        (1..=21).contains(&ahead)
            && !matches!(
                weekday,
                Weekday::Saturday | Weekday::Sunday | Weekday::Monday
            )
    });

    view! {
        DatePicker(
            today = TODAY,
            available = collection,
            label = "Collection day",
            placeholder = "Choose a collection day",
            class = "dp-wide"
        )
    }
}
