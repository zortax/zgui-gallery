use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("separator.css");

#[component]
pub fn SeparatorDemo() -> impl IntoView {
    install_stylesheet("example-separator", CSS);

    view! {
        column(class = "sep-demo") {
            column(class = "sep-demo__intro") {
                text(class = "sep-demo__title") {"zgui-ui"}
                text(class = "sep-muted") {"An open-source component library for native Rust apps."}
            }
            Separator()
            row(class = "sep-demo__links") {
                text {"Blog"}
                Separator(orientation = SeparatorOrientation::Vertical)
                text {"Docs"}
                Separator(orientation = SeparatorOrientation::Vertical)
                text {"Source"}
            }
        }
    }
}
