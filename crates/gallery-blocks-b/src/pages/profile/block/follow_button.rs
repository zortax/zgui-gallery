use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Follow, or Following with a tick once pressed. Pressing again unfollows. Both words share
/// one cell, so the button is as wide as "Following" from the start and the buttons beside it
/// never move.
#[component]
pub fn FollowButton(following: RwSignal<bool, LocalStorage>) -> impl IntoView {
    let icon = Signal::derive_local(move || {
        if following.get() {
            lucide::CHECK
        } else {
            lucide::USER_PLUS
        }
    });

    view! {
        Toggle(
            pressed = following,
            variant = ToggleVariant::Outline,
            size = ToggleSize::Sm,
            label = "Follow",
            class = "profile-follow"
        ) {
            Lucide(icon = icon)
            stack(class = "profile-follow__label") {
                text(class = "profile-follow__off") {"Follow"}
                text(class = "profile-follow__on") {"Following"}
            }
        }
    }
}
