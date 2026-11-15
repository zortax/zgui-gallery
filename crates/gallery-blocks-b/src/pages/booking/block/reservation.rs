use zgui::prelude::*;
use zgui_ui::prelude::{Date, DateRange};

use super::data::{self, CITY_TAX, CLEANING, Room, SERVICE_PERCENT};

/// What the guest has chosen so far. Every field is a signal handle, so the struct is `Copy`
/// and every part of the form reads and writes the same state.
#[derive(Copy, Clone)]
pub struct Reservation {
    pub stay: RwSignal<Option<DateRange>, LocalStorage>,
    /// The arrival slot, as the toggle group holds it: empty or one value.
    pub arrival: RwSignal<Vec<String>, LocalStorage>,
    pub adults: RwSignal<u32, LocalStorage>,
    pub children: RwSignal<u32, LocalStorage>,
    pub room: RwSignal<String, LocalStorage>,
}

/// The price of a stay, in whole euros.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub struct Quote {
    pub nightly: u32,
    pub nights: u32,
    pub rooms: u32,
    pub cleaning: u32,
    pub service: u32,
    pub tax: u32,
    pub total: u32,
}

impl Reservation {
    pub fn new() -> Self {
        let from = Date::clamped(2026, 10, 22);
        Self {
            stay: RwSignal::new_local(Some(DateRange {
                from,
                to: Some(from.add_days(4)),
            })),
            arrival: RwSignal::new_local(vec!["15:00".to_owned()]),
            adults: RwSignal::new_local(2),
            children: RwSignal::new_local(0),
            room: RwSignal::new_local("deluxe".to_owned()),
        }
    }

    pub fn room(self) -> Room {
        self.room.with(|id| data::room(id))
    }

    /// The first and last day, once both ends of the stay are chosen.
    pub fn dates(self) -> Option<(Date, Date)> {
        self.stay.get().and_then(|stay| Some((stay.from, stay.to?)))
    }

    pub fn nights(self) -> u32 {
        self.dates().map_or(0, |(from, to)| {
            (to.to_days() - from.to_days()).max(0) as u32
        })
    }

    pub fn guests(self) -> u32 {
        self.adults.get() + self.children.get()
    }

    pub fn quote(self) -> Quote {
        let nightly = self.room().nightly;
        let nights = self.nights();
        let rooms = nightly * nights;
        let cleaning = if nights > 0 { CLEANING } else { 0 };
        let service = (rooms * SERVICE_PERCENT).div_ceil(100);
        let tax = CITY_TAX * self.adults.get() * nights.min(7);
        Quote {
            nightly,
            nights,
            rooms,
            cleaning,
            service,
            tax,
            total: rooms + cleaning + service + tax,
        }
    }

    /// What still stands between the guest and the reserve button.
    pub fn problem(self) -> Option<&'static str> {
        if self.nights() == 0 {
            Some("Choose the day you leave.")
        } else if self.arrival.with(Vec::is_empty) {
            Some("Choose when you will arrive.")
        } else if self.guests() > self.room().sleeps {
            Some("That room is too small for everyone.")
        } else {
            None
        }
    }
}
