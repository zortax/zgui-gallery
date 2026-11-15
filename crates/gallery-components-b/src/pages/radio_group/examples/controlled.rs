use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("pairs.css");

#[component]
pub fn RadioGroupControlled() -> impl IntoView {
    install_stylesheet("example-radio-group-pairs", CSS);
    let visibility = RwSignal::new_local(String::from("private"));
    let blocked = RwSignal::new_local(false);
    // The parent decides: this repository holds secrets, so it cannot be made public.
    let binding = Binding::controlled(visibility, move |next: String| {
        blocked.set(next == "public");
        if next != "public" {
            visibility.set(next);
        }
    });

    view! {
        column(class = "doc-stack") {
            RadioGroup(value = binding, label = "Repository visibility") {
                row(class = "radio-pair") {
                    RadioGroupItem(value = "private", label = "Private")
                    text {"Private — only collaborators"}
                }
                row(class = "radio-pair") {
                    RadioGroupItem(value = "internal", label = "Internal")
                    text {"Internal — everyone in the organisation"}
                }
                row(class = "radio-pair") {
                    RadioGroupItem(value = "public", label = "Public")
                    text {"Public — anyone on the internet"}
                }
            }
            row(class = "radio-state") {
                text {"visibility"}
                text(class = "radio-state__value") {{move || visibility.get()}}
                if move || blocked.get() {
                    text {"Remove the committed .env file before going public."}
                } else {}
            }
        }
    }
}
