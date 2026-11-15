use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Billing, Plan};

/// One plan: its name and pitch, the price for the chosen billing, a button and what it
/// includes. The recommended plan is raised and outlined.
#[component]
pub fn PlanCard(
    plan: &'static Plan,
    #[prop(into)] billing: Signal<Billing, LocalStorage>,
) -> impl IntoView {
    let price = move || plan.price(billing.get());
    let note = move || match (billing.get(), plan.monthly) {
        (_, 0) => "Free forever".to_owned(),
        (Billing::Monthly, _) => "Billed monthly".to_owned(),
        (Billing::Yearly, _) => format!("${} billed yearly", plan.yearly * 12),
    };
    let variant = if plan.featured {
        ButtonVariant::Default
    } else {
        ButtonVariant::Outline
    };
    let ribbon = plan.featured.then(|| {
        view! {
            Badge(class = "pricing-plan__ribbon") {
                Lucide(icon = lucide::SPARKLES, size = IconSize::Sm)
                text {"Most popular"}
            }
        }
        .into_view()
    });

    view! {
        Card(
            class = "pricing-plan",
            attr:data-featured = {plan.featured.then(|| "true".to_owned())}
        ) {
            {ribbon}
            CardHeader {
                row(class = "pricing-plan__name") {
                    box(class = "pricing-plan__icon") {
                        Lucide(icon = plan.icon, size = IconSize::Sm)
                    }
                    CardTitle {{plan.name}}
                }
                CardDescription {{plan.pitch}}
            }
            CardContent(class = "pricing-plan__body") {
                column(class = "pricing-plan__price") {
                    row(class = "pricing-plan__amount") {
                        text(class = "pricing-plan__dollars") {{move || format!("${}", price())}}
                        text(class = "pricing-plan__per") {"/ month"}
                    }
                    text(class = "pricing-plan__note") {{note}}
                }
                Button(variant = variant, class = "pricing-plan__cta") {{plan.cta}}
                Separator()
                column(class = "pricing-plan__features") {
                    {plan
                        .features
                        .iter()
                        .map(|feature| {
                            view! {
                                row(class = "pricing-plan__feature") {
                                    Lucide(icon = lucide::CHECK, size = IconSize::Sm)
                                    text {{*feature}}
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
