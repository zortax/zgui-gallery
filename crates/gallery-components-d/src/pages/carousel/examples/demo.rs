use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn CarouselDemo() -> impl IntoView {
    install_stylesheet("example-carousel-demo", include_str!("demo.css"));

    view! {
        Carousel(label = "Numbers", class = "carousel-demo") {
            CarouselContent {
                {(1..=5)
                    .map(|n| view! {
                        CarouselItem {
                            Card(class = "carousel-demo__card") {
                                text(class = "carousel-demo__number") {{n.to_string()}}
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
