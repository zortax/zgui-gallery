use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::player::Player;

/// The volume, with a mute button that remembers where the slider was.
#[component]
pub fn VolumeControl(player: Player) -> impl IntoView {
    let before_mute = StoredValue::new_local(68.0);
    let icon = Signal::derive_local(move || match player.volume.get() {
        v if v <= 0.0 => lucide::VOLUME_X,
        v if v < 50.0 => lucide::VOLUME_1,
        _ => lucide::VOLUME_2,
    });
    let mute_label = move || {
        if player.volume.get() > 0.0 {
            "Mute"
        } else {
            "Unmute"
        }
    };
    let mute = move || {
        let now = player.volume.get_untracked();
        if now > 0.0 {
            before_mute.set_value(now);
            player.volume.set(0.0);
        } else {
            player.volume.set(before_mute.get_value());
        }
    };

    view! {
        row(class = "music-volume") {
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                a11y:label = mute_label,
                on:click = move |_| mute()
            ) {
                Lucide(icon = icon, size = IconSize::Sm)
            }
            Slider(value = player.volume, min = 0.0, max = 100.0, step = 1.0, label = "Volume")
            text(class = "music-volume__value") {{move || format!("{:.0}", player.volume.get())}}
        }
    }
}
