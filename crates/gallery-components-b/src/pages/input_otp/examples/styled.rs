use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The rules reach into the slots the field draws: `.zui-otp__slot` is each box.
const CSS: &str = include_str!("styled.css");

#[component]
pub fn InputOtpStyled() -> impl IntoView {
    install_stylesheet("example-input-otp-styled", CSS);

    view! {
        column(class = "doc-stack") {
            InputOtp(class = "otp-large", length = 4_usize, default_value = "2026", label = "Year")
            InputOtp(
                class = "otp-tiles",
                length = 6_usize,
                default_value = "A7K",
                label = "Room code"
            )
        }
    }
}
