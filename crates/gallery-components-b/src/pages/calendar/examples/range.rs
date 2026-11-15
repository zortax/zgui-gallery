use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("range.css");
const TODAY: Date = Date::clamped(2026, 10, 15);
const NIGHTLY: i64 = 140;

#[component]
pub fn CalendarRange() -> impl IntoView {
    install_stylesheet("example-calendar-range", CSS);
    let stay = RwSignal::new_local(Some(DateRange::between(
        Date::clamped(2026, 10, 28),
        Date::clamped(2026, 11, 2),
    )));
    let nights = move || {
        stay.get()
            .and_then(|span| span.to.map(|to| to.to_days() - span.from.to_days()))
            .unwrap_or(0)
    };

    view! {
        column(class = "booking") {
            // Two months side by side: the first press picks check-in, the second check-out.
            Calendar(
                mode = CalendarMode::Range,
                range = stay,
                months = 2_usize,
                today = TODAY,
                label = "Stay",
                class = "booking__calendar"
            )
            row(class = "booking__summary") {
                column(class = "booking__dates") {
                    text(class = "booking__label") {"Check-in → check-out"}
                    text {
                        {move || match stay.get() {
                            Some(DateRange { from, to: Some(to) }) => format!("{from} → {to}"),
                            Some(DateRange { from, to: None }) => format!("{from} → …"),
                            None => "Choose your dates".to_owned(),
                        }}
                    }
                }
                column(class = "booking__price") {
                    text(class = "booking__label") {{move || format!("{} nights", nights())}}
                    text(class = "booking__total") {{move || format!("€{}", nights() * NIGHTLY)}}
                }
            }
        }
    }
}
