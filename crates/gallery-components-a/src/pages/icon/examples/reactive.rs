use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::chevron::{CHEVRON_DOWN, CHEVRON_UP};

const CSS: &str = include_str!("reactive.css");

#[component]
pub fn IconReactive() -> impl IntoView {
    install_stylesheet("example-icon-reactive", CSS);
    let open = RwSignal::new_local(false);
    // One mounted icon whose glyph follows the signal, rather than two branches.
    let chevron = Signal::derive_local(move || if open.get() { CHEVRON_UP } else { CHEVRON_DOWN });

    view! {
        column(class = "disclosure") {
            Button(
                variant = ButtonVariant::Outline,
                class = "disclosure__trigger",
                a11y:expanded = move || open.get(),
                on:click = move |_| open.update(|o| *o = !*o)
            ) {
                "Order details"
                spacer()
                Icon(icon = chevron)
            }
            if move || open.get() {
                column(class = "disclosure__body") {
                    row(class = "disclosure__line") { text {"Subtotal"} text {"$82.00"} }
                    row(class = "disclosure__line") { text {"Shipping"} text {"$4.90"} }
                    row(class = "disclosure__line") { text {"Tax"} text {"$15.58"} }
                }
            } else {}
        }
    }
}
