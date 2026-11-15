use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::capture::capture;
use super::data::THREADS;
use super::format::grouped;
use super::geometry::{HEAD, track_height};

/// The background of one thread's track: its header line and the band its spans are drawn on.
/// Its height comes from the same geometry the canvases draw with.
#[component]
pub fn TrackRow(thread: usize) -> impl IntoView {
    let info = &THREADS[thread];
    let spans = capture().lanes[thread].iter().map(Vec::len).sum::<usize>();
    let icon = if thread == 0 {
        lucide::APP_WINDOW
    } else if thread == 1 {
        lucide::MONITOR
    } else {
        lucide::CPU
    };

    view! {
        column(
            class = "prof-track",
            attr:data-thread = thread.to_string(),
            style:height = format!("{}px", track_height(thread))
        ) {
            row(class = "prof-track__head", style:height = format!("{HEAD}px")) {
                box(class = "prof-track__icon") { Lucide(icon = icon, size = IconSize::Sm) }
                text(class = "prof-track__name") {{info.name}}
                text(class = "prof-track__detail") {{info.detail}}
                text(class = "prof-track__count") {{format!("{} spans", grouped(spans))}}
            }
            box(class = "prof-track__lanes")
        }
    }
}
