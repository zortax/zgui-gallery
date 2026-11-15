use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::cart::Cart;
use super::data::{Product, money};
use super::quantity::QuantityStepperProps;

/// One line of the cart: the product, its quantity and the line total.
///
/// The row is keyed by product, so it stays mounted while its quantity changes and reads the
/// quantity reactively from the cart.
#[component]
pub fn CartLine(product: &'static Product) -> impl IntoView {
    let cart = Cart::current();
    let toasts = use_toaster();
    let quantity = Signal::derive_local(move || cart.quantity(product.id));

    let remove = move || {
        let had = quantity.get_untracked();
        cart.set_quantity(product, 0);
        if let Some(toasts) = toasts {
            toasts.push(
                Toast::new("Removed from cart")
                    .description(product.name)
                    .action("Undo", move || cart.set_quantity(product, had)),
            );
        }
    };
    let change = UnsyncCallback::new(move |next: u32| {
        if next == 0 {
            remove();
        } else {
            cart.set_quantity(product, next);
        }
    });

    view! {
        row(class = "shop-line") {
            box(class = "shop-line__thumb", attr:data-tone = {Some(product.tone.to_string())}) {
                Lucide(icon = product.icon)
            }
            column(class = "shop-line__body") {
                row(class = "shop-line__top") {
                    column(class = "shop-line__title") {
                        text(class = "shop-line__name") {{product.name}}
                        text(class = "shop-line__blurb") {{product.blurb}}
                    }
                    text(class = "shop-line__total") {
                        {move || money(product.price * i64::from(quantity.get()))}
                    }
                }
                row(class = "shop-line__bottom") {
                    QuantityStepper(
                        value = quantity,
                        on_change = change,
                        label = format!("Quantity of {}", product.name)
                    )
                    text(class = "shop-line__each") {{format!("{} each", money(product.price))}}
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "shop-line__remove",
                        a11y:label = format!("Remove {}", product.name),
                        on:click = move |_| remove()
                    ) {
                        Lucide(icon = lucide::TRASH_2, size = IconSize::Sm)
                    }
                }
            }
        }
    }
}
