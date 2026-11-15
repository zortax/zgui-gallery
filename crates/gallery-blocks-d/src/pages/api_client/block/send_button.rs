use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::workspace::Workspace;

/// Send and Cancel, stacked in one cell: the cell is as wide as the wider of the two, and only
/// the one that applies is visible, so Save after it never moves when a request goes out.
#[component]
pub fn SendButton(ws: Workspace, id: u32) -> impl IntoView {
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let idle = move || on(!ws.sender.is_sending(id));
    let busy = move || on(ws.sender.is_sending(id));

    view! {
        box(class = "apic-swap apic-send") {
            Button(
                size = ButtonSize::Sm,
                class = "apic-face apic-send__go",
                attr:data-on = idle,
                a11y:label = "Send",
                a11y:description = "Sends the request in the active environment. Ctrl+Enter",
                on:click = move |_| ws.send(id)
            ) {
                Lucide(icon = lucide::SEND_HORIZONTAL)
                "Send"
            }
            Button(
                size = ButtonSize::Sm,
                variant = ButtonVariant::Secondary,
                class = "apic-face apic-send__stop",
                attr:data-on = busy,
                a11y:label = "Cancel the request",
                on:click = move |_| ws.cancel(id)
            ) {
                Spinner(label = "Sending", class = "apic-send__spinner")
                "Cancel"
            }
        }
    }
}
