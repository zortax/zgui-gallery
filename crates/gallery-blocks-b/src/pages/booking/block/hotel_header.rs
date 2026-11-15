use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The place being booked: its name, where it is and what guests think of it.
#[component]
pub fn HotelHeader() -> impl IntoView {
    view! {
        row(class = "booking-hotel") {
            box(class = "booking-hotel__art") {
                Lucide(icon = lucide::BED_DOUBLE, size = IconSize::Lg)
            }
            column(class = "booking-hotel__who") {
                row(class = "booking-hotel__name") {
                    text {"Casa Azul"}
                    Badge(variant = BadgeVariant::Secondary) {"Boutique hotel"}
                }
                row(class = "booking-hotel__meta") {
                    Lucide(icon = lucide::MAP_PIN, size = IconSize::Sm)
                    text {"Alfama, Lisbon"}
                    box(class = "booking-hotel__dot")
                    Lucide(icon = lucide::STAR, size = IconSize::Sm, class = "booking-hotel__star")
                    text(class = "booking-hotel__score") {"4.9"}
                    text {"(312 reviews)"}
                }
            }
            spacer()
            row(class = "booking-hotel__trust") {
                Lucide(icon = lucide::SHIELD_CHECK, size = IconSize::Sm)
                text {"Free cancellation until 48 hours before arrival"}
            }
        }
    }
}
