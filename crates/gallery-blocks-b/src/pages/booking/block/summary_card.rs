use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::confirm_dialog::ConfirmDialogProps;
use super::price_breakdown::PriceBreakdownProps;
use super::reservation::Reservation;
use super::stay_calendar::short;

/// The booking so far, its price and the button that reserves it. Every line is one line
/// that ellipsizes and every amount uses tabular figures, and the note under the button has
/// room for two lines from the start, so the card keeps its size as choices change.
#[component]
pub fn SummaryCard(reservation: Reservation) -> impl IntoView {
    let confirming = RwSignal::new_local(false);
    let blocked = Signal::derive_local(move || reservation.problem().is_some());
    let dates = move || match reservation.dates() {
        Some((from, to)) => format!("{} – {}", short(from), short(to)),
        None => "Dates not chosen yet".to_owned(),
    };
    let arrival = move || {
        reservation.arrival.with(|slot| {
            slot.first().map_or("No arrival time".to_owned(), |t| {
                format!("Arriving around {t}")
            })
        })
    };
    let guests = move || {
        let (adults, children) = (reservation.adults.get(), reservation.children.get());
        let mut text = format!("{adults} adult{}", if adults == 1 { "" } else { "s" });
        if children > 0 {
            text.push_str(&format!(
                ", {children} child{}",
                if children == 1 { "" } else { "ren" }
            ));
        }
        text
    };

    view! {
        Card(class = "booking-summary") {
            CardHeader {
                CardTitle {"Your stay"}
                CardDescription {{move || reservation.room().name}}
            }
            CardContent(class = "booking-summary__content") {
                column(class = "booking-summary__facts") {
                    row(class = "booking-summary__fact") {
                        Lucide(icon = lucide::CALENDAR_CHECK, size = IconSize::Sm)
                        text(class = "booking-summary__value") {{move || dates()}}
                    }
                    row(class = "booking-summary__fact") {
                        Lucide(icon = lucide::CLOCK, size = IconSize::Sm)
                        text(class = "booking-summary__value") {{move || arrival()}}
                    }
                    row(class = "booking-summary__fact") {
                        Lucide(icon = lucide::USERS, size = IconSize::Sm)
                        text(class = "booking-summary__value") {{move || guests()}}
                    }
                }
                Separator()
                PriceBreakdown(reservation = reservation)
            }
            CardFooter(class = "booking-summary__footer") {
                Button(
                    size = ButtonSize::Lg,
                    class = "booking-summary__reserve",
                    disabled = blocked,
                    on:click = move |_| confirming.set(true)
                ) {
                    "Reserve"
                }
                text(
                    class = "booking-summary__note",
                    attr:data-problem = move || reservation.problem().map(|_| "true".to_owned()),
                    a11y:live = zgui::vocab::Live::Polite
                ) {
                    {move || reservation.problem().unwrap_or("You won't be charged yet.")}
                }
            }
            ConfirmDialog(reservation = reservation, open = confirming)
        }
    }
}
