use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

#[component]
pub fn SliderDemo() -> impl IntoView {
    install_stylesheet("example-slider-demo", CSS);
    let volume = RwSignal::new_local(62.0);
    let icon = Signal::derive_local(move || match volume.get() {
        0.0 => lucide::VOLUME_X,
        v if v < 50.0 => lucide::VOLUME_1,
        _ => lucide::VOLUME_2,
    });

    view! {
        column(class = "player") {
            row(class = "player__track") {
                box(class = "player__art") {
                    Lucide(icon = lucide::MUSIC)
                }
                column(class = "player__text") {
                    text(class = "player__title") {"Clair de lune"}
                    text(class = "player__artist") {"Claude Debussy · Suite bergamasque"}
                }
            }
            row(class = "player__volume") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "Mute",
                    on:click = move |_| volume.set(0.0)
                ) {
                    Lucide(icon = icon)
                }
                Slider(value = volume, step = 1.0, label = "Volume")
                text(class = "player__value") {{move || format!("{:.0}", volume.get())}}
            }
        }
    }
}
