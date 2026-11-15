use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::mixer::Mixer;

/// Back to the start, play or stop, record and loop. Play and stop share one button: both
/// icons sit in one stacked cell and only the one that applies is visible, so the button keeps
/// its size either way.
#[component]
pub fn TransportButtons(mixer: Mixer) -> impl IntoView {
    let transport = mixer.transport;
    let on = |signal: RwSignal<bool, LocalStorage>| move || signal.get().then(|| "true".to_owned());
    view! {
        row(class = "mx-transport__buttons") {
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                class = "mx-transport__rewind",
                a11y:label = "Back to the start",
                on:click = move |_| transport.rewind()
            ) {
                Lucide(icon = lucide::SKIP_BACK, size = IconSize::Sm)
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                class = "mx-transport__play",
                attr:data-on = on(transport.playing),
                a11y:label = move || if transport.playing.get() { "Stop" } else { "Play" },
                on:click = move |_| mixer.toggle_play()
            ) {
                stack(class = "mx-swap") {
                    box(class = "mx-swap__play") {
                        Lucide(icon = lucide::PLAY, size = IconSize::Sm)
                    }
                    box(class = "mx-swap__stop") {
                        Lucide(icon = lucide::SQUARE, size = IconSize::Sm)
                    }
                }
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                class = "mx-transport__record",
                attr:data-on = on(transport.recording),
                a11y:label = "Record",
                a11y:toggled_on = move || transport.recording.get(),
                on:click = move |_| transport.toggle_record()
            ) {
                Lucide(icon = lucide::CIRCLE, size = IconSize::Sm)
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                class = "mx-transport__loop",
                attr:data-on = on(transport.looping),
                a11y:label = "Loop bars 17 to 25",
                a11y:toggled_on = move || transport.looping.get(),
                on:click = move |_| transport.toggle_loop()
            ) {
                Lucide(icon = lucide::REPEAT, size = IconSize::Sm)
            }
        }
    }
}
