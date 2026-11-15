use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::monitor::Monitor;

/// Stop or continue the selected process, or end it.
///
/// Both buttons are always there and are disabled while nothing is selected. "Stop" and
/// "Continue" are stacked in one slot, so the button keeps the width of the wider one.
#[component]
pub fn ProcessActions(monitor: Monitor) -> impl IntoView {
    let none = Signal::derive_local(move || monitor.selected.get().is_none());
    let stopped = move || {
        monitor
            .selected
            .get()
            .is_some_and(|pid| monitor.is_stopped(pid))
    };
    let toggle = move |_: &mut EventCx<'_, events::Click>| {
        if let Some(pid) = monitor.selected.get_untracked() {
            monitor.toggle_stopped(pid);
        }
    };
    let end = move |_: &mut EventCx<'_, events::Click>| {
        if let Some(pid) = monitor.selected.get_untracked() {
            monitor.ask_end(pid);
        }
    };

    view! {
        row(class = "sysmon-actions") {
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                disabled = none,
                class = "sysmon-actions__stop",
                attr:data-stopped = move || stopped().then(|| "true".to_owned()),
                a11y:label = move || if stopped() { "Continue process" } else { "Stop process" },
                on:click = toggle
            ) {
                box(class = "sysmon-swap") {
                    row(class = "sysmon-swap__item sysmon-swap__item--stop") {
                        Lucide(icon = lucide::PAUSE)
                        "Stop"
                    }
                    row(class = "sysmon-swap__item sysmon-swap__item--continue") {
                        Lucide(icon = lucide::PLAY)
                        "Continue"
                    }
                }
            }
            Button(
                variant = ButtonVariant::Destructive,
                size = ButtonSize::Sm,
                disabled = none,
                class = "sysmon-actions__end",
                on:click = end
            ) {
                Lucide(icon = lucide::OCTAGON_X)
                "End process…"
            }
        }
    }
}
