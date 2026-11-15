use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::cart::Cart;
use super::data::{Product, money};
use super::quantity::QuantityStepperProps;

/// One product: a picture, its name, rating and price, and what to do about it.
#[component]
pub fn ProductCard(product: &'static Product) -> impl IntoView {
    let cart = Cart::current();
    let toasts = use_toaster();
    let quantity = Signal::derive_local(move || cart.quantity(product.id));

    let add = move |_: &mut EventCx<'_, events::Click>| {
        cart.add(product);
        if let Some(toasts) = toasts {
            toasts.push(
                Toast::new("Added to cart")
                    .description(product.name)
                    .kind(ToastKind::Success)
                    .action("View cart", move || cart.open.set(true)),
            );
        }
    };
    let change = UnsyncCallback::new(move |next: u32| {
        cart.set_quantity(product, next);
        if next == 0
            && let Some(toasts) = toasts
        {
            toasts.push(
                Toast::new("Removed from cart")
                    .description(product.name)
                    .action("Undo", move || cart.set_quantity(product, 1)),
            );
        }
    });
    let badge = product.badge.map(|badge| {
        let variant = match badge {
            "Sale" => BadgeVariant::Destructive,
            "New" => BadgeVariant::Default,
            _ => BadgeVariant::Secondary,
        };
        view! { Badge(variant = variant, class = "shop-card__badge") {{badge}} }.into_view()
    });
    let compare = product.compare_at.map(money).unwrap_or_default();

    view! {
        Card(class = "shop-card") {
            box(class = "shop-card__media", attr:data-tone = {Some(product.tone.to_string())}) {
                {badge}
                Lucide(icon = product.icon, class = "shop-card__art")
                Toggle(
                    class = "shop-card__wish",
                    size = ToggleSize::Sm,
                    label = format!("Save {} for later", product.name)
                ) {
                    Lucide(icon = lucide::HEART, size = IconSize::Sm)
                }
            }
            column(class = "shop-card__body") {
                text(class = "shop-card__name") {{product.name}}
                text(class = "shop-card__blurb") {{product.blurb}}
                row(class = "shop-card__rating") {
                    Lucide(icon = lucide::STAR, size = IconSize::Sm, class = "shop-card__star")
                    text(class = "shop-card__score") {{product.stars()}}
                    text(class = "shop-card__reviews") {{format!("({})", product.reviews)}}
                }
            }
            row(class = "shop-card__footer") {
                // The line for the old price is there on every card, so every footer has the
                // same height.
                column(class = "shop-card__price") {
                    text(class = "shop-card__amount") {{money(product.price)}}
                    box(class = "shop-card__compare") {{compare}}
                }
                // Add and the stepper share one cell, as wide as the stepper, so the first
                // press does not resize the footer.
                stack(
                    class = "shop-card__buy",
                    attr:data-in-cart = move || (quantity.get() > 0).then(|| "true".to_owned())
                ) {
                    Button(size = ButtonSize::Sm, class = "shop-card__add", on:click = add) {
                        Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                        "Add"
                    }
                    QuantityStepper(
                        value = quantity,
                        on_change = change,
                        label = format!("Quantity of {}", product.name)
                    )
                }
            }
        }
    }
}
