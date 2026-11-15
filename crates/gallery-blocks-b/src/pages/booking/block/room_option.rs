use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Room, euros};
use super::reservation::Reservation;

/// One room as a card. The whole card is the radio's label, so pressing anywhere on it
/// chooses the room. A room too small for the party says so in place of its blurb.
#[component]
pub fn RoomOption(reservation: Reservation, room: Room) -> impl IntoView {
    let radio = NodeRef::new();
    let chosen = move || reservation.room.with(|id| id == room.id);
    let too_small = move || reservation.guests() > room.sleeps;
    let perks = room
        .perks
        .iter()
        .map(|&(icon, perk)| {
            view! {
                row(class = "booking-room__perk") {
                    Lucide(icon = icon, size = IconSize::Sm)
                    text {{perk}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        Label(
            control = radio,
            class = "booking-room",
            attr:data-chosen = move || chosen().then(|| "true".to_owned()),
            attr:data-small = move || too_small().then(|| "true".to_owned())
        ) {
            row(class = "booking-room__top") {
                RadioGroupItem(
                    node_ref = radio,
                    value = room.id,
                    label = room.name,
                    class = "booking-room__radio"
                )
                column(class = "booking-room__titles") {
                    text(class = "booking-room__name") {{room.name}}
                    // The blurb and the warning share one line, so a party too big for the
                    // room changes what the card says, not how tall it is.
                    stack(class = "booking-room__line") {
                        text(class = "booking-room__blurb") {{room.blurb}}
                        text(class = "booking-room__warning") {
                            {format!("Sleeps {} — fewer guests, or a bigger room.", room.sleeps)}
                        }
                    }
                    row(class = "booking-room__facts") {
                        row(class = "booking-room__perk") {
                            Lucide(icon = lucide::USERS, size = IconSize::Sm)
                            text {{format!("Sleeps {}", room.sleeps)}}
                        }
                        row(class = "booking-room__perk") {
                            Lucide(icon = lucide::BED_DOUBLE, size = IconSize::Sm)
                            text {{room.size}}
                        }
                        {perks}
                    }
                }
                column(class = "booking-room__price") {
                    text(class = "booking-room__amount") {{euros(room.nightly)}}
                    text(class = "booking-room__per") {"per night"}
                }
            }
        }
    }
}
