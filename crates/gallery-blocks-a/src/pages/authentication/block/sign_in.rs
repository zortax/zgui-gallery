use core::time::Duration;

use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::view::time::TimeoutHandle;
use zgui::{component, view};
use zgui_ui::form::Validator;
use zgui_ui::prelude::*;

use super::auth::Flow;
use super::busy_label::BusyLabelProps;
use super::field_hint::FieldHintProps;
use super::field_input::FieldInputProps;
use super::password::PasswordInputProps;
use super::social::SocialButtonsProps;

/// Email and password, checked as the reader leaves each field and again on submit.
#[component]
pub fn SignInForm() -> impl IntoView {
    let flow = Flow::current();
    let email = RwSignal::new_local(String::new());
    let password = RwSignal::new_local(String::new());
    let remember = RwSignal::new_local(Checked::Yes);
    let busy = RwSignal::new_local(false);
    // Taken here, in the component's scope: a listener runs outside it and finds no timers.
    let clock = Timers::current();
    let timer = StoredValue::new_local(None::<TimeoutHandle>);

    let email_rule = Validator::new(move || {
        let text = email.get();
        if text.trim().is_empty() {
            Some("Enter your email address.".to_owned())
        } else if !text.contains('@') || !text.contains('.') {
            Some("That doesn’t look like an email address.".to_owned())
        } else {
            None
        }
    });
    let password_rule = Validator::new(move || {
        password
            .with(String::is_empty)
            .then(|| "Enter your password.".to_owned())
    });
    // A real application sends the credentials here; the block waits a moment instead.
    let submit = UnsyncCallback::new(move |()| {
        busy.set(true);
        let handle = clock.as_ref().map(|clock| {
            clock.set_timeout(Duration::from_millis(900), move || {
                busy.set(false);
                flow.verify(email.get_untracked());
            })
        });
        timer.set_value(handle);
    });
    let remember_box = NodeRef::new();
    let remember_label = NodeRef::new();

    view! {
        column(class = "auth-form auth-form--sign-in") {
            SocialButtons()
            Form(on_submit = submit, label = "Sign in") {
                FormField(name = "email", validate = email_rule) {
                    FormItem {
                        FormLabel {"Email"}
                        FieldInput(value = email, placeholder = "name@example.com")
                        FieldHint()
                    }
                }
                FormField(name = "password", validate = password_rule) {
                    FormItem {
                        row(class = "auth-form__label-row") {
                            FormLabel {"Password"}
                            Button(
                                variant = ButtonVariant::Link,
                                size = ButtonSize::Xs,
                                class = "auth-form__forgot"
                            ) {
                                "Forgot password?"
                            }
                        }
                        PasswordInput(value = password)
                        FieldHint()
                    }
                }
                row(class = "auth-form__check") {
                    Checkbox(
                        node_ref = remember_box,
                        checked = remember,
                        labelled_by = remember_label
                    )
                    Label(node_ref = remember_label, control = remember_box) {
                        "Keep me signed in for 30 days"
                    }
                }
                FormSubmit(disabled = busy, class = "auth-form__submit") {
                    BusyLabel(busy = busy, idle = "Sign in", working = "Signing in…")
                }
            }
        }
    }
}
