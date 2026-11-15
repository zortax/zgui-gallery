use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

#[component]
pub fn FormDemo() -> impl IntoView {
    install_stylesheet("example-form-demo", CSS);
    let name = RwSignal::new_local(String::new());
    let slug = RwSignal::new_local(String::new());
    let terms = RwSignal::new_local(Checked::No);
    let created = RwSignal::new_local(None::<String>);

    let name_rule = Validator::new(move || match name.with(|n| n.trim().chars().count()) {
        0 => Some("Give your workspace a name.".to_owned()),
        n if n > 32 => Some("Keep the name under 32 characters.".to_owned()),
        _ => None,
    });
    let slug_rule = Validator::new(move || {
        let slug = slug.get();
        if slug.len() < 3 {
            Some("Use at least 3 characters.".to_owned())
        } else if !slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            Some("Use lowercase letters, digits and dashes.".to_owned())
        } else if slug == "admin" {
            Some("That address is taken.".to_owned())
        } else {
            None
        }
    });
    let terms_rule = Validator::new(move || {
        (!terms.get().is_checked()).then(|| "Accept the terms to continue.".to_owned())
    });
    let submit = UnsyncCallback::new(move |()| created.set(Some(slug.get_untracked())));
    let created_text = move || format!("Created zgui.app/{}", created.get().unwrap_or_default());

    view! {
        Card(class = "workspace-form") {
            CardHeader {
                CardTitle {"Create a workspace"}
                CardDescription {"Workspaces hold your projects, members and billing."}
            }
            CardContent {
                Form(on_submit = submit, label = "Create a workspace") {
                    FormField(name = "name", validate = name_rule) {
                        FormItem {
                            FormLabel {"Workspace name"}
                            TextInput(value = name, placeholder = "Analytical Engines")
                            FormMessage()
                        }
                    }
                    FormField(name = "slug", validate = slug_rule) {
                        FormItem {
                            FormLabel {"Workspace URL"}
                            SlugInput(value = slug)
                            FormDescription {"Lowercase letters, digits and dashes."}
                            FormMessage()
                        }
                    }
                    FormField(name = "terms", validate = terms_rule) {
                        FormItem {
                            row(class = "workspace-form__terms") {
                                TermsCheckbox(checked = terms)
                                FormLabel {"I agree to the terms of service"}
                            }
                            FormMessage()
                        }
                    }
                    FormSubmit(class = "workspace-form__submit") {"Create workspace"}
                }
            }
            if move || created.with(Option::is_some) {
                CardFooter(class = "workspace-form__done") {
                    Lucide(icon = lucide::CIRCLE_CHECK, size = IconSize::Sm)
                    text {{created_text}}
                }
            } else {}
        }
    }
}

/// An Input that joins the FormField around it.
#[component]
fn TextInput(value: RwSignal<String, LocalStorage>, placeholder: &'static str) -> impl IntoView {
    let field = use_form_field();
    let attrs = field.map(FormFieldContext::attrs).unwrap_or_default();
    view! {
        Input(
            value = value,
            placeholder = placeholder,
            node_ref = field.map(FormFieldContext::control).unwrap_or_default(),
            {..attrs}
        )
    }
}

/// An address field with a fixed prefix. The group's frame turns red with the field's message.
#[component]
fn SlugInput(value: RwSignal<String, LocalStorage>) -> impl IntoView {
    let field = use_form_field();
    let attrs = field.map(FormFieldContext::attrs).unwrap_or_default();
    let shown = move || field.and_then(FormFieldContext::shown_error);
    let wrong = Signal::derive_local(move || shown().is_some());
    view! {
        InputGroup(invalid = wrong) {
            InputGroupAddon {
                InputGroupText {"zgui.app/"}
            }
            InputGroupInput(
                value = value,
                placeholder = "analytical-engines",
                node_ref = field.map(FormFieldContext::control).unwrap_or_default(),
                {..attrs}
            )
        }
    }
}

/// A Checkbox that joins the FormField around it.
#[component]
fn TermsCheckbox(checked: RwSignal<Checked, LocalStorage>) -> impl IntoView {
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
