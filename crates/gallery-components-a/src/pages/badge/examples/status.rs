use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("status.css");

#[component]
pub fn BadgeStatus() -> impl IntoView {
    install_stylesheet("example-badge-status", CSS);

    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                Badge(variant = BadgeVariant::Outline) {
                    box(class = "status-dot", attr:data-tone = "ok")
                    "Operational"
                }
                Badge(variant = BadgeVariant::Outline) {
                    box(class = "status-dot", attr:data-tone = "warn")
                    "Degraded performance"
                }
                Badge(variant = BadgeVariant::Outline) {
                    box(class = "status-dot", attr:data-tone = "down")
                    "Major outage"
                }
            }
            row(class = "doc-row") {
                Badge(variant = BadgeVariant::Secondary) {
                    Spinner(label = "Building", class = "status-spinner")
                    "Building"
                }
                Badge(variant = BadgeVariant::Secondary) {
                    Lucide(icon = lucide::CLOCK)
                    "Queued"
                }
                Badge(variant = BadgeVariant::Success) {
                    Lucide(icon = lucide::CIRCLE_CHECK)
                    "Ready"
                }
            }
        }
    }
}
