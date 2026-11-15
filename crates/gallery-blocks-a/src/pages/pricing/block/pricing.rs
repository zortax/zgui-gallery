use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::comparison::ComparisonTableProps;
use super::data::{Billing, PLANS};
use super::faq::FaqProps;
use super::plan_card::PlanCardProps;

const CSS: &str = include_str!("block.css");

/// A pricing page: a billing switch, three plans, a comparison table and the FAQ.
#[component]
pub fn PricingBlock() -> impl IntoView {
    install_stylesheet("block-pricing", CSS);
    let period = RwSignal::new_local(vec!["yearly".to_owned()]);
    // The toggle group holds a list of the items that are on: here, at most one.
    let billing = Signal::derive_local(move || {
        period
            .get()
            .first()
            .map_or(Billing::Yearly, |key| Billing::from_key(key))
    });

    view! {
        // The page scrolls inside a frame of its own; the gutter is always there, so opening
        // an answer in the FAQ never changes the page's width.
        column(class = "pricing") {
            scroll(class = "pricing__scroll") {
                column(class = "pricing__page") {
                    column(class = "pricing__hero") {
                        Badge(variant = BadgeVariant::Outline, class = "pricing__eyebrow") {
                            "Pricing"
                        }
                        text(class = "pricing__title") {"Simple pricing that grows with you"}
                        text(class = "pricing__lead") {
                            "Start free, then pay for what your team needs. Every plan includes \
                             unlimited viewers and global edge hosting."
                        }
                        row(class = "pricing__billing") {
                            ToggleGroup(
                                value = period,
                                variant = ToggleVariant::Outline,
                                label = "Billing"
                            ) {
                                ToggleGroupItem(value = "monthly") {"Monthly"}
                                ToggleGroupItem(value = "yearly") {"Yearly"}
                            }
                            Badge(variant = BadgeVariant::Success) {"Save 20%"}
                        }
                    }
                    box(class = "pricing__plans") {
                        {PLANS
                            .iter()
                            .map(|plan| {
                                view! { PlanCard(plan = plan, billing = billing) }.into_view()
                            })
                            .collect::<Vec<_>>()}
                    }
                    row(class = "pricing__enterprise") {
                        box(class = "pricing__enterprise-icon") {
                            Lucide(icon = lucide::USERS, size = IconSize::Sm)
                        }
                        column(class = "pricing__enterprise-text") {
                            text(class = "pricing__enterprise-title") {"Enterprise"}
                            text(class = "pricing__enterprise-lead") {
                                "Volume pricing, a dedicated success manager and custom contracts."
                            }
                        }
                        Button(variant = ButtonVariant::Outline) {
                            text {"Talk to sales"}
                            Lucide(icon = lucide::ARROW_RIGHT, size = IconSize::Sm)
                        }
                    }
                    column(class = "pricing__section") {
                        text(class = "pricing__section-title") {"Compare plans"}
                        text(class = "pricing__section-lead") {
                            "Everything in each plan, side by side."
                        }
                        ComparisonTable()
                    }
                    row(class = "pricing__faq") {
                        column(class = "pricing__faq-intro") {
                            text(class = "pricing__section-title") {"Questions and answers"}
                            text(class = "pricing__section-lead") {
                                "Can’t find what you need? Write to billing@acme.dev and a \
                                 person will answer within a working day."
                            }
                        }
                        Faq()
                    }
                }
            }
        }
    }
}
