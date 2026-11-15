use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::euros;
use super::reservation::Reservation;
use super::stay_calendar::short;

/// Asks the guest to confirm, then shows the confirmation in the same dialog.
///
/// The question and the confirmation are built together in one cell and cross-fade, so the
/// dialog is as tall as the taller of the two from the start and does not jump when the
/// booking is confirmed.
#[component]
pub fn ConfirmDialog(
    reservation: Reservation,
    open: RwSignal<bool, LocalStorage>,
) -> impl IntoView {
    let confirmed = RwSignal::new_local(false);
    // Opening again starts from the question, not from the last confirmation.
    let reset = UnsyncCallback::new(move |now: bool| {
        if now {
            confirmed.set(false);
        }
    });

    view! {
        Dialog(open = open, on_open_change = reset) {
            DialogContent(class = "booking-dialog") {
                stack(
                    class = "booking-dialog__views",
                    attr:data-confirmed = move || confirmed.get().then(|| "true".to_owned())
                ) {
                    column(class = "booking-done") {
                        box(class = "booking-done__mark") {
                            Lucide(icon = lucide::CIRCLE_CHECK, size = IconSize::Lg)
                        }
                        DialogHeader(class = "booking-done__header") {
                            DialogTitle {"You're booked!"}
                            DialogDescription {
                                "We've sent the confirmation to maya@example.com. \
                                 See you in Lisbon."
                            }
                        }
                        row(class = "booking-done__code") {
                            text {"Confirmation"}
                            text(class = "booking-done__number") {"CA-48217"}
                        }
                        DialogFooter {
                            DialogClose(variant = ButtonVariant::Default) {"Done"}
                        }
                    }
                    column(class = "booking-ask") {
                    DialogHeader {
                        DialogTitle {"Confirm your booking"}
                        DialogDescription {
                            {move || {
                                let room = reservation.room().name;
                                match reservation.dates() {
                                    Some((from, to)) => format!(
                                        "{room} at Casa Azul, {} to {}.",
                                        short(from),
                                        short(to)
                                    ),
                                    None => room.to_owned(),
                                }
                            }}
                        }
                    }
                    row(class = "booking-dialog__total") {
                        text {"Total due at the hotel"}
                        text(class = "booking-dialog__amount") {
                            {move || euros(reservation.quote().total)}
                        }
                    }
                    row(class = "booking-dialog__card") {
                        Lucide(icon = lucide::CREDIT_CARD, size = IconSize::Sm)
                        text {"Visa ending 4242 holds the booking"}
                    }
                    DialogFooter {
                        DialogClose(variant = ButtonVariant::Outline) {"Back"}
                        Button(
                            class = "booking-dialog__confirm",
                            on:click = move |_| confirmed.set(true)
                        ) {
                            "Confirm booking"
                        }
                    }
                    }
                }
            }
        }
    }
}
