use std::rc::Rc;

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("booking.css");
const TODAY: Date = Date::clamped(2026, 10, 15);

#[component]
pub fn DatePickerBooking() -> impl IntoView {
    install_stylesheet("example-date-picker-booking", CSS);
    let day = RwSignal::new_local(None::<Date>);
    let time = RwSignal::new_local(String::new());
    let booked = RwSignal::new_local(None::<String>);
    let weekdays: DateFilter = Rc::new(|date: Date| {
        date > TODAY && !matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday)
    });
    let locale = Locale::current();
    let incomplete =
        Signal::derive_local(move || day.get().is_none() || time.with(String::is_empty));
    let book = move || {
        if let Some(date) = day.get_untracked() {
            booked.set(Some(format!(
                "{} at {}",
                locale.day_label(date),
                time.get_untracked()
            )));
        }
    };

    view! {
        Card(class = "appointment") {
            CardHeader {
                CardTitle {"Book a consultation"}
                CardDescription {"30 minutes with a specialist, by video call."}
            }
            CardContent {
                FieldGroup {
                    Field {
                        FieldLabel {"Day"}
                        DatePicker(
                            value = day,
                            today = TODAY,
                            available = weekdays,
                            label = "Day",
                            placeholder = "Choose a weekday",
                            class = "appointment__picker"
                        )
                    }
                    Field {
                        FieldLabel {"Time"}
                        Select(value = time) {
                            SelectTrigger(label = "Time", class = "appointment__time") {
                                SelectValue(placeholder = "Choose a time")
                            }
                            SelectContent {
                                SelectItem(value = "09:30") {"09:30"}
                                SelectItem(value = "11:00") {"11:00"}
                                SelectItem(value = "14:15") {"14:15"}
                                SelectItem(value = "16:45") {"16:45"}
                            }
                        }
                    }
                }
            }
            CardFooter(class = "appointment__footer") {
                Button(disabled = incomplete, on:click = move |_| book()) {"Book appointment"}
                if move || booked.with(Option::is_some) {
                    row(class = "appointment__done") {
                        Lucide(icon = lucide::CIRCLE_CHECK, size = IconSize::Sm)
                        text {{move || booked.get().unwrap_or_default()}}
                    }
                } else {}
            }
        }
    }
}
