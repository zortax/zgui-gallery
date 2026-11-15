use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

const WORKS: [(&str, &str, &str); 6] = [
    (
        "Ornella Binni",
        "oklch(0.72 0.12 40)",
        "oklch(0.45 0.14 20)",
    ),
    ("Tom Byrom", "oklch(0.78 0.1 200)", "oklch(0.42 0.12 240)"),
    (
        "Vladimir Malyavko",
        "oklch(0.8 0.13 110)",
        "oklch(0.5 0.12 150)",
    ),
    (
        "Ana Dumitru",
        "oklch(0.75 0.12 320)",
        "oklch(0.45 0.15 290)",
    ),
    ("Kenji Sato", "oklch(0.85 0.1 85)", "oklch(0.55 0.13 60)"),
    ("Lea Kraus", "oklch(0.7 0.08 260)", "oklch(0.35 0.1 270)"),
];

#[component]
pub fn ScrollAreaHorizontal() -> impl IntoView {
    install_stylesheet(
        "example-scroll-area-horizontal",
        include_str!("horizontal.css"),
    );

    view! {
        ScrollArea(
            orientation = Orientation::Horizontal,
            label = "Artworks",
            class = "scroll-horizontal"
        ) {
            row(class = "scroll-horizontal__row") {
                {WORKS
                    .into_iter()
                    .map(|(artist, from, to)| view! {
                        column(class = "scroll-horizontal__figure") {
                            box(
                                class = "scroll-horizontal__art",
                                style:background-image = move || {
                                    Some(format!("linear-gradient(160deg, {from}, {to})"))
                                }
                            )
                            text(class = "scroll-horizontal__caption") {
                                "Photo by "
                                text(class = "scroll-horizontal__artist") {{artist}}
                            }
                        }
                    }.into_view())
                    .collect::<Vec<_>>()}
            }
        }
    }
}
