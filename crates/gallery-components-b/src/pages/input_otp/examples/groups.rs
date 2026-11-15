use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("rows.css");

#[component]
pub fn InputOtpGroups() -> impl IntoView {
    install_stylesheet("example-input-otp-rows", CSS);

    view! {
        column(class = "otp-rows") {
            row(class = "otp-rows__row") {
                text(class = "otp-rows__name") {"3 + 3"}
                InputOtp(length = 6_usize, groups = vec![3_usize, 3], label = "Code in threes")
            }
            row(class = "otp-rows__row") {
                text(class = "otp-rows__name") {"2 + 2 + 2"}
                InputOtp(length = 6_usize, groups = vec![2_usize, 2, 2], label = "Code in pairs")
            }
            row(class = "otp-rows__row") {
                text(class = "otp-rows__name") {"4 + 4"}
                InputOtp(length = 8_usize, groups = vec![4_usize, 4], label = "Recovery code")
            }
            row(class = "otp-rows__row") {
                text(class = "otp-rows__name") {"4"}
                InputOtp(length = 4_usize, label = "PIN")
            }
        }
    }
}
