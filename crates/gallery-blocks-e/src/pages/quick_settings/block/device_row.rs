use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::bluetooth::Link;
use super::data::DEVICES;
use super::shell::Shell;

/// One Bluetooth device: its icon, its name, where it stands and its own battery. Pressing it
/// connects, disconnects or pairs it.
///
/// The row is placed with `translateY`, at the slot the list works out for it; a device not
/// found yet waits, invisible, in the slot it will appear in. The spinner and the battery share
/// a slot at the end.
#[component]
pub fn DeviceRow(shell: Shell, index: usize) -> impl IntoView {
    let bt = shell.bluetooth;
    let device = DEVICES[index];
    let link = move || bt.link(index);
    let transform = move || Some(format!("translateY({}px)", bt.row_top(index)));
    let state = move || {
        Some(
            match link() {
                Link::Connected => "connected",
                Link::Disconnected => "disconnected",
                Link::Connecting => "connecting",
                Link::Found => "found",
                Link::Pairing => "pairing",
                Link::Unseen => "unseen",
            }
            .to_owned(),
        )
    };
    let detail = move || {
        match link() {
            Link::Connected => "Connected",
            Link::Disconnected => "Not connected",
            Link::Connecting => "Connecting…",
            Link::Found => device.kind.name(),
            Link::Pairing => "Pairing…",
            Link::Unseen => "",
        }
        .to_owned()
    };
    let battery = device.battery.map_or(String::new(), |b| format!("{b} %"));

    view! {
        box(
            class = "qs-device",
            style:transform = transform,
            attr:data-state = state,
            attr:data-battery = move || Some(device.battery.is_some().to_string())
        ) {
            control(
                class = "qs-device__row",
                tabindex = Focus::Sequential,
                state:disabled = move || !bt.on.get(),
                a11y:role = {Role::Button},
                a11y:label = device.name,
                a11y:description = detail,
                on:click = move |_| bt.choose(index)
            ) {
                box(class = "qs-device__icon") {
                    Lucide(icon = device.kind.icon())
                }
                column(class = "qs-device__text") {
                    text(class = "qs-device__name") {{device.name}}
                    text(class = "qs-device__detail") {{move || detail()}}
                }
                stack(class = "qs-device__end") {
                    row(class = "qs-device__battery") {
                        Lucide(icon = lucide::BATTERY_MEDIUM, size = IconSize::Sm)
                        text {{battery}}
                    }
                    box(class = "qs-device__busy") {
                        Spinner(label = "Working")
                    }
                }
            }
        }
    }
}
