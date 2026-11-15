use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{SERVICE_PERCENT, euros};
use super::reservation::Reservation;

/// The lines that add up to the total.
#[component]
pub fn PriceBreakdown(reservation: Reservation) -> impl IntoView {
    let quote = Memo::new(move |_| reservation.quote());
    let line = move |label: Signal<String, LocalStorage>, amount: Signal<u32, LocalStorage>| {
        view! {
            row(class = "booking-price__line") {
                text(class = "booking-price__label") {{move || label.get()}}
                text(class = "booking-price__amount") {{move || euros(amount.get())}}
            }
        }
    };
    let nights = Signal::derive_local(move || {
        let q = quote.get();
        format!(
            "{} × {} night{}",
            euros(q.nightly),
            q.nights,
            if q.nights == 1 { "" } else { "s" }
        )
    });
    let fixed = |text: &str| Signal::stored_local(text.to_owned());
    let pick = move |field: fn(&super::reservation::Quote) -> u32| {
        Signal::derive_local(move || quote.with(field))
    };

    view! {
        column(class = "booking-price") {
            {line(nights, pick(|q| q.rooms))}
            {line(fixed("Cleaning"), pick(|q| q.cleaning))}
            {line(fixed(&format!("Service fee ({SERVICE_PERCENT}%)")), pick(|q| q.service))}
            {line(fixed("City tax"), pick(|q| q.tax))}
            Separator()
            row(class = "booking-price__line booking-price__total") {
                text {"Total"}
                text {{move || euros(quote.get().total)}}
            }
        }
    }
}
