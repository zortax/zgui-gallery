use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::cart::Cart;
use super::data::{COUPONS, Coupon, Discount, SHIPPING, Shipping, money};

/// Everything under the cart lines: a coupon, the delivery speed and what it all costs.
#[component]
pub fn Checkout() -> impl IntoView {
    view! {
        column(class = "shop-checkout") {
            CouponField()
            ShippingOptions()
            Totals()
        }
    }
}

/// A code box with an Apply button, or the applied code with a way to take it off.
#[component]
fn CouponField() -> impl IntoView {
    let cart = Cart::current();
    let toasts = use_toaster();
    let code = RwSignal::new_local(String::new());
    let invalid = RwSignal::new_local(false);

    let apply = move || {
        let typed = code.get_untracked().trim().to_ascii_uppercase();
        match COUPONS.iter().find(|coupon| coupon.code == typed) {
            Some(coupon) => {
                cart.coupon.set(Some(*coupon));
                code.set(String::new());
                invalid.set(false);
                if let Some(toasts) = toasts {
                    toasts.push(
                        Toast::new(format!("{} applied", coupon.code)).kind(ToastKind::Success),
                    );
                }
            }
            None => invalid.set(!typed.is_empty()),
        }
    };

    view! {
        // The code box and the applied code share one cell, so applying or removing a coupon
        // leaves the shipping options and the totals where they are.
        stack(
            class = "shop-coupon-slot",
            attr:data-applied = move || cart.coupon.get().is_some().then(|| "true".to_owned())
        ) {
            column(class = "shop-coupon shop-coupon--entry") {
                InputGroup(invalid = invalid) {
                    InputGroupAddon {
                        Lucide(icon = lucide::TICKET, size = IconSize::Sm)
                    }
                    InputGroupInput(
                        value = code,
                        placeholder = "Coupon code",
                        invalid = invalid,
                        a11y:label = "Coupon code",
                        on_change = UnsyncCallback::new(move |_: String| {
                            invalid.set(false);
                        })
                    )
                    InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                        InputGroupButton(
                            variant = ButtonVariant::Secondary,
                            size = InputGroupButtonSize::Sm,
                            on:click = move |_| apply()
                        ) {"Apply"}
                    }
                }
                // The hint and the error share one line.
                stack(
                    class = "shop-coupon__note",
                    attr:data-invalid = move || invalid.get().then(|| "true".to_owned()),
                    a11y:live = zgui::vocab::Live::Polite
                ) {
                    text(class = "shop-coupon__hint") {"Try WELCOME10 or FREESHIP."}
                    text(class = "shop-coupon__error") {"That code isn’t valid. Try WELCOME10."}
                }
            }
            row(class = "shop-coupon shop-coupon--applied") {
                Lucide(
                    icon = lucide::BADGE_PERCENT,
                    size = IconSize::Sm,
                    class = "shop-coupon__icon"
                )
                column(class = "shop-coupon__applied") {
                    text(class = "shop-coupon__code") {
                        {move || cart.coupon.get().map(|coupon| coupon.code).unwrap_or_default()}
                    }
                    text(class = "shop-coupon__hint") {{move || describe(cart.coupon.get())}}
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Xs,
                    on:click = move |_| cart.coupon.set(None)
                ) {"Remove"}
            }
        }
    }
}

fn describe(coupon: Option<Coupon>) -> String {
    match coupon.map(|coupon| coupon.discount) {
        Some(Discount::Percent(percent)) => format!("{percent}% off your order"),
        Some(Discount::FreeShipping) => "Free shipping on any option".to_owned(),
        None => String::new(),
    }
}

/// The delivery speeds, as a radio group bound to the cart.
#[component]
fn ShippingOptions() -> impl IntoView {
    let cart = Cart::current();

    view! {
        column(class = "shop-shipping") {
            text(class = "shop-section-label") {"Shipping"}
            RadioGroup(value = cart.shipping, label = "Shipping", class = "shop-shipping__group") {
                {SHIPPING.iter().map(|option| view! { ShippingOption(option = option) }.into_view())
                    .collect::<Vec<_>>()}
            }
        }
    }
}

#[component]
fn ShippingOption(option: &'static Shipping) -> impl IntoView {
    let cart = Cart::current();
    let radio = NodeRef::new();
    let name = NodeRef::new();
    let selected = move || cart.shipping.get() == option.id;
    let price = if option.price == 0 {
        "Free".to_owned()
    } else {
        money(option.price)
    };

    view! {
        row(
            class = "shop-shipping__option",
            attr:data-state = move || selected().then(|| "checked".to_owned()),
            on:click = move |_| cart.shipping.set(option.id.to_owned())
        ) {
            RadioGroupItem(value = option.id, node_ref = radio, labelled_by = name)
            column(class = "shop-shipping__text") {
                Label(node_ref = name, control = radio) {{option.name}}
                text(class = "shop-shipping__eta") {{option.eta}}
            }
            text(class = "shop-shipping__price") {{price}}
        }
    }
}

/// Subtotal, discount, shipping, tax and the total, and the button that pays it.
#[component]
fn Totals() -> impl IntoView {
    let cart = Cart::current();
    let toasts = use_toaster();

    let checkout = move |_: &mut EventCx<'_, events::Click>| {
        let total = money(cart.total());
        cart.clear();
        cart.open.set(false);
        if let Some(toasts) = toasts {
            toasts.push(
                Toast::new("Order placed")
                    .description(format!("{total} charged. A receipt is on its way."))
                    .kind(ToastKind::Success),
            );
        }
    };

    view! {
        column(class = "shop-totals") {
            row(class = "shop-totals__row") {
                text {"Subtotal"}
                text {{move || money(cart.subtotal())}}
            }
            // Always a row, so applying a coupon does not push the total down.
            row(
                class = "shop-totals__row shop-totals__row--saving",
                attr:data-none = move || (cart.discount() == 0).then(|| "true".to_owned())
            ) {
                text {"Discount"}
                text {{move || match cart.discount() {
                    0 => "—".to_owned(),
                    cents => money(-cents),
                }}}
            }
            row(class = "shop-totals__row") {
                text {"Shipping"}
                text {{move || match cart.shipping_cost() {
                    0 => "Free".to_owned(),
                    cents => money(cents),
                }}}
            }
            row(class = "shop-totals__row") {
                text {"Estimated tax"}
                text {{move || money(cart.tax())}}
            }
            Separator()
            row(class = "shop-totals__row shop-totals__row--total") {
                text {"Total"}
                text {{move || money(cart.total())}}
            }
            Button(size = ButtonSize::Lg, class = "shop-totals__checkout", on:click = checkout) {
                Lucide(icon = lucide::LOCK)
                text {"Checkout"}
            }
        }
    }
}
