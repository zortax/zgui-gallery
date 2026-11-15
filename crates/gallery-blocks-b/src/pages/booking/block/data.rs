use gallery_kit::icons::lucide;
use zgui_ui::prelude::Date;

/// The day the calendar treats as today.
pub const TODAY: Date = Date::clamped(2026, 10, 15);

/// A room the guest can choose.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Room {
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    /// Per night, in whole euros.
    pub nightly: u32,
    pub sleeps: u32,
    pub size: &'static str,
    pub perks: [(&'static str, &'static str); 2],
}

pub const ROOMS: [Room; 3] = [
    Room {
        id: "standard",
        name: "Standard Queen",
        blurb: "A quiet room over the courtyard.",
        nightly: 148,
        sleeps: 2,
        size: "18 m²",
        perks: [
            (lucide::WIFI, "Fast Wi-Fi"),
            (lucide::COFFEE, "Espresso bar"),
        ],
    },
    Room {
        id: "deluxe",
        name: "Deluxe King",
        blurb: "A balcony over the river and a rain shower.",
        nightly: 196,
        sleeps: 3,
        size: "26 m²",
        perks: [
            (lucide::SUNRISE, "River view"),
            (lucide::BATH, "Rain shower"),
        ],
    },
    Room {
        id: "suite",
        name: "Garden Suite",
        blurb: "A living room and a private terrace.",
        nightly: 284,
        sleeps: 4,
        size: "42 m²",
        perks: [
            (lucide::TREES, "Private terrace"),
            (lucide::SOFA, "Living room"),
        ],
    },
];

pub fn room(id: &str) -> Room {
    ROOMS
        .iter()
        .copied()
        .find(|r| r.id == id)
        .unwrap_or(ROOMS[0])
}

/// Arrival times, and whether each can still be booked.
pub const SLOTS: [(&str, bool); 6] = [
    ("13:00", false),
    ("14:00", true),
    ("15:00", true),
    ("16:00", true),
    ("18:00", true),
    ("20:00", true),
];

/// Nights already taken, which the calendar will not offer.
pub fn booked(date: Date) -> bool {
    let (y, m, d) = (date.year(), date.month(), date.day());
    y == 2026 && ((m == 10 && (29..=31).contains(&d)) || (m == 11 && (13..=15).contains(&d)))
}

pub const CLEANING: u32 = 35;
/// The city's tourist tax, per guest over 13 and per night, capped at seven nights.
pub const CITY_TAX: u32 = 2;
/// The service fee, in percent of the room total.
pub const SERVICE_PERCENT: u32 = 8;

/// `1234` becomes `€1,234`.
pub fn euros(amount: u32) -> String {
    let digits = amount.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    format!("€{out}")
}
