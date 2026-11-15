use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("rows.css");

#[component]
pub fn InputOtpStates() -> impl IntoView {
    install_stylesheet("example-input-otp-rows", CSS);

    view! {
        column(class = "otp-rows") {
            row(class = "otp-rows__row") {
                text(class = "otp-rows__name") {"disabled"}
                InputOtp(
                    length = 6_usize,
                    groups = vec![3_usize, 3],
                    default_value = "8301",
                    disabled = true,
                    label = "Code (disabled)"
                )
            }
            row(class = "otp-rows__row") {
                text(class = "otp-rows__name") {"invalid"}
                InputOtp(
                    length = 6_usize,
                    groups = vec![3_usize, 3],
                    default_value = "000000",
                    invalid = true,
                    label = "Code (invalid)"
                )
            }
        }
    }
}
