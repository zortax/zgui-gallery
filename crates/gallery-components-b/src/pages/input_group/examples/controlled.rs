use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("controlled.css");

#[component]
pub fn InputGroupControlled() -> impl IntoView {
    install_stylesheet("example-input-group-controlled", CSS);
    let amount = RwSignal::new_local(String::from("1250"));
    // Keep digits and one decimal point with at most two places; refuse anything else.
    let money = Binding::controlled(amount, move |typed: String| {
        let mut seen_point = false;
        let mut places = 0;
        let cleaned: String = typed
            .chars()
            .filter(|c| match c {
                '0'..='9' if seen_point && places >= 2 => false,
                '0'..='9' => {
                    places += usize::from(seen_point);
                    true
                }
                '.' if !seen_point => {
                    seen_point = true;
                    true
                }
                _ => false,
            })
            .collect();
        amount.set(cleaned);
    });
    let fee = move || amount.with(|a| a.parse::<f64>().unwrap_or(0.0)) * 0.029 + 0.30;

    view! {
        column(class = "transfer") {
            InputGroup {
                InputGroupAddon {
                    InputGroupText {"€"}
                }
                InputGroupInput(value = money, placeholder = "0.00", a11y:label = "Amount")
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupText {"EUR"}
                }
            }
            text(class = "transfer__fee") {{move || format!("Processing fee: €{:.2}", fee())}}
        }
    }
}
