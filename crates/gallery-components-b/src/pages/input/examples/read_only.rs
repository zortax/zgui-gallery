use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("read_only.css");
const KEY: &str = "sk_live_51Hc9fQ2eZvKYlo2C8Nw";

#[component]
pub fn InputReadOnly() -> impl IntoView {
    install_stylesheet("example-input-read-only", CSS);
    let name = NodeRef::new();
    let field = NodeRef::new();
    let copied = RwSignal::new_local(false);
    // Taken once while the component is built; the listener uses this copy.
    let clipboard = try_use_clipboard();
    let icon = Signal::derive_local(move || {
        if copied.get() {
            lucide::CHECK
        } else {
            lucide::COPY
        }
    });

    view! {
        column(class = "doc-stack") {
            Label(node_ref = name, control = field) {"Secret key"}
            row(class = "input-copy") {
                // Read-only text can still be focused, selected and copied.
                Input(
                    node_ref = field,
                    labelled_by = name,
                    default_value = KEY,
                    read_only = true,
                    class = "input-copy__key"
                )
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Icon,
                    a11y:label = "Copy secret key",
                    on:click = move |_| {
                        if let Some(clipboard) = clipboard.as_ref() {
                            clipboard.set_text(ClipboardKind::Standard, KEY);
                            copied.set(true);
                        }
                    }
                ) {
                    Lucide(icon = icon)
                }
            }
        }
    }
}
