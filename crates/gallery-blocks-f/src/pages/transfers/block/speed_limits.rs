use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::alt_row::AltRowProps;
use super::client::Client;
use super::limit_row::LimitRowProps;
use super::limits;

/// The global speed limits: a button that reads the limits in force, and a popover with a
/// slider for each direction and the alternative limits' switch.
///
/// The button's gauge and turtle share one slot, and its text has a slot as wide as its
/// longest form, so turning the alternative limits on changes neither its size nor what is
/// next to it.
#[component]
pub fn SpeedLimits(client: Client) -> impl IntoView {
    let reading = move |upload: bool| move || limits::label(client.limits.get().kib(upload));
    let flag = |on: bool| on.then(|| "true".to_owned());

    view! {
        Popover {
            PopoverTrigger(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                class = "xfer-limits",
                attr:data-alt = move || flag(client.limits.get().alt),
                a11y:label = "Speed limits"
            ) {
                stack(class = "xfer-limits__icon") {
                    Lucide(icon = lucide::GAUGE, size = IconSize::Sm, class = "xfer-limits__normal")
                    Lucide(icon = lucide::TURTLE, size = IconSize::Sm, class = "xfer-limits__alt")
                }
                Lucide(icon = lucide::ARROW_DOWN, size = IconSize::Sm, class = "xfer-limits__arrow")
                text(class = "xfer-limits__reading") {{reading(false)}}
                Lucide(icon = lucide::ARROW_UP, size = IconSize::Sm, class = "xfer-limits__arrow")
                text(class = "xfer-limits__reading") {{reading(true)}}
            }
            PopoverContent(class = "xfer-limits-pop", placement = Placement::new(Side::Bottom, Align::End)) {
                PopoverHeader {
                    PopoverTitle {"Speed limits"}
                    PopoverDescription {"Shared out over every running transfer, by priority."}
                }
                column(class = "xfer-limits-pop__rows") {
                    LimitRow(client = client, upload = false)
                    LimitRow(client = client, upload = true)
                }
                Separator()
                AltRow(client = client)
            }
        }
    }
}
