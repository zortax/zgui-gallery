use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::calendar_list::CalendarListProps;
use super::mini_month::MiniMonthProps;
use super::planner::Planner;

/// A button for a new event, the month to jump around in, the calendars, and the time zone.
#[component]
pub fn Sidebar(planner: Planner) -> impl IntoView {
    view! {
        column(class = "wcal-side") {
            Button(class = "wcal-new", on:click = move |_| planner.create_next()) {
                Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                "New event"
            }
            MiniMonth(planner = planner)
            Separator(class = "wcal-side__rule")
            CalendarList(planner = planner)
            spacer()
            row(class = "wcal-side__zone") {
                Lucide(icon = lucide::GLOBE, size = IconSize::Sm)
                text(class = "wcal-side__zone-name") {"Europe/Berlin"}
                text(class = "wcal-side__zone-offset") {{move || planner.now.get().offset()}}
            }
        }
    }
}
