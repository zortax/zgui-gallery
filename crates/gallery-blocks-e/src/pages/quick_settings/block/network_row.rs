use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::NETWORKS;
use super::password_drawer::PasswordDrawerProps;
use super::shell::Shell;
use super::wifi::Link;

/// The signal icons by bars, one to three.
const SIGNAL: [&str; 3] = [lucide::WIFI_LOW, lucide::WIFI_HIGH, lucide::WIFI];

/// One network: its signal, its name and band, a lock if it has a password, and where it
/// stands. Pressing it joins it, or opens the row for the password.
///
/// "Connected", the spinner and the check share one slot at the end of the row, so joining a
/// network changes what the slot shows and nothing else.
#[component]
pub fn NetworkRow(shell: Shell, index: usize) -> impl IntoView {
    let wifi = shell.wifi;
    let network = NETWORKS[index];
    let link = move || wifi.link(index);
    let state = move || {
        Some(
            match link() {
                Link::Idle => "idle",
                Link::Asking => "asking",
                Link::Connecting => "connecting",
                Link::Connected => "connected",
            }
            .to_owned(),
        )
    };
    let detail = move || match link() {
        Link::Connected => format!("Connected · {}", network.band),
        Link::Connecting => format!("Connecting… · {}", network.band),
        _ if !network.secured => format!("Open · {}", network.band),
        _ => network.band.to_owned(),
    };
    let off = Signal::derive_local(move || !wifi.on.get());
    let row = NodeRef::new();

    view! {
        column(class = "qs-net", attr:data-state = state, a11y:role = {Role::ListItem}) {
            control(
                class = "qs-net__row",
                node_ref = row,
                tabindex = Focus::Sequential,
                state:disabled = move || off.get(),
                a11y:role = {Role::Button},
                a11y:label = network.name,
                a11y:description = detail,
                a11y:expanded = move || link() == Link::Asking,
                on:click = move |_| wifi.choose(index)
            ) {
                box(class = "qs-net__signal") {
                    Lucide(icon = SIGNAL[usize::from(network.strength.clamp(1, 3)) - 1])
                }
                column(class = "qs-net__text") {
                    text(class = "qs-net__name") {{network.name}}
                    text(class = "qs-net__detail") {{move || detail()}}
                }
                box(class = "qs-net__lock", attr:data-on = move || Some(network.secured.to_string())) {
                    Lucide(icon = lucide::LOCK, size = IconSize::Sm)
                }
                stack(class = "qs-net__status") {
                    box(class = "qs-net__status-item qs-net__status-item--check") {
                        Lucide(icon = lucide::CHECK, size = IconSize::Sm)
                    }
                    box(class = "qs-net__status-item qs-net__status-item--spin") {
                        Spinner(label = "Connecting")
                    }
                }
            }
            PasswordDrawer(shell = shell, index = index, row = row)
        }
    }
}
