use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::cart::Cart;
use super::cart_line::CartLineProps;
use super::checkout::CheckoutProps;
use super::data::Product;

/// The cart button and the sheet it opens.
#[component]
pub fn CartSheet() -> impl IntoView {
    let cart = Cart::current();

    view! {
        Sheet(open = cart.open) {
            SheetTrigger(variant = ButtonVariant::Outline, class = "shop-cart-button") {
                Lucide(icon = lucide::SHOPPING_CART)
                "Cart"
                // Always there, so the button keeps its width when the cart empties.
                Badge(
                    class = "shop-cart-button__count",
                    attr:data-empty = move || (cart.count() == 0).then(|| "true".to_owned())
                ) {{move || cart.count().to_string()}}
            }
            SheetContent(class = "shop-cart") {
                SheetHeader(class = "shop-cart__header") {
                    SheetTitle {"Your cart"}
                    SheetDescription {{move || match cart.count() {
                        0 => "Nothing here yet.".to_owned(),
                        1 => "1 item, ready when you are.".to_owned(),
                        count => format!("{count} items, ready when you are."),
                    }}}
                }
                if move || cart.count() == 0 {
                    EmptyCart()
                } else {
                    CartContents()
                }
            }
        }
    }
}

#[component]
fn CartContents() -> impl IntoView {
    let cart = Cart::current();

    view! {
        ScrollArea(class = "shop-cart__lines", label = "Items in your cart") {
            column(class = "shop-cart__list") {
                for product in move || cart.products(), key = |item: &&'static Product| item.id {
                    CartLine(product = product)
                }
            }
        }
        Checkout()
    }
}

#[component]
fn EmptyCart() -> impl IntoView {
    let cart = Cart::current();

    view! {
        Empty(class = "shop-cart__empty") {
            EmptyHeader {
                EmptyMedia(variant = EmptyMediaVariant::Icon) {
                    Lucide(icon = lucide::SHOPPING_BAG, size = IconSize::Lg)
                }
                EmptyTitle {"Your cart is empty"}
                EmptyDescription {"Add something you like and it will wait for you here."}
            }
            EmptyContent {
                Button(variant = ButtonVariant::Outline, on:click = move |_| cart.open.set(false)) {
                    "Continue shopping"
                }
            }
        }
    }
}
