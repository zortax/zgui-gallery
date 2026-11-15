use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("timing.css");

#[component]
pub fn FormTiming() -> impl IntoView {
    install_stylesheet("example-form-timing", CSS);
    let first = RwSignal::new_local(String::new());
    let second = RwSignal::new_local(String::new());
    let needed = |value: RwSignal<String, LocalStorage>| {
        Validator::new(move || value.with(String::is_empty).then(|| "Required.".to_owned()))
    };

    view! {
        Form(class = "timing") {
            FormField(name = "first", validate = needed(first)) {
                FormItem {
                    FormLabel {"First field"}
                    TextInput(value = first)
                    FormMessage()
                }
                FieldState()
            }
            FormField(name = "second", validate = needed(second)) {
                FormItem {
                    FormLabel {"Second field"}
                    TextInput(value = second)
                    FormMessage()
                }
                FieldState()
            }
            row(class = "doc-row") {
                FormSubmit(variant = ButtonVariant::Outline) {"Submit"}
                FormState()
            }
        }
    }
}

/// What the field around it knows: its error, and whether that error is shown yet.
#[component]
fn FieldState() -> impl IntoView {
    let field = use_form_field();
    view! {
        text(class = "timing__state") {
            {move || match field {
                Some(field) => format!(
                    "error: {} · touched: {} · shown: {}",
                    field.error().map_or("none".to_owned(), |e| format!("{e:?}")),
                    field.is_touched(),
                    field.shown_error().is_some()
                ),
                None => String::new(),
            }}
        }
    }
}

/// What the form around it knows.
#[component]
fn FormState() -> impl IntoView {
    let form = FormContext::current();
    view! {
        text(class = "timing__state") {
            {move || form.map_or(String::new(), |form| {
                format!("submitted: {} · valid: {}", form.was_submitted(), form.is_valid())
            })}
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
