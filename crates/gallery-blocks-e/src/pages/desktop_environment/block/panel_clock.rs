use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::data::{DAY, LONG_DAY};
use super::desktop::Desktop;
use super::format::time_of_day;

/// Today, for the calendar.
const TODAY: Date = Date::clamped(2026, 10, 17);

/// Today's appointments under the calendar.
const EVENTS: &[(&str, &str)] = &[
    ("15:00", "Design review: window snapping"),
    ("18:30", "Climbing with Mira"),
];

/// The day and time in the middle of the panel, which opens a calendar. The time has tabular
/// figures and a fixed `HH:MM` form, so a new minute never moves the day beside it.
#[component]
pub fn PanelClock(desktop: Desktop) -> impl IntoView {
    view! {
        Popover {
            PopoverTrigger(variant = ButtonVariant::Ghost, size = ButtonSize::Sm, class = "de-clock") {
                text(class = "de-clock__day") {{DAY}}
                text(class = "de-clock__time") {{move || time_of_day(desktop.now.get())}}
            }
            PopoverContent(placement = Placement::new(Side::Bottom, Align::Center), class = "de-cal") {
                column(class = "de-cal__head") {
                    text(class = "de-cal__weekday") {"Today"}
                    text(class = "de-cal__date") {{LONG_DAY}}
                }
                Calendar(today = TODAY, default_value = TODAY, label = "Calendar")
                column(class = "de-cal__events") {
                    text(class = "de-cal__events-title") {"Events"}
                    {day_events()}
                }
            }
        }
    }
}

/// The appointment rows. The popover's content is built afresh each time it opens, so the rows
/// are made here rather than captured.
fn day_events() -> Vec<AnyView> {
    EVENTS
        .iter()
        .map(|&(time, title)| {
            AnyView::new(view! {
                row(class = "de-cal__event") {
                    text(class = "de-cal__event-time") {{time}}
                    text(class = "de-cal__event-title") {{title}}
                }
            })
        })
        .collect()
}
