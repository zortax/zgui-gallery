use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::icon_slot::IconSlotProps;
use super::indicators::BRIGHTNESS_ICONS;
use super::shell::Shell;

/// Screen brightness. The sun beside it has a ray for each third, its three drawings stacked
/// in one slot.
#[component]
pub fn BrightnessSlider(shell: Shell) -> impl IntoView {
    let icon = Signal::derive_local(move || shell.brightness_icon());

    view! {
        row(class = "qs-level qs-level--brightness") {
            box(class = "qs-level__icon") {
                IconSlot(icons = BRIGHTNESS_ICONS, shown = icon)
            }
            Slider(
                value = shell.brightness,
                min = 5.0,
                max = 100.0,
                step = 5.0,
                label = "Brightness",
                class = "qs-level__slider"
            )
            // The volume row has its output arrow here; this one keeps the place, so both
            // tracks end at the same x.
            box(class = "qs-level__end")
        }
    }
}
