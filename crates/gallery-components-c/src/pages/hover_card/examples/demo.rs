use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn HoverCardDemo() -> impl IntoView {
    install_stylesheet("example-hover-card", include_str!("hover.css"));

    view! {
        HoverCard {
            HoverCardTrigger(class = "hover-link hover-demo-trigger") {
                text {"@zgui"}
            }
            HoverCardContent(class = "hover-profile-card") {
                row(class = "hover-profile") {
                    Avatar(label = "zgui") {"ZG"}
                    column(class = "hover-profile__body") {
                        text(class = "hover-profile__name") {"@zgui"}
                        text(class = "hover-profile__bio") {
                            "Native Rust UI with a retained document, signals and CSS. \
                             Created and maintained by @zortax."
                        }
                        row(class = "hover-profile__meta") {
                            Lucide(icon = lucide::CALENDAR, size = IconSize::Sm)
                            text {"Joined December 2024"}
                        }
                    }
                }
            }
        }
    }
}
