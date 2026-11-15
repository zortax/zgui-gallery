use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::form::{FormFieldContext, use_form_field};

/// The line under a field that says what is wrong with it.
///
/// It plays the part of `FormMessage`: it binds the field's message handle, so the control's
/// description points here once the value goes wrong. Unlike `FormMessage`, which takes no room
/// while it is quiet, this line is always one line tall and only fades, so a message appearing
/// never pushes the fields below it down.
#[component]
pub fn FieldHint() -> impl IntoView {
    let field = use_form_field();
    let shown = move || field.and_then(FormFieldContext::shown_error);
    // The words stay while the line fades out, rather than vanishing before it.
    let last = StoredValue::new_local(String::new());
    let words = move || {
        if let Some(message) = shown() {
            last.set_value(message);
        }
        last.get_value()
    };

    view! {
        box(
            class = "auth-hint",
            node_ref = field.map(FormFieldContext::message).unwrap_or_default(),
            attr:data-shown = move || shown().map(|_| "true".to_owned()),
            a11y:role = {Role::Alert},
            a11y:live = zgui::vocab::Live::Polite,
            a11y:hidden = move || shown().is_none()
        ) {
            text {{move || words()}}
        }
    }
}
