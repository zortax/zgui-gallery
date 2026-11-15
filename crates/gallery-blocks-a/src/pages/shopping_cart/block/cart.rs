use zgui::prelude::*;
use zgui::reactive::LocalStorage;

use super::data::{Coupon, Discount, Product, SHIPPING, TAX_RATE, product};

/// One product in the cart and how many of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub product: &'static Product,
    pub quantity: u32,
}

/// The cart, shared through context by everything below the shop.
///
/// The lines are the only stored truth. Counts and money are derived from them, so the badge
/// on the cart button, the steppers on the cards and the checkout total cannot disagree.
#[derive(Copy, Clone)]
pub struct Cart {
    lines: RwSignal<Vec<Line>, LocalStorage>,
    pub shipping: RwSignal<String, LocalStorage>,
    pub coupon: RwSignal<Option<Coupon>, LocalStorage>,
    pub open: RwSignal<bool, LocalStorage>,
}

impl Cart {
    /// A cart with a couple of things already in it, provided to every child.
    pub fn provide() -> Self {
        let starting = ["aria-headphones", "field-tote"]
            .into_iter()
            .filter_map(product)
            .map(|product| Line {
                product,
                quantity: 1,
            })
            .collect();
        let cart = Self {
            lines: RwSignal::new_local(starting),
            shipping: RwSignal::new_local("standard".to_owned()),
            coupon: RwSignal::new_local(None),
            open: RwSignal::new_local(false),
        };
        provide_local_context(cart);
        cart
    }

    pub fn current() -> Self {
        use_local_context::<Self>().expect("a Cart is provided above this component")
    }

    /// The products in the cart, in the order they were added.
    pub fn products(self) -> Vec<&'static Product> {
        self.lines
            .with(|lines| lines.iter().map(|line| line.product).collect())
    }

    pub fn quantity(self, id: &str) -> u32 {
        self.lines.with(|lines| {
            lines
                .iter()
                .find(|line| line.product.id == id)
                .map_or(0, |line| line.quantity)
        })
    }

    pub fn add(self, product: &'static Product) {
        self.lines.update(|lines| {
            match lines.iter_mut().find(|line| line.product.id == product.id) {
                Some(line) => line.quantity += 1,
                None => lines.push(Line {
                    product,
                    quantity: 1,
                }),
            }
        });
    }

    /// Sets a quantity; zero takes the product out of the cart.
    pub fn set_quantity(self, product: &'static Product, quantity: u32) {
        self.lines.update(|lines| {
            if quantity == 0 {
                lines.retain(|line| line.product.id != product.id);
            } else if let Some(line) = lines.iter_mut().find(|line| line.product.id == product.id) {
                line.quantity = quantity;
            } else {
                lines.push(Line { product, quantity });
            }
        });
    }

    pub fn clear(self) {
        self.lines.set(Vec::new());
        self.coupon.set(None);
    }

    pub fn count(self) -> u32 {
        self.lines
            .with(|lines| lines.iter().map(|line| line.quantity).sum())
    }

    pub fn subtotal(self) -> i64 {
        self.lines.with(|lines| {
            lines
                .iter()
                .map(|line| line.product.price * i64::from(line.quantity))
                .sum()
        })
    }

    pub fn discount(self) -> i64 {
        match self.coupon.get() {
            Some(Coupon {
                discount: Discount::Percent(percent),
                ..
            }) => self.subtotal() * percent / 100,
            _ => 0,
        }
    }

    pub fn shipping_cost(self) -> i64 {
        if matches!(
            self.coupon.get(),
            Some(Coupon {
                discount: Discount::FreeShipping,
                ..
            })
        ) {
            return 0;
        }
        let chosen = self.shipping.get();
        SHIPPING
            .iter()
            .find(|option| option.id == chosen)
            .map_or(0, |option| option.price)
    }

    pub fn tax(self) -> i64 {
        (self.subtotal() - self.discount()) * TAX_RATE / 10_000
    }

    pub fn total(self) -> i64 {
        self.subtotal() - self.discount() + self.shipping_cost() + self.tax()
    }
}
