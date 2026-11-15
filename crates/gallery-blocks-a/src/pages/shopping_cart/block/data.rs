#![allow(
    clippy::inconsistent_digit_grouping,
    reason = "prices are cents, grouped as 249_00"
)]
use gallery_kit::icons::lucide;

/// One product in the catalogue. Prices are in cents, so sums never round.
#[derive(Debug, PartialEq, Eq)]
pub struct Product {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub blurb: &'static str,
    pub price: i64,
    pub compare_at: Option<i64>,
    /// Average rating in tenths of a star: 47 is 4.7.
    pub rating: u8,
    pub reviews: u32,
    pub badge: Option<&'static str>,
    /// Which chart colour paints the product shot, 1 to 5.
    pub tone: u8,
    pub icon: &'static str,
}

impl Product {
    /// The rating as people read it: `4.7`.
    pub fn stars(&self) -> String {
        format!("{}.{}", self.rating / 10, self.rating % 10)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Category {
    Audio,
    Desk,
    Carry,
}

impl Category {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Audio => "audio",
            Self::Desk => "desk",
            Self::Carry => "carry",
        }
    }
}

pub const PRODUCTS: &[Product] = &[
    Product {
        id: "aria-headphones",
        name: "Aria Headphones",
        category: Category::Audio,
        blurb: "Wireless · Graphite",
        price: 249_00,
        compare_at: Some(299_00),
        rating: 48,
        reviews: 1_204,
        badge: Some("Sale"),
        tone: 1,
        icon: lucide::HEADPHONES,
    },
    Product {
        id: "keys-75",
        name: "Keys 75 Keyboard",
        category: Category::Desk,
        blurb: "Hot-swap · Linear",
        price: 169_00,
        compare_at: None,
        rating: 47,
        reviews: 386,
        badge: Some("New"),
        tone: 4,
        icon: lucide::KEYBOARD,
    },
    Product {
        id: "lumen-lamp",
        name: "Lumen Desk Lamp",
        category: Category::Desk,
        blurb: "Dimmable · Warm white",
        price: 89_00,
        compare_at: None,
        rating: 46,
        reviews: 512,
        badge: None,
        tone: 3,
        icon: lucide::LAMP_DESK,
    },
    Product {
        id: "field-tote",
        name: "Field Tote",
        category: Category::Carry,
        blurb: "Waxed canvas · 18 L",
        price: 129_00,
        compare_at: None,
        rating: 49,
        reviews: 97,
        badge: None,
        tone: 2,
        icon: lucide::SHOPPING_BAG,
    },
    Product {
        id: "pebble-speaker",
        name: "Pebble Speaker",
        category: Category::Audio,
        blurb: "Bluetooth · Waterproof",
        price: 79_00,
        compare_at: Some(99_00),
        rating: 45,
        reviews: 2_031,
        badge: Some("Sale"),
        tone: 5,
        icon: lucide::SPEAKER,
    },
    Product {
        id: "oak-stand",
        name: "Oak Laptop Stand",
        category: Category::Desk,
        blurb: "Solid oak · Foldable",
        price: 59_00,
        compare_at: None,
        rating: 47,
        reviews: 640,
        badge: None,
        tone: 3,
        icon: lucide::LAPTOP,
    },
    Product {
        id: "transit-pack",
        name: "Transit Backpack",
        category: Category::Carry,
        blurb: "Recycled nylon · 24 L",
        price: 149_00,
        compare_at: None,
        rating: 48,
        reviews: 873,
        badge: Some("Bestseller"),
        tone: 1,
        icon: lucide::BACKPACK,
    },
    Product {
        id: "studio-mic",
        name: "Studio Mic",
        category: Category::Audio,
        blurb: "USB-C · Cardioid",
        price: 119_00,
        compare_at: None,
        rating: 46,
        reviews: 254,
        badge: None,
        tone: 4,
        icon: lucide::MIC,
    },
];

pub fn product(id: &str) -> Option<&'static Product> {
    PRODUCTS.iter().find(|product| product.id == id)
}

/// A shipping option for the checkout.
#[derive(Debug, PartialEq, Eq)]
pub struct Shipping {
    pub id: &'static str,
    pub name: &'static str,
    pub eta: &'static str,
    pub price: i64,
}

pub const SHIPPING: &[Shipping] = &[
    Shipping {
        id: "standard",
        name: "Standard",
        eta: "5–7 business days",
        price: 0,
    },
    Shipping {
        id: "express",
        name: "Express",
        eta: "2–3 business days",
        price: 12_00,
    },
    Shipping {
        id: "overnight",
        name: "Overnight",
        eta: "Next business day",
        price: 29_00,
    },
];

/// What a coupon code takes off.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Discount {
    Percent(i64),
    FreeShipping,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Coupon {
    pub code: &'static str,
    pub discount: Discount,
}

pub const COUPONS: &[Coupon] = &[
    Coupon {
        code: "WELCOME10",
        discount: Discount::Percent(10),
    },
    Coupon {
        code: "FREESHIP",
        discount: Discount::FreeShipping,
    },
];

/// Sales tax, in basis points.
pub const TAX_RATE: i64 = 825;

/// `123456` becomes `$1,234.56`.
pub fn money(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.abs();
    let dollars = (cents / 100).to_string();
    let mut grouped = String::new();
    for (index, digit) in dollars.chars().enumerate() {
        if index > 0 && (dollars.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("{sign}${grouped}.{:02}", cents % 100)
}
