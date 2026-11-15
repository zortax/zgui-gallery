use gallery_kit::icons::LucideProps;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::BATTERY_HEALTH;
use super::format::{duration, percent};
use super::indicators::BATTERY_ICONS;
use super::shell::Shell;

/// The battery: its charge as a number and a bar, the time left at the current rate, and its
/// health. The numbers have fixed slots in tabular figures.
#[component]
pub fn BatteryCard(shell: Shell) -> impl IntoView {
    let charge = Signal::derive_local(move || Some(shell.charge.get()));
    let icon = move || BATTERY_ICONS[shell.battery_icon()];

    view! {
        column(class = "qs-battery") {
            row(class = "qs-battery__top") {
                box(class = "qs-battery__icon") { Lucide(icon = Signal::derive_local(icon)) }
                text(class = "qs-battery__charge") {{move || percent(shell.charge.get())}}
                column(class = "qs-battery__left") {
                    text(class = "qs-battery__time") {{move || duration(shell.minutes_left())}}
                    text(class = "qs-battery__note") {"remaining on battery"}
                }
            }
            Progress(value = charge, label = "Battery charge", class = "qs-battery__bar")
            row(class = "qs-battery__facts") {
                text {"Health"}
                text(class = "qs-battery__fact") {{format!("{BATTERY_HEALTH} %")}}
                text {"Rate"}
                text(class = "qs-battery__fact") {{move || format!("{:.1} W", 60.0 / shell.power.get().minutes_per_percent() * 0.52)}}
            }
        }
    }
}
