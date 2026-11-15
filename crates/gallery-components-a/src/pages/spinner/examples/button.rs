use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("spinner.css");

#[component]
pub fn SpinnerInButton() -> impl IntoView {
    install_stylesheet("example-spinner", CSS);

    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Button(size = ButtonSize::Sm, disabled = true) {
                    Spinner(label = "Loading")
                    "Loading…"
                }
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm, disabled = true) {
                    Spinner(label = "Please wait")
                    "Please wait"
                }
                Button(variant = ButtonVariant::Secondary, size = ButtonSize::Sm, disabled = true) {
                    Spinner(label = "Processing")
                    "Processing"
                }
            }
            row(class = "doc-row") {
                Badge {
                    Spinner(label = "Syncing", class = "spin-sm")
                    "Syncing"
                }
                Badge(variant = BadgeVariant::Secondary) {
                    Spinner(label = "Updating", class = "spin-sm")
                    "Updating"
                }
                Badge(variant = BadgeVariant::Outline) {
                    Spinner(label = "Processing", class = "spin-sm")
                    "Processing"
                }
            }
        }
    }
}
