//! The Booking block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::booking::BookingProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/booking.rs",
    "block/reservation.rs",
    "block/step.rs",
    "block/hotel_header.rs",
    "block/stay_calendar.rs",
    "block/arrival_slots.rs",
    "block/guest_counter.rs",
    "block/room_picker.rs",
    "block/room_option.rs",
    "block/summary_card.rs",
    "block/price_breakdown.rs",
    "block/confirm_dialog.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Booking",
            lead = "A reservation flow with a two-month range calendar, arrival slots, a guest \
                stepper, room cards, a price summary and a confirmation dialog.",
            trail = vec!["Blocks", "Forms"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                Booking()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "calendar") {"Calendar"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "radio-group") {"Radio Group"}
                    PageLink(to = "card") {"Card"}
                    PageLink(to = "dialog") {"Dialog"}
                    PageLink(to = "label") {"Label"}
                }
                Prose(text = "Each room card is a `Label` whose `control` is its \
                    `RadioGroupItem`, so pressing anywhere on the card selects the room.")
            }
        }
    }
}
