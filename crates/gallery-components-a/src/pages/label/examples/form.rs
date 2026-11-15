use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("form.css");

#[component]
pub fn LabelForm() -> impl IntoView {
    install_stylesheet("example-label-form", CSS);
    let (name, name_label) = (NodeRef::new(), NodeRef::new());
    let (handle, handle_label) = (NodeRef::new(), NodeRef::new());
    let (bio, bio_label) = (NodeRef::new(), NodeRef::new());

    view! {
        box(class = "profile-form") {
            Label(node_ref = name_label, control = name, class = "profile-form__label") {"Name"}
            Input(node_ref = name, labelled_by = name_label, default_value = "Mei Tanaka")
            Label(node_ref = handle_label, control = handle, class = "profile-form__label") {
                "Username"
            }
            Input(node_ref = handle, labelled_by = handle_label, default_value = "@mei")
            Label(
                node_ref = bio_label,
                control = bio,
                class = "profile-form__label profile-form__label--top"
            ) {
                "Bio"
            }
            Textarea(
                node_ref = bio,
                labelled_by = bio_label,
                placeholder = "A sentence or two about you"
            )
            box()
            row(class = "profile-form__actions") {
                Button(variant = ButtonVariant::Outline) {"Cancel"}
                Button {"Save profile"}
            }
        }
    }
}
