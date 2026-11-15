use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{HOST, INITIALS, USER};
use super::format::{hours_minutes, percent};
use super::icon_slot::IconSlotProps;
use super::indicators::BATTERY_ICONS;
use super::power_menu::PowerMenuProps;
use super::shell::Shell;

/// The top of the flyout: who is signed in, the battery, and the settings, lock and power
/// buttons.
///
/// The charge and the time left have fixed slots in tabular figures, so the line keeps its
/// length while they count down, and while the power mode changes the time left.
#[component]
pub fn SessionRow(shell: Shell) -> impl IntoView {
    let battery = Signal::derive_local(move || shell.battery_icon());

    view! {
        row(class = "qs-session") {
            Avatar(label = USER, class = "qs-session__avatar") {{INITIALS}}
            column(class = "qs-session__who") {
                text(class = "qs-session__name") {{USER}}
                row(class = "qs-session__battery") {
                    IconSlot(icons = BATTERY_ICONS, shown = battery, size = IconSize::Sm)
                    text(class = "qs-session__charge") {{move || percent(shell.charge.get())}}
                    text(class = "qs-session__dot") {"·"}
                    text(class = "qs-session__left") {{move || format!("{} left", hours_minutes(shell.minutes_left()))}}
                }
            }
            row(class = "qs-session__actions") {
                Button(
                    variant = ButtonVariant::Secondary,
                    size = ButtonSize::Icon,
                    class = "qs-round qs-session__settings",
                    a11y:label = "Settings",
                    a11y:description = HOST,
                    on:click = move |_| shell.close()
                ) {
                    Lucide(icon = lucide::SETTINGS)
                }
                Button(
                    variant = ButtonVariant::Secondary,
                    size = ButtonSize::Icon,
                    class = "qs-round qs-session__lock",
                    a11y:label = "Lock screen",
                    on:click = move |_| shell.lock()
                ) {
                    Lucide(icon = lucide::LOCK)
                }
                PowerMenu(shell = shell)
            }
        }
    }
}
