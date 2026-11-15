use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("states.css");
const NOTES: &str = "Ship the date picker on Friday.\nReview open issues.";

#[component]
pub fn TextareaUncontrolled() -> impl IntoView {
    install_stylesheet("example-textarea-states", CSS);
    let lines = RwSignal::new_local(NOTES.lines().count());
    let words = RwSignal::new_local(NOTES.split_whitespace().count());

    view! {
        column(class = "textarea-field") {
            // The area owns its text; on_change reports each edit so the parent can count.
            Textarea(
                label = "Meeting notes",
                default_value = NOTES,
                on_change = UnsyncCallback::new(move |text: String| {
                    lines.set(text.lines().count());
                    words.set(text.split_whitespace().count());
                })
            )
            text(class = "textarea-note") {
                {move || format!("{} lines · {} words", lines.get(), words.get())}
            }
        }
    }
}
