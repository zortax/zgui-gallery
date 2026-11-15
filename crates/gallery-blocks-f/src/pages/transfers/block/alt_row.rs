use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::client::Client;
use super::limits::{self, ALT_DOWN, ALT_UP};

/// The alternative limits' switch, with what they are.
#[component]
pub fn AltRow(client: Client) -> impl IntoView {
    let on = Binding::controlled(
        Signal::derive_local(move || client.limits.get().alt),
        move |on: bool| client.limits.update(|l| l.alt = on),
    );
    let switch = NodeRef::new();
    let title = NodeRef::new();
    let detail = format!(
        "Down {} · up {}, for when the connection is needed elsewhere.",
        limits::label(ALT_DOWN),
        limits::label(ALT_UP)
    );

    view! {
        row(class = "xfer-alt") {
            box(class = "xfer-alt__icon") { Lucide(icon = lucide::TURTLE, size = IconSize::Sm) }
            column(class = "xfer-alt__text") {
                Label(node_ref = title, control = switch, class = "xfer-alt__title") {"Alternative speed limits"}
                text(class = "xfer-alt__detail") {{detail}}
            }
            Switch(node_ref = switch, checked = on, size = SwitchSize::Sm, labelled_by = title, class = "xfer-alt__switch")
        }
    }
}
