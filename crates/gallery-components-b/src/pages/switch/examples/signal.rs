use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("signal.css");

#[component]
pub fn SwitchSignal() -> impl IntoView {
    install_stylesheet("example-switch-signal", CSS);
    // One signal drives the switch and the preview, and the preview's button writes it too.
    let dark = RwSignal::new_local(false);
    let name = NodeRef::new();
    let control = NodeRef::new();
    let icon = Signal::derive_local(move || {
        if dark.get() {
            lucide::MOON
        } else {
            lucide::SUN
        }
    });

    view! {
        column(class = "doc-stack") {
            row(class = "dark-row") {
                Switch(node_ref = control, checked = dark, labelled_by = name)
                Label(node_ref = name, control = control) {"Dark editor"}
            }
            column(
                class = "dark-preview",
                attr:data-dark = move || dark.get().then(|| "true".to_owned())
            ) {
                row(class = "dark-preview__bar") {
                    text {"main.rs"}
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconXs,
                        a11y:label = "Toggle dark editor",
                        on:click = move |_| dark.update(|d| *d = !*d)
                    ) {
                        Lucide(icon = icon)
                    }
                }
                text(class = "dark-preview__code") {"fn main() { println!(\"hello\"); }"}
            }
        }
    }
}
