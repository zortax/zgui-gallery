use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::client::Client;
use super::data::{CATEGORIES, TRACKERS};
use super::filter_item::FilterItemProps;
use super::ordering::Status;
use super::transfer::Transfer;

/// The filters: by status, by category and by tracker. One of each is chosen, and the list
/// shows what matches all three. Every count is live.
#[component]
pub fn FilterPane(client: Client) -> impl IntoView {
    let statuses = Status::ALL
        .into_iter()
        .map(|status| {
            view! {
                FilterItem(
                    icon = status.icon(),
                    label = status.label(),
                    tone = status.key(),
                    count = count(client, move |t| status.matches(t)),
                    selected = Signal::derive_local(move || client.status.get() == status),
                    on_select = UnsyncCallback::new(move |()| client.show_status(status))
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    // "All" is the choice of none.
    let categories = std::iter::once((lucide::FOLDERS, "All", None))
        .chain(
            CATEGORIES
                .iter()
                .map(|&(kind, name)| (kind.icon(), name, Some(kind))),
        )
        .map(|(icon, label, kind)| {
            view! {
                FilterItem(
                    icon = icon,
                    label = label,
                    count = count(client, move |t| kind.is_none_or(|k| t.spec.kind == k)),
                    selected = Signal::derive_local(move || client.category.get() == kind),
                    on_select = UnsyncCallback::new(move |()| client.show_category(kind))
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let trackers = std::iter::once((lucide::GLOBE, "All", None))
        .chain(TRACKERS.iter().enumerate().map(|(i, &name)| {
            let icon = if name == "Trackerless" {
                lucide::NETWORK
            } else {
                lucide::RADIO_TOWER
            };
            (icon, name, Some(i))
        }))
        .map(|(icon, label, tracker)| {
            view! {
                FilterItem(
                    icon = icon,
                    label = label,
                    count = count(client, move |t| tracker.is_none_or(|i| t.spec.tracker == Some(i))),
                    selected = Signal::derive_local(move || client.tracker.get() == tracker),
                    on_select = UnsyncCallback::new(move |()| client.show_tracker(tracker))
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "xfer-side", a11y:role = {Role::Navigation}, a11y:label = "Filters") {
            text(class = "xfer-side__heading") {"Status"}
            column(class = "xfer-side__group", a11y:role = {Role::ListBox}, a11y:label = "Status") {
                {statuses}
            }
            text(class = "xfer-side__heading") {"Categories"}
            column(class = "xfer-side__group", a11y:role = {Role::ListBox}, a11y:label = "Categories") {
                {categories}
            }
            text(class = "xfer-side__heading") {"Trackers"}
            column(class = "xfer-side__group", a11y:role = {Role::ListBox}, a11y:label = "Trackers") {
                {trackers}
            }
        }
    }
}

/// How many listed transfers pass a test, live.
fn count(
    client: Client,
    test: impl Fn(&Transfer) -> bool + 'static,
) -> Signal<usize, LocalStorage> {
    Signal::derive_local(move || {
        client
            .swarm
            .with(|s| s.listed().filter(|t| test(t)).count())
    })
}
