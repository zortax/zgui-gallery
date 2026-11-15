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
use super::strength::{PasswordStrengthProps, score};

/// Name, email, a password with a strength meter, its confirmation and the terms.
#[component]
pub fn SignUpForm() -> impl IntoView {
    let flow = Flow::current();
    let name = RwSignal::new_local(String::new());
    let email = RwSignal::new_local(String::new());
    let password = RwSignal::new_local(String::new());
    let confirm = RwSignal::new_local(String::new());
    let terms = RwSignal::new_local(Checked::No);
    let busy = RwSignal::new_local(false);
    // Taken here, in the component's scope: a listener runs outside it and finds no timers.
    let clock = Timers::current();
    let timer = StoredValue::new_local(None::<TimeoutHandle>);

    let name_rule = Validator::new(move || {
        name.with(|text| text.trim().len() < 2)
            .then(|| "Tell us what to call you.".to_owned())
    });
    let email_rule = Validator::new(move || {
        let text = email.get();
        (!text.contains('@') || !text.contains('.'))
            .then(|| "Enter an email for the code.".to_owned())
    });
    let password_rule = Validator::new(move || {
        password
            .with(|text| score(text) < 3)
            .then(|| "Meet at least three of the four rules.".to_owned())
    });
    let confirm_rule = Validator::new(move || {
        (confirm.get() != password.get()).then(|| "The two passwords don’t match.".to_owned())
    });
    let terms_rule = Validator::new(move || {
        (terms.get() != Checked::Yes).then(|| "Accept the terms to continue.".to_owned())
    });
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
    let terms_box = NodeRef::new();
    let terms_label = NodeRef::new();

    view! {
        column(class = "auth-form auth-form--sign-up") {
            SocialButtons()
            Form(on_submit = submit, label = "Sign up") {
                box(class = "auth-form__pair") {
                    FormField(name = "name", validate = name_rule) {
                        FormItem {
                            FormLabel {"Name"}
                            FieldInput(value = name, placeholder = "Ada Lovelace")
                            FieldHint()
                        }
                    }
                    FormField(name = "email", validate = email_rule) {
                        FormItem {
                            FormLabel {"Email"}
                            FieldInput(value = email, placeholder = "name@example.com")
                            FieldHint()
                        }
                    }
                }
                FormField(name = "password", validate = password_rule) {
                    FormItem {
                        FormLabel {"Password"}
                        PasswordInput(value = password, placeholder = "Create a password")
                        PasswordStrength(password = password)
                        FieldHint()
                    }
                }
                FormField(name = "confirm", validate = confirm_rule) {
                    FormItem {
                        FormLabel {"Confirm password"}
                        PasswordInput(value = confirm, placeholder = "Type it again")
                        FieldHint()
                    }
                }
                FormField(name = "terms", validate = terms_rule) {
                    FormItem {
                        row(class = "auth-form__check") {
                            Checkbox(
                                node_ref = terms_box,
                                checked = terms,
                                labelled_by = terms_label
                            )
                            Label(node_ref = terms_label, control = terms_box) {
                                "I agree to the Terms of Service and the Privacy Policy"
                            }
                        }
                        FieldHint()
                    }
                }
                FormSubmit(disabled = busy, class = "auth-form__submit") {
                    BusyLabel(busy = busy, idle = "Create account", working = "Creating account…")
                }
            }
        }
    }
}
