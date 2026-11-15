use zgui::prelude::*;
use zgui::{component, view};

use super::activity_item::ActivityItemProps;
use super::data::{Activity, Day};

/// A day heading and the entries under it, joined by a timeline rule.
#[component]
pub fn DayGroup(day: Day, items: Vec<Activity>) -> impl IntoView {
    let rows = items
        .into_iter()
        .map(|activity| view! { ActivityItem(activity = activity) }.into_view())
        .collect::<Vec<_>>();

    view! {
        column(class = "activity-day", a11y:role = {Role::Group}, a11y:label = day.title()) {
            text(class = "activity-day__title") {{day.title()}}
            column(class = "activity-day__items") {{rows}}
        }
    }
}
