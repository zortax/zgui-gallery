use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::VOLUMES;
use super::format;
use super::usage::{Phase, Usage};

/// What the status bar says the app is doing.
#[derive(Copy, Clone, PartialEq, Eq)]
enum State {
    Idle,
    Scanning,
    Stopped,
    Complete,
}

/// The line along the bottom: what the app is doing, the files and bytes counted, and the
/// path the scan has reached, ellipsized in a slot of fixed width. The states share one
/// stacked slot, so the counters after it never move.
#[component]
pub fn StatusBar(usage: Usage) -> impl IntoView {
    let phase = move || usage.phase.get();
    let state = move || match phase() {
        Phase::Choose => State::Idle,
        Phase::Scanning => State::Scanning,
        Phase::Ready if usage.stopped() => State::Stopped,
        Phase::Ready => State::Complete,
    };
    let shown = move |s: State| (state() == s).then(|| "true".to_owned());
    let path = move || match phase() {
        Phase::Scanning => usage.scanning_path(),
        Phase::Ready => usage.tree().mount.to_owned(),
        Phase::Choose => {
            let total: u64 = VOLUMES.iter().map(|v| v.capacity).sum();
            format!(
                "{} volumes · {} in all",
                VOLUMES.len(),
                format::bytes(total)
            )
        }
    };
    let counted = move || match phase() {
        Phase::Choose => String::new(),
        _ => usage.counted(),
    };
    let time = move || match phase() {
        Phase::Choose => String::new(),
        _ => usage.scan_time(),
    };

    view! {
        row(class = "dusage-status", a11y:role = {Role::Status}) {
            box(class = "dusage-status__phase") {
                row(class = "dusage-status__state", attr:data-shown = move || shown(State::Idle)) {
                    Lucide(icon = lucide::HARD_DRIVE, size = IconSize::Sm)
                    text {"Ready to scan"}
                }
                row(class = "dusage-status__state", attr:data-shown = move || shown(State::Scanning)) {
                    box(class = "dusage-status__pulse")
                    text {"Scanning…"}
                }
                row(class = "dusage-status__state", attr:data-shown = move || shown(State::Stopped)) {
                    Lucide(icon = lucide::CIRCLE_PAUSE, size = IconSize::Sm)
                    text {"Scan stopped"}
                }
                row(class = "dusage-status__state", attr:data-shown = move || shown(State::Complete)) {
                    Lucide(icon = lucide::CIRCLE_CHECK, size = IconSize::Sm)
                    text {"Scan complete"}
                }
            }
            text(class = "dusage-status__counted") {{move || counted()}}
            text(class = "dusage-status__path") {{move || path()}}
            text(class = "dusage-status__time") {{move || time()}}
        }
    }
}
