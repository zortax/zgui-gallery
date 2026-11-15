//! The Notifications & Activity block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::activity::ActivityProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/activity.rs",
    "block/inbox.rs",
    "block/tab_label.rs",
    "block/filter_menu.rs",
    "block/activity_feed.rs",
    "block/day_group.rs",
    "block/activity_item.rs",
    "block/activity_extra.rs",
    "block/invite_answer.rs",
    "block/feed_empty.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Notifications & Activity",
            lead = "A notification centre with tabs, a filter menu, entries grouped by day, \
                inline actions and empty states.",
            trail = vec!["Blocks", "Application"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "720px") {
                Activity()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "empty") {"Empty"}
                    PageLink(to = "avatar") {"Avatar"}
                    PageLink(to = "badge") {"Badge"}
                    PageLink(to = "scroll-area") {"Scroll Area"}
                }
                Prose(text = "The filter menu uses `MenuCheckboxItem`s with `close_on_select = \
                    false`, so several kinds can be toggled before it closes.")
            }
        }
    }
}
