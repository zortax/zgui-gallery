use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn FormConfirm() -> impl IntoView {
    let email = RwSignal::new_local(String::from("ada@analytical.engine"));
    let repeat = RwSignal::new_local(String::new());
    let changed = RwSignal::new_local(false);

    let email_rule = Validator::new(move || {
        (!email.with(|e| e.contains('@'))).then(|| "Enter a valid address.".to_owned())
    });
    // A rule can read any signal. This one re-checks when either address changes.
    let repeat_rule = Validator::new(move || {
        (repeat.get() != email.get()).then(|| "The addresses don't match.".to_owned())
    });

    view! {
        Form(on_submit = UnsyncCallback::new(move |()| changed.set(true))) {
            FormField(name = "email", validate = email_rule) {
                FormItem {
                    FormLabel {"New email"}
                    TextInput(value = email)
                    FormMessage()
                }
            }
            FormField(name = "repeat", validate = repeat_rule) {
                FormItem {
                    FormLabel {"Confirm new email"}
                    TextInput(value = repeat)
                    FormDescription {"Type the address again to make sure it's right."}
                    FormMessage()
                }
            }
            FormSubmit {"Change email"}
            if move || changed.get() {
                text {"We sent a confirmation link to the new address."}
            } else {}
        }
    }
}

/// An Input that joins the FormField around it.
#[component]
fn TextInput(value: RwSignal<String, LocalStorage>) -> impl IntoView {
    let field = use_form_field();
    let attrs = field.map(FormFieldContext::attrs).unwrap_or_default();
    view! {
        Input(
            value = value,
            node_ref = field.map(FormFieldContext::control).unwrap_or_default(),
            {..attrs}
        )
    }
}
