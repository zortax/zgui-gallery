use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::filter::Filter;

/// One chip of the type filter: its colour and its name. Where the chips are crowded they show
/// only their colours, and a tooltip names each one.
#[component]
pub fn FilterChip(filter: Filter, crowded: Signal<bool, LocalStorage>) -> impl IntoView {
    let asked = RwSignal::new_local(false);
    let open = Binding::controlled(
        Signal::derive_local(move || asked.get() && crowded.get()),
        move |open: bool| asked.set(open),
    );

    view! {
        Tooltip(open = open) {
            TooltipTrigger {
                ToggleGroupItem(
                    value = filter.key(),
                    class = format!("dusage-chip dusage-chip--{}", filter.key()),
                    label = format!("Show {}", filter.label().to_lowercase())
                ) {
                    box(class = "dusage-chip__dot", attr:data-kind = filter.swatch().key())
                    text(class = "dusage-chip__name") {{filter.label()}}
                }
            }
            TooltipContent {{filter.label()}}
        }
    }
}
