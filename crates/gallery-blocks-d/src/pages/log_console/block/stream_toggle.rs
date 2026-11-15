use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::console::Console;

/// Pause and Resume, one button.
///
/// Both faces are always laid out in one stacked cell and only the current one is visible, so
/// the button is as wide as "Resume" whichever it says, and nothing beside it moves.
#[component]
pub fn StreamToggle(console: Console) -> impl IntoView {
    let live = move || console.streaming.get().then(|| "true".to_owned());
    let paused = move || (!console.streaming.get()).then(|| "true".to_owned());
    let label = move || {
        if console.streaming.get() {
            "Pause the stream".to_owned()
        } else {
            "Resume the stream".to_owned()
        }
    };

    view! {
        Button(
            variant = ButtonVariant::Outline,
            size = ButtonSize::Sm,
            class = "logcon-stream",
            attr:data-paused = paused,
            a11y:label = move || label(),
            on:click = move |_| console.toggle_stream()
        ) {
            stack(class = "logcon-swap") {
                row(class = "logcon-swap__face", attr:data-on = live) {
                    Lucide(icon = lucide::PAUSE)
                    text {"Pause"}
                }
                row(class = "logcon-swap__face", attr:data-on = paused) {
                    Lucide(icon = lucide::PLAY)
                    text {"Resume"}
                }
            }
        }
    }
}
