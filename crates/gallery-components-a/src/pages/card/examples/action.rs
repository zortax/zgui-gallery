use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("action.css");

const SALES: [(&str, &str, &str, &str); 4] = [
    (
        "Olivia Martin",
        "olivia.martin@email.com",
        "OM",
        "+$1,999.00",
    ),
    ("Jackson Lee", "jackson.lee@email.com", "JL", "+$39.00"),
    (
        "Isabella Nguyen",
        "isabella.nguyen@email.com",
        "IN",
        "+$299.00",
    ),
    ("William Kim", "will@email.com", "WK", "+$99.00"),
];

#[component]
pub fn CardWithAction() -> impl IntoView {
    install_stylesheet("example-card-action", CSS);

    view! {
        Card(class = "sales-card") {
            CardHeader {
                CardTitle {"Recent sales"}
                CardDescription {"You made 265 sales this month."}
                CardAction {
                    Button(variant = ButtonVariant::Ghost, size = ButtonSize::Sm) {
                        text {"View all"}
                        Lucide(icon = lucide::ARROW_RIGHT)
                    }
                }
            }
            CardContent {
                column(class = "sales") {
                    {SALES
                        .iter()
                        .map(|(name, email, initials, amount)| {
                            view! {
                                row(class = "sale") {
                                    Avatar(label = *name) {{*initials}}
                                    column(class = "sale__who") {
                                        text(class = "sale__name") {{*name}}
                                        text(class = "sale__email") {{*email}}
                                    }
                                    text(class = "sale__amount") {{*amount}}
                                }
                            }
                            .into_view()
                        })
                        .collect::<Vec<_>>()}
                }
            }
        }
    }
}
