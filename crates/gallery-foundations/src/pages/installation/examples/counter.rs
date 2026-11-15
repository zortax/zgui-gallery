use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::mark::{MINUS, PLUS};

#[component]
pub fn FirstCounter() -> impl IntoView {
    install_stylesheet("example-installation-counter", include_str!("counter.css"));

    // State lives in a signal. The component body runs once; the signal is what changes later.
    let count = RwSignal::new(0);

    view! {
        Card(class = "first-counter") {
            CardHeader {
                CardTitle {"Counter"}
                CardDescription {"One signal, three buttons and a reactive hole."}
            }
            CardContent {
                // A closure child is a reactive hole: it runs again when `count` changes.
                text(class = "first-counter__value") {{move || count.get().to_string()}}
            }
            CardFooter(class = "first-counter__actions") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Icon,
                    a11y:label = "Decrease",
                    on:click = move |_| count.update(|n| *n -= 1)
                ) {
                    Icon(icon = MINUS)
                }
                Button(
                    size = ButtonSize::Icon,
                    a11y:label = "Increase",
                    on:click = move |_| count.update(|n| *n += 1)
                ) {
                    Icon(icon = PLUS)
                }
                spacer()
                Button(variant = ButtonVariant::Ghost, on:click = move |_| count.set(0)) {"Reset"}
            }
        }
    }
}
