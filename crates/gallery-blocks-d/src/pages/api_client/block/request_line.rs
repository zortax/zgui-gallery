use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::method_select::MethodSelectProps;
use super::send_button::SendButtonProps;
use super::url_field::UrlFieldProps;
use super::workspace::Workspace;

/// One tab's request line: method, URL, Send or Cancel, Save. Save stays where it is while
/// there is nothing to save, disabled.
#[component]
pub fn RequestLine(ws: Workspace, id: u32) -> impl IntoView {
    let request = ws.request(id);
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let clean = Signal::derive_local(move || !request.is_dirty());

    view! {
        row(class = "apic-line apic-face", attr:data-on = move || on(ws.active.get() == id)) {
            MethodSelect(request = request)
            UrlField(ws = ws, request = request)
            SendButton(ws = ws, id = id)
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        class = "apic-save",
                        disabled = clean,
                        a11y:label = "Save to the collection",
                        on:click = move |_| ws.save()
                    ) {
                        Lucide(icon = lucide::SAVE)
                        "Save"
                    }
                }
                TooltipContent {
                    row(class = "apic-tip") {
                        text {"Save to the collection"}
                        Kbd {"Ctrl+S"}
                    }
                }
            }
        }
    }
}
