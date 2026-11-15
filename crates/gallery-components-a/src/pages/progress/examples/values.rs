use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("progress.css");

const TASKS: [(&str, f64); 4] = [
    ("Indexing files", 12.0),
    ("Generating thumbnails", 45.0),
    ("Compressing assets", 78.0),
    ("Verifying checksums", 100.0),
];

#[component]
pub fn ProgressValues() -> impl IntoView {
    install_stylesheet("example-progress", CSS);

    view! {
        column(class = "progress-stack") {
            {TASKS
                .iter()
                .map(|(task, value)| {
                    view! {
                        column(class = "progress-field") {
                            row(class = "progress-field__head") {
                                text {{*task}}
                                text(class = "progress-field__value") {{format!("{value}%")}}
                            }
                            Progress(value = Some(*value), label = *task)
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
