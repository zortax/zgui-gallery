use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn TabsKeepMounted() -> impl IntoView {
    install_stylesheet(
        "example-tabs-keep-mounted",
        include_str!("keep_mounted.css"),
    );
    let draft = RwSignal::new_local(String::from("Thanks for the quick turnaround!"));

    view! {
        Tabs(default_value = "write", label = "Comment", class = "tabs-keep") {
            TabsList {
                TabsTrigger(value = "write") {"Write"}
                TabsTrigger(value = "preview") {"Preview"}
            }
            // keep_mounted keeps the editor (and its caret and undo history) alive while the
            // preview is showing. Without it a panel is built each time it is shown.
            TabsContent(value = "write", keep_mounted = true) {
                column(class = "tabs-keep__panel") {
                    Textarea(value = draft, label = "Comment", placeholder = "Leave a comment")
                }
            }
            TabsContent(value = "preview") {
                column(class = "tabs-keep__panel") {
                    text(class = "tabs-keep__preview") {{move || draft.get()}}
                }
            }
        }
    }
}
