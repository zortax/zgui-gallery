use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const STEPS: [&str; 3] = ["shipping", "payment", "review"];

#[component]
pub fn TabsControlled() -> impl IntoView {
    install_stylesheet("example-tabs-controlled", include_str!("controlled.css"));
    let step = RwSignal::new_local("shipping".to_owned());
    let index = move || STEPS.iter().position(|s| *s == step.get()).unwrap_or(0);
    let go = move |by: isize| {
        let next = index().saturating_add_signed(by).min(STEPS.len() - 1);
        step.set(STEPS[next].to_owned());
    };

    view! {
        column(class = "tabs-controlled") {
            Tabs(value = step, label = "Checkout") {
                TabsList {
                    TabsTrigger(value = "shipping") {"1. Shipping"}
                    TabsTrigger(value = "payment") {"2. Payment"}
                    TabsTrigger(value = "review") {"3. Review"}
                }
                TabsContent(value = "shipping") {
                    column(class = "tabs-controlled__panel") {
                        Label {"Street address"}
                        Input(label = "Street address", placeholder = "221B Baker Street")
                    }
                }
                TabsContent(value = "payment") {
                    column(class = "tabs-controlled__panel") {
                        Label {"Card number"}
                        Input(label = "Card number", placeholder = "4242 4242 4242 4242")
                    }
                }
                TabsContent(value = "review") {
                    column(class = "tabs-controlled__panel") {
                        text {"Everything looks good. Place the order?"}
                    }
                }
            }
            row(class = "tabs-controlled__actions") {
                Button(
                    variant = ButtonVariant::Outline,
                    disabled = Signal::derive_local(move || index() == 0),
                    on:click = move |_| go(-1)
                ) {"Back"}
                Button(on:click = move |_| go(1)) {
                    {move || if index() == STEPS.len() - 1 { "Place order" } else { "Continue" }}
                }
            }
        }
    }
}
