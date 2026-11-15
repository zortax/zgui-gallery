use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::VOLUMES;
use super::usage::{Phase, Usage};
use super::volume_card::VolumeCardProps;

/// The first screen: the volumes there are to scan, each with how full it is.
#[component]
pub fn StartScreen(usage: Usage) -> impl IntoView {
    let cards = (0..VOLUMES.len())
        .map(|index| view! { VolumeCard(usage = usage, index = index) }.into_view())
        .collect::<Vec<_>>();
    let shown = move || (usage.phase.get() == Phase::Choose).then(|| "true".to_owned());

    view! {
        column(class = "dusage-panel dusage-start", attr:data-shown = shown) {
            column(class = "dusage-start__intro") {
                box(class = "dusage-start__mark") { Lucide(icon = lucide::SCAN_SEARCH) }
                text(class = "dusage-start__title") {"Choose a disk to scan"}
                text(class = "dusage-start__lead") {
                    "Disk Usage maps where the space went, so you can choose what to clean up. \
                     Scanning only reads sizes; nothing is removed until you delete it from the \
                     collector."
                }
            }
            row(class = "dusage-start__volumes") {{cards}}
        }
    }
}
