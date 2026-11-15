use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::VOLUMES;
use super::usage::{Phase, Usage};
use super::volume_meter::VolumeMeterProps;

/// The app's name, the volume shown and how full it is, and the scan controls.
///
/// Stop and Rescan are one button whose two labels share a stacked slot, so it keeps its width
/// whichever it says.
#[component]
pub fn TitleBar(usage: Usage) -> impl IntoView {
    let choosing = Signal::derive_local(move || usage.phase.get() == Phase::Choose);
    let scanning = move || usage.phase.get() == Phase::Scanning;
    let shown = |on: bool| on.then(|| "true".to_owned());
    let volume = move || {
        let v = &VOLUMES[usage.volume.get()];
        format!("{} · {}", v.name, usage.tree().mount)
    };

    view! {
        row(class = "dusage-title") {
            row(class = "dusage-title__brand") {
                box(class = "dusage-title__logo") { Lucide(icon = lucide::CHART_PIE) }
                column(class = "dusage-title__titles") {
                    text(class = "dusage-title__name") {"Disk Usage"}
                    text(class = "dusage-title__volume") {{move || volume()}}
                }
            }
            VolumeMeter(usage = usage, class = "dusage-title__meter")
            spacer()
            row(class = "dusage-title__actions") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    disabled = choosing,
                    class = "dusage-title__volumes",
                    on:click = move |_| usage.choose()
                ) {
                    Lucide(icon = lucide::HARD_DRIVE, size = IconSize::Sm)
                    text {"All volumes"}
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    disabled = choosing,
                    class = "dusage-title__scan",
                    a11y:label = move || if scanning() { "Stop scanning" } else { "Scan again" }.to_owned(),
                    on:click = move |_| {
                        if usage.phase.get_untracked() == Phase::Scanning {
                            usage.stop_scan();
                        } else {
                            usage.rescan();
                        }
                    }
                ) {
                    box(class = "dusage-swap") {
                        row(class = "dusage-swap__item", attr:data-shown = move || shown(scanning())) {
                            Lucide(icon = lucide::CIRCLE_STOP, size = IconSize::Sm)
                            text {"Stop"}
                        }
                        row(class = "dusage-swap__item", attr:data-shown = move || shown(!scanning())) {
                            Lucide(icon = lucide::REFRESH_CW, size = IconSize::Sm)
                            text {"Rescan"}
                        }
                    }
                }
            }
        }
    }
}
