use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("progress.css");

#[component]
pub fn ProgressIndeterminate() -> impl IntoView {
    install_stylesheet("example-progress", CSS);

    view! {
        column(class = "progress-stack") {
            column(class = "progress-field") {
                row(class = "progress-field__head") {
                    text {"Connecting to the build server…"}
                }
                // No value: the bar slides instead of filling, and reports no number.
                Progress(label = "Connecting to the build server")
            }
        }
    }
}
