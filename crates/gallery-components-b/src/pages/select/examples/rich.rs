use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("rich.css");

#[component]
pub fn SelectRich() -> impl IntoView {
    install_stylesheet("example-select-rich", CSS);

    view! {
        Select(default_value = "pro") {
            SelectTrigger(label = "Plan", class = "plan-trigger") {
                SelectValue()
            }
            SelectContent(class = "plan-list") {
                // `text` is what the trigger shows when the option holds more than a label.
                SelectItem(value = "hobby", text = "Hobby") {
                    PlanOption(icon = lucide::USER, name = "Hobby", detail = "One personal project")
                }
                SelectItem(value = "pro", text = "Pro") {
                    PlanOption(icon = lucide::ZAP, name = "Pro", detail = "Unlimited projects")
                }
                SelectItem(value = "team", text = "Team") {
                    PlanOption(icon = lucide::USERS, name = "Team", detail = "Shared workspaces")
                }
            }
        }
    }
}

/// An icon beside a name and a line of detail.
#[component]
fn PlanOption(icon: &'static str, name: &'static str, detail: &'static str) -> impl IntoView {
    view! {
        row(class = "plan-option") {
            Lucide(icon = icon)
            column(class = "plan-option__text") {
                text(class = "plan-option__name") {{name}}
                text(class = "plan-option__detail") {{detail}}
            }
        }
    }
}
