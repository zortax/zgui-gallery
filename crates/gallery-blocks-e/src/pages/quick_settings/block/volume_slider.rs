use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::icon_slot::IconSlotProps;
use super::indicators::VOLUME_ICONS;
use super::shell::{Page, Shell};

/// Output volume: the speaker mutes and unmutes, the slider sets the level, and the arrow
/// opens the outputs. The speaker's four drawings, muted to loud, share one slot.
#[component]
pub fn VolumeSlider(shell: Shell) -> impl IntoView {
    let icon = Signal::derive_local(move || shell.volume_icon());
    let volume = Binding::controlled(
        Signal::derive_local(move || {
            if shell.muted.get() {
                0.0
            } else {
                shell.volume.get()
            }
        }),
        move |volume: f64| shell.set_volume(volume),
    );
    let arrow = NodeRef::new();

    view! {
        row(class = "qs-level qs-level--volume") {
            control(
                class = "qs-level__icon qs-level__mute",
                tabindex = Focus::Sequential,
                attr:data-muted = move || Some(shell.muted.get().to_string()),
                a11y:role = {Role::Button},
                a11y:label = "Mute",
                a11y:toggled_on = move || shell.muted.get(),
                on:click = move |_| shell.toggle_mute()
            ) {
                IconSlot(icons = VOLUME_ICONS, shown = icon)
            }
            Slider(
                value = volume,
                min = 0.0,
                max = 100.0,
                step = 5.0,
                label = "Volume",
                class = "qs-level__slider"
            )
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                node_ref = arrow,
                class = "qs-level__end qs-level__arrow",
                a11y:label = "Sound output",
                on:click = move |_| shell.show(Page::Sound, arrow)
            ) {
                Lucide(icon = lucide::CHEVRON_RIGHT)
            }
        }
    }
}
