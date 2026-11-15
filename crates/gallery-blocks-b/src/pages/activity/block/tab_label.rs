use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::inbox::{Inbox, Tab};

/// A tab's name and how many of its entries are unread. The count keeps its place when there
/// are none and only fades, so the tabs after it never move.
#[component]
pub fn TabLabel(inbox: Inbox, tab: Tab, title: &'static str) -> impl IntoView {
    let unread = move || inbox.unread(tab);

    view! {
        text {{title}}
        Badge(
            variant = BadgeVariant::Secondary,
            class = "activity__count",
            attr:data-none = move || (unread() == 0).then(|| "true".to_owned())
        ) {
            {move || unread().to_string()}
        }
    }
}
