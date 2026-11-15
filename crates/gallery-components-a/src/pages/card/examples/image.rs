use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("image.css");

const DUNES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/scenes/dunes.png");

#[component]
pub fn CardWithImage() -> impl IntoView {
    install_stylesheet("example-card-image", CSS);
    let saved = RwSignal::new_local(false);

    view! {
        Card(class = "trip-card") {
            AspectRatio(ratio = 16.0 / 9.0, class = "trip-card__cover") {
                image(src = DUNES, class = "trip-card__image", a11y:label = "Sand dunes at sunset")
            }
            CardHeader {
                CardTitle {"Erg Chebbi, Morocco"}
                CardDescription {"Three nights in a desert camp · Oct 24 – 27"}
                CardAction {
                    Toggle(pressed = saved, label = "Save trip", size = ToggleSize::Sm) {
                        Lucide(icon = lucide::HEART)
                    }
                }
            }
            CardContent {
                row(class = "trip-card__facts") {
                    Badge(variant = BadgeVariant::Secondary) {
                        Lucide(icon = lucide::STAR)
                        "4.9"
                    }
                    text(class = "trip-card__muted") {"128 reviews"}
                    spacer()
                    text(class = "trip-card__price") {"€640"}
                }
            }
            CardFooter {
                Button(class = "trip-card__cta") {"Reserve"}
            }
        }
    }
}
