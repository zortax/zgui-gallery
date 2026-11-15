use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::ROOMS;
use super::reservation::Reservation;
use super::room_option::RoomOptionProps;

/// The rooms as a radio group of cards.
#[component]
pub fn RoomPicker(reservation: Reservation) -> impl IntoView {
    let options = ROOMS
        .iter()
        .map(|room| view! { RoomOption(reservation = reservation, room = *room) }.into_view())
        .collect::<Vec<_>>();

    view! {
        RadioGroup(value = reservation.room, label = "Room", class = "booking-rooms") {
            {options}
        }
    }
}
