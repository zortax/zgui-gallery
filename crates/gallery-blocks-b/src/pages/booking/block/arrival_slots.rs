use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::SLOTS;
use super::reservation::Reservation;

/// The arrival times as a single-choice toggle group. A slot that is fully booked is shown,
/// disabled, so the guest sees why it is missing.
#[component]
pub fn ArrivalSlots(reservation: Reservation) -> impl IntoView {
    let slots = SLOTS
        .iter()
        .map(|&(time, open)| {
            view! {
                ToggleGroupItem(
                    value = time,
                    disabled = !open,
                    label = format!("Arrive at {time}"),
                    class = "booking-slot"
                ) {
                    Lucide(icon = lucide::CLOCK, size = IconSize::Sm)
                    text {{time}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        ToggleGroup(
            value = reservation.arrival,
            selection = ToggleSelection::Single,
            variant = ToggleVariant::Outline,
            spacing = 2.0,
            label = "Arrival time",
            class = "booking-slots"
        ) {
            {slots}
        }
    }
}
