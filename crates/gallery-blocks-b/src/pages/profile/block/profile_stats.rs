use zgui::prelude::*;
use zgui::{component, view};

use super::data::compact;

/// One number under a profile, with what it counts.
fn stat(value: Signal<String, LocalStorage>, label: &'static str) -> impl View {
    view! {
        column(class = "profile-stat") {
            text(class = "profile-stat__value") {{move || value.get()}}
            text(class = "profile-stat__label") {{label}}
        }
    }
    .into_view()
}

/// The numbers under a profile, split by rules.
#[component]
pub fn ProfileStats(#[prop(into)] followers: Signal<u32, LocalStorage>) -> impl IntoView {
    let fixed = |text: &str| Signal::stored_local(text.to_owned());
    let stats = vec![
        stat(
            Signal::derive_local(move || compact(followers.get())),
            "Followers",
        ),
        stat(fixed("312"), "Following"),
        stat(fixed("48"), "Projects"),
        stat(fixed("9.1k"), "Appreciations"),
    ];

    view! {
        row(class = "profile-stats") {{stats}}
    }
}
