use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::studio::Studio;

/// Hide and lock for the whole selection, as two toggles. Pressed means every selected layer
/// is hidden (or locked).
#[component]
pub fn LayerToggles(studio: Studio) -> impl IntoView {
    let none = Signal::derive_local(move || studio.selection.with(Vec::is_empty));
    let all = move |pick: fn(&super::shape::Shape) -> bool| {
        let shapes = studio.selected();
        !shapes.is_empty() && shapes.iter().all(pick)
    };
    let hidden = Binding::controlled(
        Signal::derive_local(move || all(|s| !s.visible)),
        move |on: bool| {
            studio.edit_selected(|s| s.visible = !on);
            studio.commit();
        },
    );
    let locked = Binding::controlled(
        Signal::derive_local(move || all(|s| s.locked)),
        move |on: bool| {
            studio.edit_selected(|s| s.locked = on);
            studio.commit();
        },
    );
    view! {
        row(class = "vc-toggles") {
            Toggle(
                pressed = hidden,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                disabled = none,
                label = "Hide",
                class = "vc-toggles__hide"
            ) {
                Lucide(icon = lucide::EYE_OFF, size = IconSize::Sm)
            }
            Toggle(
                pressed = locked,
                variant = ToggleVariant::Outline,
                size = ToggleSize::Sm,
                disabled = none,
                label = "Lock",
                class = "vc-toggles__lock"
            ) {
                Lucide(icon = lucide::LOCK, size = IconSize::Sm)
            }
        }
    }
}
