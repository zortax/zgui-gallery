use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");
const TODAY: Date = Date::clamped(2026, 10, 15);

#[component]
pub fn DatePickerSignal() -> impl IntoView {
    install_stylesheet("example-date-picker-state", CSS);
    // The picker and the quick choices write the same signal.
    let remind = RwSignal::new_local(None::<Date>);
    let next_monday = {
        let days = 7 - TODAY.weekday().days_since(Weekday::Monday) as i32;
        TODAY.add_days(days)
    };

    view! {
        column(class = "dp-state") {
            DatePicker(value = remind, today = TODAY, label = "Reminder", placeholder = "Remind me")
            row(class = "dp-state__readout") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| remind.set(Some(TODAY.add_days(1)))
                ) {"Tomorrow"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| remind.set(Some(next_monday))
                ) {"Next Monday"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| remind.set(Some(TODAY.add_months(1)))
                ) {"In a month"}
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Xs,
                    on:click = move |_| remind.set(None)
                ) {"Clear"}
            }
        }
    }
}
