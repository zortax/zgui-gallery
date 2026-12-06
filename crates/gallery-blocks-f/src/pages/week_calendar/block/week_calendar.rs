use core::time::Duration;
use zgui::time::Instant;

use zgui::prelude::*;
use zgui::view::time::IntervalHandle;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::clock::Now;
use super::event_editor::EventEditorProps;
use super::header::HeaderProps;
use super::month_view::MonthViewProps;
use super::planner::Planner;
use super::sidebar::SidebarProps;
use super::week_view::WeekViewProps;

/// A calendar: the month and the calendars on the left, and the week, a day or the month on the
/// right, with events to draw, move, stretch and edit.
#[component]
pub fn WeekCalendar() -> impl IntoView {
    install_stylesheet("block-week-calendar", include_str!("block.css"));
    // Weeks start on Monday here, in the mini month as in the grid.
    Locale::provide(Locale {
        first_day: Weekday::Monday,
        ..Locale::english()
    });
    let planner = Planner::new(Now::OPENING);

    // The now-line moves with the clock, which runs on from the opening moment. Reading it a few
    // times a minute is periodic behaviour, not animation, so a timer is right for it. Dropping
    // the handle stops it.
    let opened = Instant::now();
    let clock = StoredValue::new_local(None::<IntervalHandle>);
    clock.set_value(Some(set_interval(Duration::from_secs(15), move || {
        planner.now.set(Now::after(opened.elapsed()));
    })));

    view! {
        row(class = "wcal") {
            Sidebar(planner = planner)
            column(class = "wcal-main") {
                Header(planner = planner)
                // The week (or day) grid and the month share one pane and cross-fade, so
                // switching views never moves the header or the sidebar.
                stack(class = "wcal-panes") {
                    WeekView(planner = planner)
                    MonthView(planner = planner)
                }
            }
        }
        EventEditor(planner = planner)
    }
}
