//! What a calendar holds: calendars, timed events and all-day events.

use zgui_ui::prelude::Date;

/// What a drawn event is called until it is given a name.
pub const NEW_TITLE: &str = "New event";

/// One of the person's calendars. Each has a colour and can be hidden.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Cal {
    Work,
    Personal,
    Family,
    Holidays,
}

impl Cal {
    pub const ALL: [Cal; 4] = [Cal::Work, Cal::Personal, Cal::Family, Cal::Holidays];

    /// The key written to `data-cal`, which the style sheet colours by.
    pub fn key(self) -> &'static str {
        match self {
            Cal::Work => "work",
            Cal::Personal => "personal",
            Cal::Family => "family",
            Cal::Holidays => "holidays",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Cal::Work => "Work",
            Cal::Personal => "Personal",
            Cal::Family => "Family",
            Cal::Holidays => "Holidays in Germany",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_key(key: &str) -> Cal {
        Cal::ALL
            .into_iter()
            .find(|cal| cal.key() == key)
            .unwrap_or(Cal::Work)
    }
}

/// An event with a start and an end on one day, in minutes after midnight: it ends at 1440,
/// midnight, at the latest.
#[derive(Clone, PartialEq, Debug)]
pub struct Event {
    pub id: u32,
    pub cal: Cal,
    pub title: String,
    pub day: Date,
    /// Minutes after midnight.
    pub start: u16,
    pub end: u16,
    pub location: String,
    pub notes: String,
}

impl Event {
    pub fn length(&self) -> u16 {
        self.end - self.start
    }
}

/// An event that takes whole days, from `from` to `to` inclusive.
#[derive(Clone, PartialEq, Debug)]
pub struct AllDay {
    pub id: u32,
    pub cal: Cal,
    pub title: String,
    pub from: Date,
    pub to: Date,
}

impl AllDay {
    pub fn covers(&self, day: Date) -> bool {
        self.from <= day && day <= self.to
    }
}

/// How much time the grid shows at once.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum View {
    Day,
    Week,
    Month,
}

impl View {
    pub fn key(self) -> &'static str {
        match self {
            View::Day => "day",
            View::Week => "week",
            View::Month => "month",
        }
    }

    pub fn from_key(key: &str) -> View {
        match key {
            "day" => View::Day,
            "month" => View::Month,
            _ => View::Week,
        }
    }
}
