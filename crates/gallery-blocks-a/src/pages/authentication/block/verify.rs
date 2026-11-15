use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::auth::{Flow, Step};

/// The code this demo accepts. A real application checks the code on its server.
const CODE: &str = "424242";

/// Six boxes for the code that was emailed, checked as soon as the last digit is in.
#[component]
pub fn Verify() -> impl IntoView {
    let flow = Flow::current();
    let toasts = use_toaster();
    let code = RwSignal::new_local(String::new());
    let wrong = RwSignal::new_local(false);
    let check = UnsyncCallback::new(move |entered: String| {
        if entered == CODE {
            flow.step.set(Step::Done);
        } else {
            wrong.set(true);
        }
    });
    let typing = UnsyncCallback::new(move |_: String| wrong.set(false));
    let resend = move |_: &mut EventCx<'_, events::Click>| {
        code.set(String::new());
        wrong.set(false);
        if let Some(toasts) = toasts {
            toasts.push(
                Toast::new("A new code is on its way")
                    .description(format!("Sent to {}", flow.email.get_untracked()))
                    .kind(ToastKind::Info),
            );
        }
    };

    view! {
        column(class = "auth-verify") {
            box(class = "auth-verify__icon") {
                Lucide(icon = lucide::MAIL_CHECK, size = IconSize::Lg)
            }
            column(class = "auth__heading") {
                text(class = "auth__title") {"Check your email"}
                text(class = "auth__lead") {{move || {
                    let email = flow.email.get();
                    format!("We sent a 6-digit code to {email}. It expires in 10 minutes.")
                }}}
            }
            column(class = "auth-verify__code") {
                InputOtp(
                    value = code,
                    length = 6_usize,
                    groups = vec![3_usize, 3_usize],
                    invalid = wrong,
                    on_change = typing,
                    on_complete = check,
                    label = "Verification code"
                )
                // The hint and the error share one line, so a wrong code moves nothing.
                stack(
                    class = "auth-verify__note",
                    attr:data-wrong = move || wrong.get().then(|| "true".to_owned()),
                    a11y:live = zgui::vocab::Live::Polite
                ) {
                    text(class = "auth-verify__hint") {"This demo accepts 424242."}
                    text(class = "auth-verify__error") {
                        "That code isn’t right. Check the email and try again."
                    }
                }
            }
            Button(
                class = "auth-form__submit",
                disabled = Signal::derive_local(move || code.with(|text| text.len() < 6)),
                on:click = move |_| check.run(code.get_untracked())
            ) {"Verify"}
            row(class = "auth-verify__links") {
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::Sm, on:click = move |_| {
                    flow.step.set(Step::Credentials);
                }) {
                    Lucide(icon = lucide::ARROW_LEFT, size = IconSize::Sm)
                    text {"Back"}
                }
                Button(variant = ButtonVariant::Link, size = ButtonSize::Sm, on:click = resend) {
                    "Resend code"
                }
            }
        }
    }
}
