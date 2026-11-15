use core::time::Duration;

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");
/// The code this example accepts. A real application asks its server.
const EXPECTED: &str = "428913";

#[derive(Copy, Clone, PartialEq)]
enum Status {
    Typing,
    Checking,
    Wrong,
    Verified,
}

impl Status {
    const fn name(self) -> &'static str {
        match self {
            Self::Typing => "typing",
            Self::Checking => "checking",
            Self::Wrong => "wrong",
            Self::Verified => "verified",
        }
    }
}

#[component]
pub fn InputOtpDemo() -> impl IntoView {
    install_stylesheet("example-input-otp-demo", CSS);
    let code = RwSignal::new_local(String::new());
    let status = RwSignal::new_local(Status::Typing);
    let timer = StoredValue::new_local(None::<zgui::view::time::TimeoutHandle>);
    // The window's clock, taken once while the component is built.
    let clock = Timers::current();
    let name = NodeRef::new();

    let on_change = UnsyncCallback::new(move |_: String| {
        if status.get_untracked() == Status::Wrong {
            status.set(Status::Typing);
        }
    });
    let on_complete = UnsyncCallback::new(move |entered: String| {
        status.set(Status::Checking);
        let verdict = if entered == EXPECTED {
            Status::Verified
        } else {
            Status::Wrong
        };
        let done = clock.as_ref().map(|clock| {
            clock.set_timeout(Duration::from_millis(900), move || status.set(verdict))
        });
        timer.set_value(done);
    });

    view! {
        Card(class = "otp-demo") {
            CardHeader {
                CardTitle {"Check your email"}
                CardDescription {"Enter the 6-digit code we sent to ada@example.com."}
            }
            CardContent(class = "otp-demo__body") {
                Label(node_ref = name) {"Verification code"}
                InputOtp(
                    value = code,
                    length = 6_usize,
                    groups = vec![3_usize, 3_usize],
                    labelled_by = name,
                    invalid = Signal::derive_local(move || status.get() == Status::Wrong),
                    disabled = Signal::derive_local(move || status.get() == Status::Verified),
                    on_change = on_change,
                    on_complete = on_complete
                )
                row(
                    class = "otp-demo__status",
                    attr:data-status = move || Some(status.get().name().to_owned())
                ) {
                    {move || match status.get() {
                        Status::Typing => AnyView::new(view! { text {"Expires in 10 minutes. (Try 428913.)"} }),
                        Status::Checking => AnyView::new(view! { Spinner() text {"Checking…"} }),
                        Status::Wrong => AnyView::new(view! {
                            Lucide(icon = lucide::CIRCLE_ALERT, size = IconSize::Sm, class = "otp-demo__mark")
                            text {"That code is not right. Check the email and try again."}
                        }),
                        Status::Verified => AnyView::new(view! {
                            Lucide(icon = lucide::CIRCLE_CHECK, size = IconSize::Sm, class = "otp-demo__mark")
                            text {"Email verified."}
                        }),
                    }}
                }
            }
            CardFooter {
                Button(
                    variant = ButtonVariant::Link,
                    size = ButtonSize::Sm,
                    on:click = move |_| {
                        code.set(String::new());
                        status.set(Status::Typing);
                    }
                ) {"Resend code"}
            }
        }
    }
}
