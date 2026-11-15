use core::time::Duration;

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn HoverCardDelays() -> impl IntoView {
    install_stylesheet("example-hover-card", include_str!("hover.css"));

    view! {
        row(class = "doc-row") {
            HoverCard(delay = Duration::ZERO, close_delay = Duration::from_millis(100)) {
                HoverCardTrigger(class = "hover-link hover-delay-instant") {text {"Instant"}}
                HoverCardContent {
                    text(class = "hover-profile__bio") {"delay = 0 ms, close_delay = 100 ms"}
                }
            }
            HoverCard {
                HoverCardTrigger(class = "hover-link") {text {"Default"}}
                HoverCardContent {
                    text(class = "hover-profile__bio") {"delay = 700 ms, close_delay = 300 ms"}
                }
            }
            HoverCard(
                delay = Duration::from_millis(1500),
                close_delay = Duration::from_millis(800)
            ) {
                HoverCardTrigger(class = "hover-link") {text {"Patient"}}
                HoverCardContent {
                    text(class = "hover-profile__bio") {"delay = 1500 ms, close_delay = 800 ms"}
                }
            }
        }
    }
}
