use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::darkroom::Darkroom;
use super::marks::Flag;

/// Pick and reject, as two toggles that exclude each other.
#[component]
pub fn FlagButtons(room: Darkroom) -> impl IntoView {
    let flag = move || room.marks_of(room.current.get()).flag;
    let toggle = move |which: Flag| {
        Binding::controlled(
            Signal::derive_local(move || flag() == which),
            move |on: bool| room.set_flag(if on { which } else { Flag::None }),
        )
    };
    view! {
        row(class = "pd-flags") {
            Tooltip {
                TooltipTrigger {
                    Toggle(
                        pressed = toggle(Flag::Pick),
                        size = ToggleSize::Sm,
                        label = "Flag as pick",
                        class = "pd-flag",
                        attr:data-flag = "pick"
                    ) {
                        Lucide(icon = lucide::FLAG, size = IconSize::Sm)
                    }
                }
                TooltipContent {"Flag as pick (P)"}
            }
            Tooltip {
                TooltipTrigger {
                    Toggle(
                        pressed = toggle(Flag::Reject),
                        size = ToggleSize::Sm,
                        label = "Reject",
                        class = "pd-flag",
                        attr:data-flag = "reject"
                    ) {
                        Lucide(icon = lucide::BAN, size = IconSize::Sm)
                    }
                }
                TooltipContent {"Reject (X)"}
            }
        }
    }
}
