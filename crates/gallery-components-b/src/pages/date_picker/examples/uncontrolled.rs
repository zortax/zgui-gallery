use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn DatePickerUncontrolled() -> impl IntoView {
    install_stylesheet("example-date-picker-state", CSS);
    let chosen = RwSignal::new_local(String::from("2026-11-03"));
    let open = RwSignal::new_local(false);

    view! {
        column(class = "dp-state") {
            // The picker owns the date; the callbacks observe the value and the surface.
            DatePicker(
                default_value = Date::clamped(2026, 11, 3),
                label = "Launch date",
                on_change = UnsyncCallback::new(move |date: Option<Date>| {
                    chosen.set(date.map_or("None".to_owned(), |d| d.to_iso()));
                }),
                on_open_change = UnsyncCallback::new(move |is_open: bool| open.set(is_open))
            )
            row(class = "dp-state__readout") {
                text {"on_change"}
                text(class = "dp-state__value") {{move || chosen.get()}}
                text {"on_open_change"}
                text(class = "dp-state__value") {{move || open.get().to_string()}}
            }
        }
    }
}
