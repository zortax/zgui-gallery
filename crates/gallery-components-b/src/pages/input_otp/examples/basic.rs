use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn InputOtpBasic() -> impl IntoView {
    view! {
        InputOtp(length = 6_usize, label = "One-time code")
    }
}
