use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("label.css");

#[component]
pub fn InputOtpLabel() -> impl IntoView {
    install_stylesheet("example-input-otp-label", CSS);
    let name = NodeRef::new();
    let field = NodeRef::new();

    view! {
        column(class = "otp-label") {
            Label(node_ref = name, control = field) {"Authenticator code"}
            InputOtp(
                node_ref = field,
                labelled_by = name,
                length = 6_usize,
                groups = vec![3_usize, 3]
            )
            text(class = "otp-label__hint") {"Enter the code your authenticator app shows."}
        }
    }
}
