use gallery_kit::icons::IconSize;
use zgui::prelude::*;
use zgui::{component, view};

use super::bluetooth;
use super::format::{hours_minutes, percent};
use super::icon_slot::IconSlotProps;
use super::indicators::{BATTERY_ICONS, BELL_ICONS, VOLUME_ICONS};
use super::shell::Shell;
use super::wifi;

/// The tray button: the network, Bluetooth, volume, notification and battery indicators, which
/// opens and closes the flyout.
///
/// Each indicator is a slot holding all of its icons at once, so a tile switched in the flyout
/// changes the icon in place and the button never changes width. The charge has a fixed slot of
/// its own, in tabular figures.
#[component]
pub fn TrayButton(shell: Shell) -> impl IntoView {
    let slot = |read: fn(Shell) -> usize| Signal::derive_local(move || read(shell));
    let charge = move || percent(shell.charge.get());
    let label = move || {
        format!(
            "System menu, battery {}, {} left",
            percent(shell.charge.get()),
            hours_minutes(shell.minutes_left())
        )
    };

    view! {
        control(
            class = "qs-tray",
            node_ref = shell.tray,
            tabindex = Focus::Sequential,
            attr:data-open = move || Some(shell.open.get().to_string()),
            a11y:role = {Role::Button},
            a11y:label = label,
            a11y:expanded = move || shell.open.get(),
            on:click = move |_| shell.toggle_open()
        ) {
            IconSlot(
                icons = wifi::TRAY_ICONS,
                shown = slot(|s| s.wifi.tray_icon(s.airplane.get())),
                size = IconSize::Sm,
                class = "qs-tray__network"
            )
            IconSlot(
                icons = bluetooth::TRAY_ICONS,
                shown = slot(|s| s.bluetooth.tray_icon()),
                size = IconSize::Sm,
                class = "qs-tray__bluetooth"
            )
            IconSlot(icons = VOLUME_ICONS, shown = slot(Shell::volume_icon), size = IconSize::Sm, class = "qs-tray__volume")
            IconSlot(icons = BELL_ICONS, shown = slot(Shell::bell_icon), size = IconSize::Sm, class = "qs-tray__bell")
            row(class = "qs-tray__battery") {
                IconSlot(icons = BATTERY_ICONS, shown = slot(Shell::battery_icon), size = IconSize::Sm)
                text(class = "qs-tray__charge") {{move || charge()}}
            }
        }
    }
}
