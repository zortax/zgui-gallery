use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("label.css");

#[component]
pub fn LabelMarks() -> impl IntoView {
    install_stylesheet("example-label", CSS);
    let (name, name_label) = (NodeRef::new(), NodeRef::new());
    let (company, company_label) = (NodeRef::new(), NodeRef::new());
    let (token, token_label) = (NodeRef::new(), NodeRef::new());

    view! {
        column(class = "label-fields") {
            column(class = "label-field") {
                // A label is a row: marks after the word sit on its line.
                Label(node_ref = name_label, control = name) {
                    "Full name"
                    text(class = "label-required", a11y:hidden = true) {"*"}
                }
                Input(node_ref = name, labelled_by = name_label, required = true)
            }
            column(class = "label-field") {
                Label(node_ref = company_label, control = company) {
                    "Company"
                    text(class = "label-optional") {"(optional)"}
                }
                Input(node_ref = company, labelled_by = company_label)
            }
            column(class = "label-field") {
                Label(node_ref = token_label, control = token) {
                    "API token"
                    Badge(variant = BadgeVariant::Secondary) {"Beta"}
                    Tooltip {
                        TooltipTrigger {
                            Lucide(icon = lucide::CIRCLE_QUESTION_MARK, label = "About API tokens")
                        }
                        TooltipContent {"Tokens act as you. Keep them out of source control."}
                    }
                }
                Input(node_ref = token, labelled_by = token_label, placeholder = "zg_live_…")
            }
        }
    }
}
