use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn CarouselSizes() -> impl IntoView {
    install_stylesheet("example-carousel-sizes", include_str!("sizes.css"));

    view! {
        Carousel(label = "Numbers", class = "carousel-sizes") {
            CarouselContent {
                {(1..=8)
                    .map(|n| view! {
                        CarouselItem(class = "carousel-sizes__item") {
                            Card(class = "carousel-sizes__card") {
                                text(class = "carousel-sizes__number") {{n.to_string()}}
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
