use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::player::{Player, Repeat};

/// Shuffle, previous, play or pause, next, and repeat.
#[component]
pub fn Transport(player: Player) -> impl IntoView {
    let play_icon = Signal::derive_local(move || {
        if player.playing.get() {
            lucide::PAUSE
        } else {
            lucide::PLAY
        }
    });
    let play_label = move || {
        if player.playing.get() {
            "Pause"
        } else {
            "Play"
        }
    };
    let repeat_icon = Signal::derive_local(move || match player.repeat.get() {
        Repeat::One => lucide::REPEAT_1,
        _ => lucide::REPEAT,
    });
    // Repeat cycles through three states, so it is a toggle whose press advances the cycle.
    let repeating = Binding::controlled(
        Signal::derive_local(move || player.repeat.get() != Repeat::Off),
        move |_| player.repeat.update(|r| *r = r.next()),
    );
    let repeat_label = move || match player.repeat.get() {
        Repeat::Off => "Repeat: off",
        Repeat::All => "Repeat: album",
        Repeat::One => "Repeat: this track",
    };

    view! {
        row(class = "music-transport") {
            Toggle(pressed = player.shuffle, size = ToggleSize::Sm, label = "Shuffle") {
                Lucide(icon = lucide::SHUFFLE)
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Icon,
                a11y:label = "Previous",
                on:click = move |_| player.previous()
            ) {
                Lucide(icon = lucide::SKIP_BACK, size = IconSize::Lg)
            }
            Button(
                size = ButtonSize::IconLg,
                class = "music-transport__play",
                a11y:label = play_label,
                on:click = move |_| player.toggle()
            ) {
                Lucide(icon = play_icon, size = IconSize::Lg)
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Icon,
                a11y:label = "Next",
                on:click = move |_| player.next()
            ) {
                Lucide(icon = lucide::SKIP_FORWARD, size = IconSize::Lg)
            }
            Toggle(
                pressed = repeating,
                size = ToggleSize::Sm,
                a11y:label = repeat_label,
                class = "music-transport__repeat"
            ) {
                Lucide(icon = repeat_icon)
            }
        }
    }
}
