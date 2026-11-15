use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

const EVENTS: [(&str, &str, &str); 5] = [
    (
        lucide::GIT_BRANCH,
        "Branch created",
        "feature/checkout, 2 minutes ago",
    ),
    (
        lucide::GIT_COMMIT_HORIZONTAL,
        "3 commits pushed",
        "by Ada, 10 minutes ago",
    ),
    (
        lucide::MESSAGE_SQUARE,
        "Review requested",
        "from Grace, 1 hour ago",
    ),
    (
        lucide::CIRCLE_CHECK,
        "Checks passed",
        "12 of 12, 2 hours ago",
    ),
    (lucide::ROCKET, "Deployed to preview", "3 hours ago"),
];

#[component]
pub fn CarouselVertical() -> impl IntoView {
    install_stylesheet("example-carousel-vertical", include_str!("vertical.css"));

    view! {
        Carousel(
            orientation = Orientation::Vertical,
            label = "Activity",
            class = "carousel-vertical"
        ) {
            CarouselContent(class = "carousel-vertical__track") {
                {EVENTS
                    .into_iter()
                    .map(|(icon, title, text)| view! {
                        CarouselItem(class = "carousel-vertical__item") {
                            Card(class = "carousel-vertical__card") {
                                Lucide(icon = icon)
                                column {
                                    text(class = "carousel-vertical__title") {{title}}
                                    text(class = "carousel-vertical__text") {{text}}
                                }
                            }
                        }
                    }.into_view())
                    .collect::<Vec<_>>()}
            }
            CarouselPrevious()
            CarouselNext()
        }
    }
}
