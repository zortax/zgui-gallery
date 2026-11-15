use std::rc::Rc;

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{TODAY, booked};
use super::reservation::Reservation;

/// Two months to choose the stay from. Past days and nights already taken are not offered.
#[component]
pub fn StayCalendar(reservation: Reservation) -> impl IntoView {
    let open: DateFilter = Rc::new(|date: Date| date.to_days() >= TODAY.to_days() && !booked(date));
    let summary = move || match reservation.dates() {
        Some((from, to)) => {
            let nights = reservation.nights();
            let s = if nights == 1 { "" } else { "s" };
            format!("{} → {} · {nights} night{s}", short(from), short(to))
        }
        None => "Now pick the day you leave".to_owned(),
    };

    view! {
        column(class = "booking-calendar") {
            Calendar(
                mode = CalendarMode::Range,
                range = reservation.stay,
                months = 2_usize,
                default_month = TODAY,
                today = TODAY,
                available = open,
                label = "Stay"
            )
            row(class = "booking-calendar__foot") {
                text(class = "booking-calendar__summary") {{move || summary()}}
                spacer()
                row(class = "booking-legend") {
                    box(class = "booking-legend__swatch booking-legend__swatch--taken")
                    text {"Taken"}
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    on:click = move |_| reservation.stay.set(None)
                ) {"Clear dates"}
            }
        }
    }
}

/// `2026-10-22` becomes `Thu 22 Oct`.
pub fn short(date: Date) -> String {
    let locale = Locale::current();
    let month = &locale.month_name(date.month())[..3];
    let weekday = &locale.weekdays[date.weekday() as usize][..3];
    format!("{weekday} {} {month}", date.day())
}
