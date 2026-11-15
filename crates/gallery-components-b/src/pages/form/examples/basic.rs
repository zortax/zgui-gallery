use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn FormBasic() -> impl IntoView {
    let email = RwSignal::new_local(String::new());
    let sent = RwSignal::new_local(false);
    // A rule is a closure returning the message to show, or None. It re-runs when `email` changes.
    let rule = Validator::new(move || {
        let value = email.get();
        if value.trim().is_empty() {
            Some("Enter your email address.".to_owned())
        } else if !value.contains('@') {
            Some("That doesn't look like an email address.".to_owned())
        } else {
            None
        }
    });

    view! {
        Form(on_submit = UnsyncCallback::new(move |()| sent.set(true))) {
            FormField(name = "email", validate = rule) {
                FormItem {
                    FormLabel {"Email"}
                    EmailInput(value = email)
                    FormDescription {"We'll send a sign-in link to this address."}
                    FormMessage()
                }
            }
            FormSubmit {"Send link"}
            if move || sent.get() {
                text {{move || format!("Link sent to {}.", email.get())}}
            } else {}
        }
    }
}

/// An Input that joins the FormField it is written inside.
#[component]
fn EmailInput(value: RwSignal<String, LocalStorage>) -> impl IntoView {
    // The field publishes the element to focus and the attributes that mark the control invalid
    // and point it at its label and message.
    let field = use_form_field();
    let attrs = field.map(FormFieldContext::attrs).unwrap_or_default();
    view! {
        Input(
            value = value,
            placeholder = "you@example.com",
            node_ref = field.map(FormFieldContext::control).unwrap_or_default(),
            {..attrs}
        )
    }
}
