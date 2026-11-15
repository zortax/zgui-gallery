use core::time::Duration;

use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("saving.css");

#[component]
pub fn FormSaving() -> impl IntoView {
    install_stylesheet("example-form-saving", CSS);
    let title = RwSignal::new_local(String::from("Quarterly report"));
    let saving = RwSignal::new_local(false);
    let saved_as = RwSignal::new_local(None::<String>);
    let timer = StoredValue::new_local(None::<zgui::view::time::TimeoutHandle>);
    // The window's clock, taken once while the component is built.
    let clock = Timers::current();

    let rule = Validator::new(move || {
        title
            .with(|t| t.trim().is_empty())
            .then(|| "A document needs a title.".to_owned())
    });
    let submit = UnsyncCallback::new(move |()| {
        saving.set(true);
        // A real application saves here; this example only waits.
        let done = clock.as_ref().map(|clock| {
            clock.set_timeout(Duration::from_millis(1200), move || {
                saving.set(false);
                saved_as.set(Some(title.get_untracked()));
            })
        });
        timer.set_value(done);
    });

    view! {
        Form(on_submit = submit, class = "saving") {
            FormField(name = "title", validate = rule) {
                FormItem {
                    FormLabel {"Document title"}
                    TitleInput(value = title)
                    FormMessage()
                }
            }
            row(class = "saving__actions") {
                // disabled is for a submit already under way, never for "the form is invalid":
                // pressing Save on a bad form is how the messages get shown.
                FormSubmit(disabled = saving) {
                    if move || saving.get() {
                        Spinner(label = "Saving")
                        "Saving…"
                    } else {
                        "Save"
                    }
                }
                ResetButton(title = title, saved_as = saved_as)
                text(class = "saving__note") {
                    {move || saved_as.get().map(|t| format!("Saved \u{201c}{t}\u{201d}"))}
                }
            }
        }
    }
}

/// Clears the values and puts the form back to never having been submitted.
#[component]
fn ResetButton(
    title: RwSignal<String, LocalStorage>,
    saved_as: RwSignal<Option<String>, LocalStorage>,
) -> impl IntoView {
    let form = FormContext::current();
    view! {
        Button(
            variant = ButtonVariant::Ghost,
            on:click = move |_| {
                title.set(String::new());
                saved_as.set(None);
                if let Some(form) = form {
                    form.reset();
                }
            }
        ) {"Reset"}
    }
}

/// An Input that joins the FormField around it.
#[component]
fn TitleInput(value: RwSignal<String, LocalStorage>) -> impl IntoView {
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
