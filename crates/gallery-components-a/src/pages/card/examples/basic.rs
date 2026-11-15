use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("basic.css");

#[component]
pub fn CardBasic() -> impl IntoView {
    install_stylesheet("example-card-basic", CSS);

    view! {
        Card(class = "basic-card") {
            CardHeader {
                CardTitle {"Weekly sync"}
                CardDescription {"Thursday, 14:00 – 14:30 · Room 3B"}
            }
            CardContent {
                text(class = "basic-card__body") {
                    "Review the release checklist, agree on the cut-off for the 2.4 branch and \
                     pick an owner for the migration guide."
                }
            }
            CardFooter {
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Decline"}
                Button(size = ButtonSize::Sm) {"Accept"}
            }
        }
    }
}
