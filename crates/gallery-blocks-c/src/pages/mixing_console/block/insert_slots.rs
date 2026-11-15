use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::data::SLOTS;
use super::effects_rack::EffectsRackProps;
use super::insert_slot::InsertSlotProps;
use super::mixer::Mixer;

/// The strip's insert slots, always all four, filled from the top. The whole list is the
/// trigger of the effects rack, a popover beside the strip where plug-ins are added, bypassed,
/// reordered and removed. The rack floats, so opening it moves nothing on the desk.
#[component]
pub fn InsertSlots(mixer: Mixer, channel: usize) -> impl IntoView {
    let name = mixer.track(channel).name;
    // The master is the last strip on the right, so its rack opens to the left.
    let side = if Mixer::is_master(channel) {
        Side::Left
    } else {
        Side::Right
    };
    let slots = (0..SLOTS)
        .map(|slot| {
            view! { InsertSlot(mixer = mixer, channel = channel, index = slot) }.into_view()
        })
        .collect::<Vec<_>>();
    view! {
        Popover {
            PopoverTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "mx-inserts",
                a11y:label = format!("{name} inserts")
            ) {
                {slots}
            }
            PopoverContent(
                placement = Placement::new(side, Align::Start),
                offset = 6.0,
                class = "mx-rack"
            ) {
                EffectsRack(mixer = mixer, channel = channel)
            }
        }
    }
}
