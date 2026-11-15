use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn InputControlled() -> impl IntoView {
    install_stylesheet("example-input-state", CSS);
    let code = RwSignal::new_local(String::from("SPRING"));
    // The parent owns the value and decides what it becomes: letters and digits only,
    // upper-cased, at most ten characters. The field shows exactly what `read` says.
    let coupon = Binding::controlled(code, move |typed: String| {
        let cleaned: String = typed
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_uppercase())
            .take(10)
            .collect();
        code.set(cleaned);
    });

    view! {
        column(class = "doc-stack") {
            Input(
                label = "Coupon code",
                value = coupon,
                placeholder = "SUMMER24",
                class = "coupon-input" // gallery:hide
            )
            row(class = "input-state") {
                text {"Stored"}
                text(class = "input-state__value") {{move || format!("{:?}", code.get())}}
                text {{move || format!("{}/10", code.get().len())}}
            }
        }
    }
}
