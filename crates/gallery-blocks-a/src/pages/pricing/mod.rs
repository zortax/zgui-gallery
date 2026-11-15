//! The Pricing block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::pricing::PricingBlockProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Pricing",
            lead = "A billing switch, three plans, a feature comparison and an FAQ.",
            trail = vec!["Blocks", "Marketing"],
            wide = true
        ) {
            Example(
                files = sources![
                    "block/pricing.rs",
                    "block/plan_card.rs",
                    "block/comparison.rs",
                    "block/faq.rs",
                    "block/data.rs",
                    "block/block.css",
                ],
                center = false,
                padded = false,
                height = "760px"
            ) {
                PricingBlock()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "card") {"Card"}
                    PageLink(to = "badge") {"Badge"}
                    PageLink(to = "table") {"Table"}
                    PageLink(to = "accordion") {"Accordion"}
                    PageLink(to = "button") {"Button"}
                }
            }
        }
    }
}
