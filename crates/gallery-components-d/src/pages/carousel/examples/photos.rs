use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const PLACES: [(&str, &str, &str, &str); 6] = [
    (
        "Lofoten, Norway",
        "$180 / night",
        "oklch(0.75 0.1 220)",
        "oklch(0.4 0.12 250)",
    ),
    (
        "Kyoto, Japan",
        "$140 / night",
        "oklch(0.8 0.12 20)",
        "oklch(0.5 0.16 10)",
    ),
    (
        "Atacama, Chile",
        "$95 / night",
        "oklch(0.85 0.12 70)",
        "oklch(0.55 0.14 40)",
    ),
    (
        "Azores, Portugal",
        "$120 / night",
        "oklch(0.8 0.12 150)",
        "oklch(0.45 0.1 180)",
    ),
    (
        "Banff, Canada",
        "$210 / night",
        "oklch(0.78 0.08 260)",
        "oklch(0.38 0.08 280)",
    ),
    (
        "Marrakesh, Morocco",
        "$85 / night",
        "oklch(0.78 0.13 50)",
        "oklch(0.5 0.15 30)",
    ),
];

#[component]
pub fn CarouselPhotos() -> impl IntoView {
    install_stylesheet("example-carousel-photos", include_str!("photos.css"));

    view! {
        Carousel(label = "Stays", class = "carousel-photos") {
            CarouselContent {
                {PLACES
                    .into_iter()
                    .enumerate()
                    .map(|(at, (name, price, from, to))| view! {
                        CarouselItem(class = "carousel-photos__item") {
                            column(class = "carousel-photos__figure") {
                                row(
                                    class = "carousel-photos__image",
                                    style:background-image = move || {
                                        Some(format!("linear-gradient(150deg, {from}, {to})"))
                                    }
                                ) {
                                    if move || at == 0 {
                                        Badge(class = "carousel-photos__tag") {"Guest favourite"}
                                    } else {}
                                }
                                text(class = "carousel-photos__title") {{name}}
                                text(class = "carousel-photos__meta") {{price}}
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
