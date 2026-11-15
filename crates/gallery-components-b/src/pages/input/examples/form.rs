use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("form.css");

#[component]
pub fn InputProfileForm() -> impl IntoView {
    install_stylesheet("example-input-form", CSS);
    let first = RwSignal::new_local(String::from("Ada"));
    let last = RwSignal::new_local(String::from("Lovelace"));
    let email = RwSignal::new_local(String::from("ada@analytical.engine"));
    let website = RwSignal::new_local(String::new());
    let saved = RwSignal::new_local(false);

    view! {
        Card(class = "profile-form") {
            CardHeader {
                CardTitle {"Profile"}
                CardDescription {"This is how others will see you on the site."}
            }
            CardContent {
                column(class = "profile-form__fields") {
                    row(class = "profile-form__pair") {
                        LabelledInput(label = "First name", value = first)
                        LabelledInput(label = "Last name", value = last)
                    }
                    LabelledInput(label = "Email", value = email)
                    LabelledInput(label = "Website", value = website, placeholder = "https://")
                }
            }
            CardFooter {
                Button(on:click = move |_| saved.set(true)) {"Save profile"}
                Button(variant = ButtonVariant::Ghost, on:click = move |_| saved.set(false)) {
                    "Cancel"
                }
                if move || saved.get() {
                    text(class = "profile-form__saved") {
                        {move || format!("Saved {} {}", first.get(), last.get())}
                    }
                } else {}
            }
        }
    }
}

/// A label above a field, wired to each other.
#[component]
fn LabelledInput(
    #[prop(into)] label: String,
    value: RwSignal<String, zgui::reactive::LocalStorage>,
    #[prop(into, optional)] placeholder: Option<String>,
) -> impl IntoView {
    let name = NodeRef::new();
    let field = NodeRef::new();
    view! {
        column(class = "profile-form__field") {
            Label(node_ref = name, control = field) {{label}}
            Input(
                node_ref = field,
                labelled_by = name,
                value = value,
                placeholder = placeholder.unwrap_or_default()
            )
        }
    }
}
