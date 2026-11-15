use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn InputOtpUncontrolled() -> impl IntoView {
    install_stylesheet("example-input-otp-state", CSS);
    let typed = RwSignal::new_local(String::from("71"));
    let completed = RwSignal::new_local(None::<String>);

    view! {
        column(class = "otp-state") {
            // The field owns the code. on_change sees every keystroke, on_complete the full code.
            InputOtp(
                length = 6_usize,
                default_value = "71",
                label = "Sign-in code",
                on_change = UnsyncCallback::new(move |code: String| typed.set(code)),
                on_complete = UnsyncCallback::new(move |code: String| completed.set(Some(code)))
            )
            row(class = "otp-state__readout") {
                text {"on_change"}
                text(class = "otp-state__value") {{move || format!("{:?}", typed.get())}}
                text {"on_complete"}
                text(class = "otp-state__value") {
                    {move || completed.get().map_or("—".to_owned(), |code| format!("{code:?}"))}
                }
            }
        }
    }
}
