use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn ToggleState() -> impl IntoView {
    install_stylesheet("example-toggle-state", CSS);
    // Two-way: the toggle writes the signal, and anything else may write it too.
    let muted = RwSignal::new_local(false);
    // Controlled: the toggle asks, the caller decides. Here it refuses while recording.
    let pinned = RwSignal::new_local(true);
    let recording = RwSignal::new_local(false);
    let pin = Binding::controlled(pinned, move |next: bool| {
        if !recording.get_untracked() {
            pinned.set(next);
        }
    });
    let changes = RwSignal::new_local(0_u32);
    let lock_note = move || {
        if recording.get() {
            "Recording: pin locked"
        } else {
            "Recording"
        }
    };

    view! {
        box(class = "toggle-states") {
            // Uncontrolled: the toggle owns its state, starting from `default_pressed`.
            Toggle(
                variant = ToggleVariant::Outline,
                class = "toggle-states__toggle",
                default_pressed = true,
                on_change = UnsyncCallback::new(move |_: bool| changes.update(|n| *n += 1))
            ) {
                Lucide(icon = lucide::WIFI)
                "Wi-Fi"
            }
            text(class = "toggle-states__note") {
                {move || format!("Uncontrolled · changed {} times", changes.get())}
            }
            Toggle(
                variant = ToggleVariant::Outline,
                class = "toggle-states__toggle",
                pressed = muted
            ) {
                Lucide(icon = lucide::VOLUME_X)
                "Mute"
            }
            Button(
                variant = ButtonVariant::Link,
                size = ButtonSize::Sm,
                on:click = move |_| muted.set(false)
            ) {
                "Unmute from outside"
            }
            Toggle(
                variant = ToggleVariant::Outline,
                class = "toggle-states__toggle",
                pressed = pin
            ) {
                Lucide(icon = lucide::PIN)
                "Pin window"
            }
            row(class = "toggle-states__lock") {
                Switch(checked = recording, a11y:label = "Recording")
                text(class = "toggle-states__note") {{lock_note}}
            }
        }
    }
}
