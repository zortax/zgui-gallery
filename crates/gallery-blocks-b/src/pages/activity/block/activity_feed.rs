use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Activity, Day};
use super::day_group::DayGroupProps;
use super::feed_empty::FeedEmptyProps;
use super::inbox::{Inbox, Tab};

/// A group is rebuilt only when which entries it holds changes.
fn key((day, items): &(Day, Vec<Activity>)) -> (Day, Vec<u32>) {
    (*day, items.iter().map(|a| a.id).collect())
}

/// One tab's entries under their day headings, or an empty state.
#[component]
pub fn ActivityFeed(inbox: Inbox, tab: Tab) -> impl IntoView {
    let groups = move || inbox.by_day(tab);

    view! {
        ScrollArea(class = "activity-feed", label = "Notifications") {
            column(class = "activity-feed__groups") {
                for group in move || groups(), key = key {
                    DayGroup(day = group.0, items = group.1)
                }
                if move || groups().is_empty() {
                    FeedEmpty(inbox = inbox, tab = tab)
                } else {}
            }
        }
    }
}
