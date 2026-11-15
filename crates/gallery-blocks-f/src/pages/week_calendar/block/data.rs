//! A product designer's week in Berlin: work, a family, friends. The week is written relative to
//! its Monday, with the usual meetings in the weeks around it; public holidays are real dates.

use zgui_ui::prelude::Date;

use super::model::{AllDay, Cal, Event};

/// A timed event: the day after Monday, start and end as `(hour, minute)`, and the rest.
struct Seed(
    i32,
    (u16, u16),
    (u16, u16),
    Cal,
    &'static str,
    &'static str,
    &'static str,
);

#[rustfmt::skip]
const WEEK: &[Seed] = &[
    // Monday
    Seed(0, (9, 0), (9, 30), Cal::Work, "Team standup", "Room 3.12 · Spree", ""),
    Seed(0, (10, 0), (11, 30), Cal::Work, "Design review: onboarding", "Room 4.01 · Havel", "Walk through the new sign-up steps with Priya and Marco. Bring the Figma link."),
    Seed(0, (10, 30), (11, 0), Cal::Personal, "Call Dr. Weber's office", "", "Reschedule the check-up."),
    Seed(0, (12, 30), (13, 30), Cal::Personal, "Lunch with Jonas", "Mogg, Auguststraße 11", ""),
    Seed(0, (14, 0), (15, 0), Cal::Work, "1:1 with Priya", "Room 3.08", "Career plan, Q4 goals."),
    Seed(0, (17, 30), (19, 0), Cal::Personal, "Bouldering", "Berta Block, Mitte", ""),
    // Tuesday
    Seed(1, (9, 0), (9, 30), Cal::Work, "Team standup", "Room 3.12 · Spree", ""),
    Seed(1, (9, 30), (11, 0), Cal::Work, "Sprint 43 planning", "Room 4.01 · Havel", ""),
    Seed(1, (13, 0), (14, 0), Cal::Work, "Interview: senior iOS engineer", "Video call", "Portfolio round. Scorecard in Greenhouse."),
    Seed(1, (13, 30), (14, 30), Cal::Work, "Vendor call: Lokalise", "Video call", ""),
    Seed(1, (16, 0), (16, 45), Cal::Family, "Parent–teacher meeting", "Grundschule am Arkonaplatz", "Room 12, Frau Albers."),
    Seed(1, (19, 0), (21, 30), Cal::Personal, "Dinner at Lea's", "Kastanienallee 42", "Bring wine."),
    // Wednesday
    Seed(2, (9, 0), (9, 30), Cal::Work, "Team standup", "Room 3.12 · Spree", ""),
    Seed(2, (11, 0), (12, 0), Cal::Work, "Roadmap sync", "Room 5.02 · Panke", ""),
    Seed(2, (10, 0), (11, 15), Cal::Work, "Accessibility audit", "Video call", "Contrast and focus order on the settings pages."),
    Seed(2, (11, 30), (12, 30), Cal::Personal, "Dentist", "Praxis Dr. Kaya, Torstraße 140", ""),
    Seed(2, (14, 0), (16, 30), Cal::Work, "Focus time", "", "No meetings. Motion specs for the timeline."),
    Seed(2, (17, 30), (18, 30), Cal::Family, "Mia's swimming lesson", "Stadtbad Mitte", ""),
    // Thursday
    Seed(3, (9, 0), (9, 30), Cal::Work, "Team standup", "Room 3.12 · Spree", ""),
    Seed(3, (10, 0), (12, 0), Cal::Work, "Workshop: design tokens", "Room 4.01 · Havel", "Naming, theming, the migration plan."),
    Seed(3, (12, 0), (13, 0), Cal::Work, "Lunch & learn: Rust UI", "Kitchen, 3rd floor", ""),
    Seed(3, (15, 0), (16, 0), Cal::Work, "Customer interview: Halden & Co.", "Video call", ""),
    Seed(3, (20, 0), (22, 30), Cal::Personal, "Concert: Hania Rani", "Philharmonie, Kammermusiksaal", "Doors 19:30."),
    // Friday
    Seed(4, (9, 0), (9, 30), Cal::Work, "Team standup", "Room 3.12 · Spree", ""),
    Seed(4, (10, 0), (10, 45), Cal::Work, "Release go/no-go", "Room 5.02 · Panke", ""),
    Seed(4, (11, 0), (12, 0), Cal::Work, "Sprint 42 retro", "Room 4.01 · Havel", ""),
    Seed(4, (13, 0), (14, 0), Cal::Personal, "Gym", "John Reed, Alexanderplatz", ""),
    Seed(4, (15, 30), (17, 30), Cal::Work, "Demo day", "Atrium", ""),
    Seed(4, (16, 0), (16, 30), Cal::Family, "Call Grandma", "", ""),
    // Saturday
    Seed(5, (9, 30), (11, 0), Cal::Family, "Farmers' market", "Kollwitzplatz", ""),
    Seed(5, (14, 0), (17, 0), Cal::Family, "Mia's birthday party", "Kinderbauernhof Pinke-Panke", "Cake pick-up at 13:15."),
    // Sunday
    Seed(6, (10, 0), (11, 30), Cal::Personal, "Long run", "Tempelhofer Feld", "14 km, easy."),
    Seed(6, (16, 0), (17, 0), Cal::Family, "Video call with Mum and Dad", "", ""),
];

/// What happens most weeks, laid into the weeks around this one so stepping back and on finds a
/// life going on.
#[rustfmt::skip]
const USUAL: &[Seed] = &[
    Seed(0, (9, 0), (9, 30), Cal::Work, "Team standup", "Room 3.12 · Spree", ""),
    Seed(0, (14, 0), (15, 0), Cal::Work, "1:1 with Priya", "Room 3.08", ""),
    Seed(0, (17, 30), (19, 0), Cal::Personal, "Bouldering", "Berta Block, Mitte", ""),
    Seed(1, (9, 0), (9, 30), Cal::Work, "Team standup", "Room 3.12 · Spree", ""),
    Seed(1, (11, 0), (12, 0), Cal::Work, "Design critique", "Room 4.01 · Havel", ""),
    Seed(2, (9, 0), (9, 30), Cal::Work, "Team standup", "Room 3.12 · Spree", ""),
    Seed(2, (17, 30), (18, 30), Cal::Family, "Mia's swimming lesson", "Stadtbad Mitte", ""),
    Seed(3, (9, 0), (9, 30), Cal::Work, "Team standup", "Room 3.12 · Spree", ""),
    Seed(3, (13, 0), (14, 0), Cal::Personal, "Gym", "John Reed, Alexanderplatz", ""),
    Seed(4, (9, 0), (9, 30), Cal::Work, "Team standup", "Room 3.12 · Spree", ""),
    Seed(4, (16, 0), (16, 30), Cal::Family, "Call Grandma", "", ""),
    Seed(5, (9, 30), (11, 0), Cal::Family, "Farmers' market", "Kollwitzplatz", ""),
    Seed(6, (10, 0), (11, 30), Cal::Personal, "Long run", "Tempelhofer Feld", ""),
];

/// An all-day event: first and last day after Monday, inclusive.
#[rustfmt::skip]
const SPANS: &[(i32, i32, Cal, &str)] = &[
    (1, 3, Cal::Work, "Berlin Design Week"),
    (2, 2, Cal::Family, "Mia: school trip"),
    (2, 2, Cal::Work, "Priya out of office"),
    (2, 2, Cal::Work, "Q4 budget due"),
    (2, 2, Cal::Personal, "Renew passport"),
    (4, 4, Cal::Personal, "Lea's birthday"),
    (5, 6, Cal::Family, "Grandma visiting"),
];

/// Public holidays in Berlin, and the two days the clocks change.
#[rustfmt::skip]
const HOLIDAYS: &[(i32, u8, u8, &str)] = &[
    (2026, 3, 29, "Clocks go forward"),
    (2026, 4, 3, "Good Friday"),
    (2026, 4, 6, "Easter Monday"),
    (2026, 5, 1, "Labour Day"),
    (2026, 5, 14, "Ascension Day"),
    (2026, 5, 25, "Whit Monday"),
    (2026, 10, 3, "Day of German Unity"),
    (2026, 10, 25, "Clocks go back"),
    (2026, 12, 24, "Christmas Eve"),
    (2026, 12, 25, "Christmas Day"),
    (2026, 12, 26, "Second Day of Christmas"),
    (2026, 12, 31, "New Year's Eve"),
    (2027, 1, 1, "New Year's Day"),
    (2027, 3, 8, "International Women's Day"),
    (2027, 3, 26, "Good Friday"),
    (2027, 3, 28, "Clocks go forward"),
    (2027, 3, 29, "Easter Monday"),
    (2027, 5, 1, "Labour Day"),
    (2027, 5, 6, "Ascension Day"),
    (2027, 5, 17, "Whit Monday"),
    (2027, 10, 3, "Day of German Unity"),
    (2027, 10, 31, "Clocks go back"),
    (2027, 12, 25, "Christmas Day"),
    (2027, 12, 26, "Second Day of Christmas"),
];

/// The timed events of the week that starts on `monday`, and the usual ones of the weeks
/// around it.
pub fn events(monday: Date) -> Vec<Event> {
    let this = WEEK.iter().map(|seed| (monday, seed));
    let around = (-3..=4).filter(|week| *week != 0).flat_map(|week| {
        USUAL
            .iter()
            .map(move |seed| (monday.add_days(7 * week), seed))
    });
    this.chain(around)
        .zip(1..)
        .map(
            |((monday, Seed(day, (sh, sm), (eh, em), cal, title, location, notes)), id)| Event {
                id,
                cal: *cal,
                title: (*title).to_owned(),
                day: monday.add_days(*day),
                start: sh * 60 + sm,
                end: eh * 60 + em,
                location: (*location).to_owned(),
                notes: (*notes).to_owned(),
            },
        )
        .collect()
}

/// The all-day events: the week's own around `monday`, and every public holiday.
pub fn all_day(monday: Date) -> Vec<AllDay> {
    let spans = SPANS
        .iter()
        .map(|(from, to, cal, title)| (*cal, *title, monday.add_days(*from), monday.add_days(*to)));
    let holidays = HOLIDAYS.iter().filter_map(|(y, m, d, title)| {
        let day = Date::new(*y, *m, *d)?;
        Some((Cal::Holidays, *title, day, day))
    });
    spans
        .chain(holidays)
        .zip(1000..)
        .map(|((cal, title, from, to), id)| AllDay {
            id,
            cal,
            title: title.to_owned(),
            from,
            to,
        })
        .collect()
}
