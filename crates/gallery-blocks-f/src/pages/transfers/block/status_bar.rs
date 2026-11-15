use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::client::Client;
use super::format;
use super::limits;

/// The line along the bottom: the connection, the DHT, the free space and the total rates,
/// each in a slot of fixed width with tabular figures. The limit in force sits beside each
/// rate, and the turtle shows while the alternative limits are on.
#[component]
pub fn StatusBar(client: Client) -> impl IntoView {
    let dht = move || client.swarm.with(|s| format!("{} nodes", s.dht));
    let free = move || {
        client
            .swarm
            .with(|s| format!("{} free", format::size_text(s.free)))
    };
    let down = move || client.swarm.with(|s| format::rate_text(s.total_down()));
    let up = move || client.swarm.with(|s| format::rate_text(s.total_up()));
    let cap =
        move |upload: bool| move || format!("[{}]", limits::label(client.limits.get().kib(upload)));
    let alt = move || client.limits.get().alt.then(|| "true".to_owned());

    view! {
        row(class = "xfer-status", a11y:role = {Role::Status}) {
            row(class = "xfer-status__item xfer-status__link") {
                box(class = "xfer-status__dot")
                text {"Connected · port 51413"}
            }
            row(class = "xfer-status__item") {
                Lucide(icon = lucide::NETWORK, size = IconSize::Sm)
                text(class = "xfer-status__key") {"DHT"}
                text(class = "xfer-status__value xfer-status__dht") {{dht}}
            }
            row(class = "xfer-status__item") {
                Lucide(icon = lucide::HARD_DRIVE, size = IconSize::Sm)
                text(class = "xfer-status__value xfer-status__free") {{free}}
            }
            spacer()
            box(class = "xfer-status__turtle", attr:data-on = alt, a11y:label = "Alternative speed limits are on") {
                Lucide(icon = lucide::TURTLE, size = IconSize::Sm)
            }
            row(class = "xfer-status__item xfer-status__rate", attr:data-tone = "down") {
                Lucide(icon = lucide::ARROW_DOWN, size = IconSize::Sm)
                text(class = "xfer-status__value xfer-status__speed") {{down}}
                text(class = "xfer-status__cap") {{cap(false)}}
            }
            row(class = "xfer-status__item xfer-status__rate", attr:data-tone = "up") {
                Lucide(icon = lucide::ARROW_UP, size = IconSize::Sm)
                text(class = "xfer-status__value xfer-status__speed") {{up}}
                text(class = "xfer-status__cap") {{cap(true)}}
            }
        }
    }
}
