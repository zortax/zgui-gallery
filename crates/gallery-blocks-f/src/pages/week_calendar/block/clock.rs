//! The calendar's clock, in Europe/Berlin.
//!
//! The calendar opens on a fixed moment, a Thursday morning in the week its events were written
//! for, and runs on from there: the now-line moves as the minutes pass, but every run opens on
//! the same week with the line inside the working day.

use core::time::Duration;

use zgui_ui::prelude::{Date, Weekday};

/// The day the calendar opens on.
pub const TODAY: Date = Date::clamped(2026, 10, 15);

/// What the clock says: the day, and how many minutes of it have passed.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Now {
    pub day: Date,
    pub minute: f32,
}

impl Now {
    /// The moment the calendar opens on: 10:40 on [`TODAY`].
    pub const OPENING: Now = Now {
        day: TODAY,
        minute: 10.0 * 60.0 + 40.0,
    };

    /// The time `elapsed` after the opening moment, carried into the next day past midnight.
    pub fn after(elapsed: Duration) -> Now {
        let minute = Self::OPENING.minute + elapsed.as_secs_f32() / 60.0;
        let days = (minute / 1440.0).floor();
        Now {
            day: TODAY.add_days(days as i32),
            minute: minute - days * 1440.0,
        }
    }

    /// Whether summer time is in force: from the last Sunday of March to the last Sunday of
    /// October.
    pub fn summer(self) -> bool {
        let year = self.day.year();
        (last_sunday(year, 3)..last_sunday(year, 10)).contains(&self.day)
    }

    /// The zone's abbreviation, `CEST` or `CET`.
    pub fn zone(self) -> &'static str {
        if self.summer() { "CEST" } else { "CET" }
    }

    /// The zone's offset from UTC, `GMT+2` or `GMT+1`.
    pub fn offset(self) -> &'static str {
        if self.summer() { "GMT+2" } else { "GMT+1" }
    }
}

fn last_sunday(year: i32, month: u8) -> Date {
    let last = Date::clamped(year, month, 31);
    let back = last.weekday().days_since(Weekday::Sunday);
    last.add_days(-(back as i32))
}
