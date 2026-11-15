use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("controls.css");

#[component]
pub fn FormControls() -> impl IntoView {
    install_stylesheet("example-form-controls", CSS);
    let code = RwSignal::new_local(String::new());
    let bio = RwSignal::new_local(String::new());
    let adult = RwSignal::new_local(Checked::No);
    let joined = RwSignal::new_local(false);

    let code_rule = Validator::new(move || {
        (code.with(|c| c.chars().count()) != 6).then(|| "Enter all six characters.".to_owned())
    });
    let bio_rule = Validator::new(move || match bio.with(|b| b.trim().chars().count()) {
        n if n < 20 => Some(format!("Write at least 20 characters ({n} so far).")),
        _ => None,
    });
    let adult_rule = Validator::new(move || {
        (!adult.get().is_checked()).then(|| "You must be 18 or older to join.".to_owned())
    });

    view! {
        Form(on_submit = UnsyncCallback::new(move |()| joined.set(true)), class = "join") {
            FormField(name = "invite", validate = code_rule) {
                FormItem {
                    FormLabel {"Invite code"}
                    CodeInput(value = code)
                    FormMessage()
                }
            }
            FormField(name = "bio", validate = bio_rule) {
                FormItem {
                    FormLabel {"About you"}
                    BioInput(value = bio)
                    FormDescription {"Shown on your member profile."}
                    FormMessage()
                }
            }
            FormField(name = "age", validate = adult_rule) {
                FormItem {
                    row(class = "join__check") {
                        AgeCheckbox(checked = adult)
                        FormLabel {"I am 18 or older"}
                    }
                    FormMessage()
                }
            }
            FormSubmit {"Join the club"}
            if move || joined.get() {
                text {"Welcome aboard."}
            } else {}
        }
    }
}

/// An InputOtp that joins the FormField around it.
#[component]
fn CodeInput(value: RwSignal<String, LocalStorage>) -> impl IntoView {
    let field = use_form_field();
    // The field's attributes mark the boxes invalid once its message shows.
    let attrs = field.map(FormFieldContext::attrs).unwrap_or_default();
    view! {
        InputOtp(
            value = value,
            length = 6_usize,
            groups = vec![3_usize, 3],
            node_ref = field.map(FormFieldContext::control).unwrap_or_default(),
            {..attrs}
        )
    }
}

/// A Textarea that joins the FormField around it.
#[component]
fn BioInput(value: RwSignal<String, LocalStorage>) -> impl IntoView {
    let field = use_form_field();
    let attrs = field.map(FormFieldContext::attrs).unwrap_or_default();
    view! {
        Textarea(
            value = value,
            placeholder = "Rust, synthesizers and long walks.",
            node_ref = field.map(FormFieldContext::control).unwrap_or_default(),
            {..attrs}
        )
    }
}

/// A Checkbox that joins the FormField around it.
#[component]
fn AgeCheckbox(checked: RwSignal<Checked, LocalStorage>) -> impl IntoView {
    let field = use_form_field();
    let attrs = field.map(FormFieldContext::attrs).unwrap_or_default();
    view! {
        Checkbox(
            checked = checked,
            node_ref = field.map(FormFieldContext::control).unwrap_or_default(),
            {..attrs}
        )
    }
}
