use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::VOLUMES;
use super::usage::Usage;
use super::volume_meter::VolumeMeterProps;

/// One volume on the start screen, with a button that scans it.
#[component]
pub fn VolumeCard(usage: Usage, index: usize) -> impl IntoView {
    let volume = &VOLUMES[index];
    let mount = usage.mount(index);

    view! {
        column(class = "dusage-volume", attr:data-tone = volume.tone) {
            row(class = "dusage-volume__top") {
                box(class = "dusage-volume__icon") { Lucide(icon = volume.icon) }
                column(class = "dusage-volume__titles") {
                    text(class = "dusage-volume__name") {{volume.name}}
                    text(class = "dusage-volume__device") {{volume.device}}
                }
            }
            row(class = "dusage-volume__mount") {
                Lucide(icon = lucide::FOLDER_OPEN, size = IconSize::Sm)
                text {{mount}}
            }
            VolumeMeter(usage = usage, volume = index, class = "dusage-volume__meter")
            Button(
                class = format!("dusage-volume__scan dusage-volume__scan--{}", volume.tone),
                on:click = move |_| usage.scan(index)
            ) {
                Lucide(icon = lucide::SCAN_SEARCH)
                text {{format!("Scan {}", volume.name)}}
            }
        }
    }
}
