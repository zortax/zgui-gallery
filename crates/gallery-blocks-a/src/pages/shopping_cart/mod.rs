//! The Shopping Cart block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::shop::ShoppingCartBlockProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Shopping Cart",
            lead = "A product grid with quantity steppers, a cart sheet with coupons and shipping, \
                and a checkout total.",
            trail = vec!["Blocks", "Commerce"],
            wide = true
        ) {
            Example(
                files = sources![
                    "block/shop.rs",
                    "block/product_card.rs",
                    "block/quantity.rs",
                    "block/cart_sheet.rs",
                    "block/cart_line.rs",
                    "block/checkout.rs",
                    "block/cart.rs",
                    "block/data.rs",
                    "block/block.css",
                ],
                center = false,
                padded = false,
                height = "720px"
            ) {
                ShoppingCartBlock()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "card") {"Card"}
                    PageLink(to = "sheet") {"Sheet"}
                    PageLink(to = "button-group") {"Button Group"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "radio-group") {"Radio Group"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "scroll-area") {"Scroll Area"}
                    PageLink(to = "empty") {"Empty"}
                    PageLink(to = "toast") {"Toast"}
                }
            }
        }
    }
}
