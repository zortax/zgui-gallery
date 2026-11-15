use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::cart::Cart;
use super::cart_sheet::CartSheetProps;
use super::data::{PRODUCTS, Product};
use super::product_card::ProductCardProps;

const CSS: &str = include_str!("block.css");

/// A storefront: a header with the cart, a category filter and the product grid.
#[component]
pub fn ShoppingCartBlock() -> impl IntoView {
    install_stylesheet("block-shopping-cart", CSS);
    Cart::provide();
    let category = RwSignal::new_local(vec!["all".to_owned()]);

    let shown = move || {
        // Nothing chosen shows everything.
        let chosen = category
            .get()
            .into_iter()
            .next()
            .unwrap_or_else(|| "all".to_owned());
        PRODUCTS
            .iter()
            .filter(|product| chosen == "all" || product.category.key() == chosen)
            .collect::<Vec<_>>()
    };

    view! {
        column(class = "shop") {
            row(class = "shop__header") {
                row(class = "shop__brand") {
                    box(class = "shop__logo") { Lucide(icon = lucide::STORE, size = IconSize::Sm) }
                    text(class = "shop__name") {"Studio Supply"}
                }
                row(class = "shop__search") {
                    InputGroup {
                        InputGroupAddon { Lucide(icon = lucide::SEARCH, size = IconSize::Sm) }
                        InputGroupInput(placeholder = "Search products", a11y:label = "Search")
                    }
                }
                CartSheet()
            }
            column(class = "shop__body") {
                row(class = "shop__intro") {
                    column(class = "shop__heading") {
                        text(class = "shop__title") {"New arrivals"}
                        text(class = "shop__lead") {
                            "Tools for a calmer desk, shipped free over $100."
                        }
                    }
                    ToggleGroup(
                        value = category,
                        variant = ToggleVariant::Outline,
                        size = ToggleSize::Sm,
                        label = "Category"
                    ) {
                        ToggleGroupItem(value = "all") {"All"}
                        ToggleGroupItem(value = "audio") {"Audio"}
                        ToggleGroupItem(value = "desk") {"Desk"}
                        ToggleGroupItem(value = "carry") {"Carry"}
                    }
                }
                box(class = "shop__grid") {
                    for product in move || shown(), key = |product: &&'static Product| product.id {
                        ProductCard(product = product)
                    }
                }
            }
        }
    }
}
