use zgui::prelude::*;
use zgui::{component, view};

use super::pointer::flag;
use super::studio::Studio;

/// One palette entry. The left button makes it the primary colour and the right button the
/// secondary; small corner marks say which is which.
#[component]
pub fn PaletteSwatch(studio: Studio, ink: u8) -> impl IntoView {
    let colour = move || studio.colour(ink);
    view! {
        control(
            class = "ps-swatch",
            tabindex = Focus::Sequential,
            style:background-color = move || Some(colour().css()),
            attr:data-primary = move || flag(studio.primary.get() == ink),
            attr:data-secondary = move || flag(studio.secondary.get() == ink),
            a11y:role = {Role::Button},
            a11y:label = move || format!("Colour {ink:02}, {}", colour().hex()),
            on:pointer_down = move |ev| match ev.button {
                Some(PointerButton::Primary) => studio.set_primary(ink),
                Some(PointerButton::Secondary) => studio.set_secondary(ink),
                _ => {}
            },
            on:key_down = move |ev| {
                if matches!(ev.key, Key::Named(NamedKey::Enter | NamedKey::Space)) {
                    if ev.modifiers.shift() {
                        studio.set_secondary(ink);
                    } else {
                        studio.set_primary(ink);
                    }
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            }
        ) {
            box(class = "ps-swatch__mark ps-swatch__mark--primary")
            box(class = "ps-swatch__mark ps-swatch__mark--secondary")
        }
    }
}
