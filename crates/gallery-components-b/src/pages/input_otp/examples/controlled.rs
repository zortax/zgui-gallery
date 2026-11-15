use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");
const ROWS: &str = include_str!("rows.css");

#[component]
pub fn InputOtpControlled() -> impl IntoView {
    install_stylesheet("example-input-otp-state", CSS);
    install_stylesheet("example-input-otp-rows", ROWS);
    let pin = RwSignal::new_local(String::new());
    let gift = RwSignal::new_local(String::from("ZG"));

    // Refuse anything that is not a digit: the field only moves when `pin` does.
    let digits_only = Binding::controlled(pin, move |next: String| {
        if next.chars().all(|c| c.is_ascii_digit()) {
            pin.set(next);
        }
    });
    // Rewrite instead of refusing: letters and digits, upper-cased.
    let upper = Binding::controlled(gift, move |next: String| {
        if next.chars().all(|c| c.is_ascii_alphanumeric()) {
            gift.set(next.to_ascii_uppercase());
        }
    });

    view! {
        column(class = "otp-rows") {
            row(class = "otp-rows__row") {
                text(class = "otp-rows__name") {"PIN"}
                InputOtp(value = digits_only, length = 4_usize, label = "PIN, digits only")
            }
            row(class = "otp-rows__row") {
                text(class = "otp-rows__name") {"Gift card"}
                InputOtp(
                    value = upper,
                    length = 12_usize,
                    groups = vec![4_usize, 4, 4],
                    label = "Gift card code"
                )
            }
            row(class = "otp-state__readout") {
                text {"PIN"}
                text(class = "otp-state__value") {{move || format!("{:?}", pin.get())}}
                text {"Gift card"}
                text(class = "otp-state__value") {{move || format!("{:?}", gift.get())}}
            }
        }
    }
}
