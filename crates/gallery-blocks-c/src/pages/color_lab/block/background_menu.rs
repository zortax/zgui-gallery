use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::background_items::BackgroundItemsProps;
use super::lab::Lab;

/// The contrast background, as a well that opens a menu of white, black and the library.
#[component]
pub fn BackgroundMenu(lab: Lab) -> impl IntoView {
    view! {
        DropdownMenu {
            DropdownMenuTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Xs,
                class = "lab-well lab-well--menu",
                a11y:label = "Contrast background"
            ) {
                box(
                    class = "lab-well__chip",
                    style:background-color = move || Some(lab.background.get().css())
                )
                text(class = "lab-well__value") {{move || lab.background.get().to_hex()}}
                Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm, class = "lab-well__more")
            }
            DropdownMenuContent(
                class = "lab-backgrounds",
                placement = Placement::new(Side::Bottom, Align::End)
            ) {
                BackgroundItems(lab = lab)
            }
        }
    }
}
