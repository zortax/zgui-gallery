use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn InputOtpSignal() -> impl IntoView {
    install_stylesheet("example-input-otp-state", CSS);
    // Shared both ways: typing writes the signal, and the buttons write it for the field.
    let code = RwSignal::new_local(String::new());
    // The field takes typed characters only, so offer pasting from the clipboard as a button.
    // Taken once while the component is built; the listener uses this copy.
    let clipboard = try_use_clipboard();
    let paste = move |_: &mut EventCx<'_, events::Click>| {
        if let Some(clipboard) = clipboard.as_ref() {
            clipboard.read_text(ClipboardKind::Standard, move |text| {
                let digits: String = text
                    .unwrap_or_default()
                    .chars()
                    .filter(char::is_ascii_digit)
                    .take(6)
                    .collect();
                code.set(digits);
            });
        }
    };

    view! {
        column(class = "otp-state") {
            InputOtp(value = code, length = 6_usize, groups = vec![3_usize, 3], label = "Code")
            row(class = "doc-row") {
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm, on:click = paste) {
                    Lucide(icon = lucide::CLIPBOARD_PASTE)
                    "Paste"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| code.set("428913".to_owned())
                ) {"Fill 428913"}
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    on:click = move |_| code.set(String::new())
                ) {"Clear"}
            }
            row(class = "otp-state__readout") {
                text {"Signal"}
                text(class = "otp-state__value") {{move || format!("{:?}", code.get())}}
            }
        }
    }
}
