use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::inbox::{Inbox, Tab};

/// What a tab says when nothing is in it: that filters hide everything, that there is
/// nothing new, or that nothing is followed yet.
#[component]
pub fn FeedEmpty(inbox: Inbox, tab: Tab) -> impl IntoView {
    let filtered = move || inbox.filtered();
    let icon = Signal::derive_local(move || match (filtered(), tab) {
        (true, _) => lucide::FUNNEL_X,
        (false, Tab::Following) => lucide::BELL_OFF,
        _ => lucide::INBOX,
    });
    let title = move || match (filtered(), tab) {
        (true, _) => "Nothing matches these filters",
        (false, Tab::Following) => "Not following anything yet",
        _ => "You're all caught up",
    };
    let description = move || match (filtered(), tab) {
        (true, _) => "Turn a filter off to see more of the feed.",
        (false, Tab::Following) => "Follow a project to hear when it ships.",
        _ => "New mentions, reviews and deploys will show up here.",
    };

    view! {
        Empty(class = "activity-empty") {
            EmptyHeader {
                EmptyMedia(variant = EmptyMediaVariant::Icon) { Lucide(icon = icon) }
                EmptyTitle {{move || title()}}
                EmptyDescription {{move || description()}}
            }
            if move || filtered() {
                EmptyContent {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        on:click = move |_| inbox.clear_filters()
                    ) {"Reset filters"}
                }
            } else {}
        }
    }
}
