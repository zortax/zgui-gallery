use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::activity_feed::ActivityFeedProps;
use super::data;
use super::filter_menu::FilterMenuProps;
use super::inbox::{Inbox, Tab};
use super::tab_label::TabLabelProps;

/// A notification centre: tabs, filters, entries grouped by day and an empty state.
#[component]
pub fn Activity() -> impl IntoView {
    install_stylesheet("block-activity", include_str!("block.css"));
    let inbox = Inbox::new(data::activities());
    let nothing_unread = Signal::derive_local(move || inbox.unread(Tab::All) == 0);

    view! {
        column(class = "activity") {
            row(class = "activity__header") {
                column(class = "activity__titles") {
                    text(class = "activity__title") {"Notifications"}
                    text(class = "activity__subtitle") {
                        {move || match inbox.unread(Tab::All) {
                            0 => "You're all caught up.".to_owned(),
                            1 => "1 unread notification".to_owned(),
                            n => format!("{n} unread notifications"),
                        }}
                    }
                }
                spacer()
                FilterMenu(inbox = inbox)
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    disabled = nothing_unread,
                    class = "activity__read-all",
                    on:click = move |_| inbox.mark_all_read()
                ) {
                    Lucide(icon = lucide::CHECK_CHECK)
                    "Mark all as read"
                }
            }
            Tabs(default_value = "all", label = "Notifications", class = "activity__tabs") {
                TabsList(variant = TabsListVariant::Line, class = "activity__tab-list") {
                    TabsTrigger(value = Tab::All.key()) {
                        TabLabel(inbox = inbox, tab = Tab::All, title = "All")
                    }
                    TabsTrigger(value = Tab::Mentions.key()) {
                        TabLabel(inbox = inbox, tab = Tab::Mentions, title = "Mentions")
                    }
                    TabsTrigger(value = Tab::Following.key()) {
                        TabLabel(inbox = inbox, tab = Tab::Following, title = "Following")
                    }
                }
                TabsContent(value = Tab::All.key(), class = "activity__panel") {
                    ActivityFeed(inbox = inbox, tab = Tab::All)
                }
                TabsContent(value = Tab::Mentions.key(), class = "activity__panel") {
                    ActivityFeed(inbox = inbox, tab = Tab::Mentions)
                }
                TabsContent(value = Tab::Following.key(), class = "activity__panel") {
                    ActivityFeed(inbox = inbox, tab = Tab::Following)
                }
            }
        }
    }
}
