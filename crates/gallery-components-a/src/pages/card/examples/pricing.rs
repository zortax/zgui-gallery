use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("pricing.css");

#[component]
pub fn CardPricing() -> impl IntoView {
    install_stylesheet("example-card-pricing", CSS);

    view! {
        row(class = "plans") {
            Card(class = "plan") {
                CardHeader {
                    CardTitle {"Hobby"}
                    CardDescription {"For side projects and experiments."}
                }
                CardContent(class = "plan__body") {
                    row(class = "plan__price") {
                        text(class = "plan__amount") {"$0"}
                        text(class = "plan__period") {"/ month"}
                    }
                    Features(items = &["1 project", "Community support", "1 GB storage"])
                }
                CardFooter {
                    Button(variant = ButtonVariant::Outline, class = "plan__cta") {"Get started"}
                }
            }
            Card(class = "plan", class = "plan--featured") {
                CardHeader {
                    CardTitle {"Pro"}
                    CardDescription {"For teams shipping to production."}
                    CardAction { Badge {"Popular"} }
                }
                CardContent(class = "plan__body") {
                    row(class = "plan__price") {
                        text(class = "plan__amount") {"$24"}
                        text(class = "plan__period") {"/ seat / month"}
                    }
                    Features(items = &[
                        "Unlimited projects",
                        "Priority support",
                        "100 GB storage",
                        "Preview deployments",
                    ])
                }
                CardFooter {
                    Button(class = "plan__cta") {
                        Lucide(icon = lucide::SPARKLES)
                        "Upgrade to Pro"
                    }
                }
            }
        }
    }
}

/// A list of ticked features.
#[component]
fn Features(items: &'static [&'static str]) -> impl IntoView {
    view! {
        column(class = "plan__features") {
            {items
                .iter()
                .map(|item| {
                    view! {
                        row(class = "plan__feature") {
                            Lucide(icon = lucide::CHECK, class = "plan__tick")
                            text {{*item}}
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
