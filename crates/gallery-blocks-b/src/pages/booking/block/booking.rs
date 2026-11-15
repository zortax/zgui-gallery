use zgui::prelude::*;
use zgui::{component, view};

use super::arrival_slots::ArrivalSlotsProps;
use super::guest_counter::GuestCounterProps;
use super::hotel_header::HotelHeaderProps;
use super::reservation::Reservation;
use super::room_picker::RoomPickerProps;
use super::stay_calendar::StayCalendarProps;
use super::step::StepProps;
use super::summary_card::SummaryCardProps;

/// A reservation flow: dates, arrival time, guests and room on the left, and a summary with
/// the price on the right that confirms the booking in a dialog.
///
/// The steps scroll in a region of their own; the hotel and the summary stay where they are.
#[component]
pub fn Booking() -> impl IntoView {
    install_stylesheet("block-booking", include_str!("block.css"));
    let reservation = Reservation::new();

    view! {
        column(class = "booking") {
            HotelHeader()
            row(class = "booking__body") {
                column(class = "booking__form") {
                    Step(
                        number = 1,
                        title = "Dates",
                        hint = "Pick the night you arrive, then the day you leave."
                    ) {
                        StayCalendar(reservation = reservation)
                    }
                    Step(
                        number = 2,
                        title = "Arrival",
                        hint = "Check-in opens at 14:00."
                    ) {
                        ArrivalSlots(reservation = reservation)
                    }
                    Step(
                        number = 3,
                        title = "Guests",
                        hint = "Children under 13 stay free of city tax."
                    ) {
                        column(class = "booking-guests") {
                            GuestCounter(
                                label = "Adults",
                                note = "Ages 13 and over",
                                count = reservation.adults,
                                min = 1,
                                max = 4
                            )
                            GuestCounter(
                                label = "Children",
                                note = "Ages 2 to 12",
                                count = reservation.children,
                                min = 0,
                                max = 3
                            )
                        }
                    }
                    Step(
                        number = 4,
                        title = "Room",
                        hint = "Prices are per night, breakfast included."
                    ) {
                        RoomPicker(reservation = reservation)
                    }
                }
                SummaryCard(reservation = reservation)
            }
        }
    }
}
