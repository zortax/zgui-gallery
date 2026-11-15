use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::shell::Shell;

/// The red pill that says the screen is being shared, beside the tray. Pressing it stops the
/// sharing.
///
/// It floats over the panel beside the tray rather than taking a place in it, so it comes and
/// goes without moving the tray button.
#[component]
pub fn ShareIndicator(shell: Shell) -> impl IntoView {
    let sharing = move || shell.screen_share.get();

    view! {
        control(
            class = "qs-share",
            tabindex = Focus::Sequential,
            attr:data-shown = move || Some(sharing().to_string()),
            a11y:role = {Role::Button},
            a11y:label = "Stop sharing the screen",
            on:click = move |_| shell.screen_share.set(false)
        ) {
            Lucide(icon = lucide::SCREEN_SHARE, size = IconSize::Sm)
            text {"Sharing"}
        }
    }
}
