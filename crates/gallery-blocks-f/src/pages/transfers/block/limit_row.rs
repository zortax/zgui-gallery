use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::client::Client;
use super::limits::{self, STEPS};

/// One direction's limit: its name, the rate it is set to in a slot of fixed width, and a
/// slider whose stops run from 64 KiB/s to no limit at all. While the alternative limits are
/// on the slider is disabled, and keeps its place.
#[component]
pub fn LimitRow(client: Client, upload: bool) -> impl IntoView {
    let value = Binding::controlled(
        Signal::derive_local(move || {
            let l = client.limits.get();
            if upload { l.up } else { l.down }
        }),
        move |v: f64| {
            client.limits.update(|l| {
                if upload {
                    l.up = v;
                } else {
                    l.down = v;
                }
            });
        },
    );
    let alt = Signal::derive_local(move || client.limits.get().alt);
    let reading = move || {
        let l = client.limits.get();
        limits::label(limits::step(if upload { l.up } else { l.down }))
    };
    let (name, icon) = if upload {
        ("Upload", lucide::ARROW_UP)
    } else {
        ("Download", lucide::ARROW_DOWN)
    };

    view! {
        column(class = "xfer-limit", attr:data-direction = if upload { "up" } else { "down" }) {
            row(class = "xfer-limit__head") {
                Lucide(icon = icon, size = IconSize::Sm, class = "xfer-limit__icon")
                text(class = "xfer-limit__name") {{name}}
                text(class = "xfer-limit__value") {{reading}}
            }
            Slider(
                value = value,
                min = 0.0,
                max = (STEPS.len() - 1) as f64,
                step = 1.0,
                disabled = alt,
                label = format!("{name} limit"),
                class = "xfer-limit__slider"
            )
        }
    }
}
