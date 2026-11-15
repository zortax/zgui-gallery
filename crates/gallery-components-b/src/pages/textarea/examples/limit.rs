use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("limit.css");
const LIMIT: usize = 160;

#[component]
pub fn TextareaLimit() -> impl IntoView {
    install_stylesheet("example-textarea-limit", CSS);
    let name = NodeRef::new();
    let area = NodeRef::new();
    let bio = RwSignal::new_local(String::from(
        "Compiler engineer. Writes about Rust and types.",
    ));
    // The parent decides: anything past the limit is cut off before it is stored.
    let limited = Binding::controlled(bio, move |text: String| {
        bio.set(text.chars().take(LIMIT).collect());
    });
    let left = move || LIMIT - bio.with(|text| text.chars().count());

    view! {
        column(class = "textarea-limit") {
            row(class = "textarea-limit__head") {
                Label(node_ref = name, control = area) {"Bio"}
                text(
                    class = "textarea-limit__count",
                    attr:data-state = move || (left() < 20).then(|| "low".to_owned())
                ) {
                    {move || format!("{} left", left())}
                }
            }
            Textarea(node_ref = area, labelled_by = name, value = limited)
        }
    }
}
