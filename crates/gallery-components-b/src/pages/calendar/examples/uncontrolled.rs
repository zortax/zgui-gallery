use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn CalendarUncontrolled() -> impl IntoView {
    install_stylesheet("example-calendar-state", CSS);
    let seen = RwSignal::new_local(None::<Option<Date>>);

    view! {
        column(class = "calendar-state") {
            // The calendar owns the date from default_value. Pressing the chosen day clears it.
            Calendar(
                default_value = Date::clamped(2026, 10, 15),
                label = "Start date",
                on_change = UnsyncCallback::new(move |date: Option<Date>| seen.set(Some(date)))
            )
            row(class = "calendar-state__readout") {
                text {"on_change"}
                text(class = "calendar-state__value") {
                    {move || match seen.get() {
                        None => "not called yet".to_owned(),
                        Some(None) => "None".to_owned(),
                        Some(Some(date)) => format!("Some({date})"),
                    }}
                }
            }
        }
    }
}
