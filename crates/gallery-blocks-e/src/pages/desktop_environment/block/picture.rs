use zgui::prelude::*;
use zgui::{component, view};

use super::data::WALLPAPERS;

/// One background picture, drawn with gradients in four layers: a sky, a glow and two
/// shapes. Every size and position is a percentage, so the same picture fills the screen or a
/// thumbnail in Settings.
#[component]
pub fn Picture(
    #[prop(into)] index: Signal<usize, LocalStorage>,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    let wall = move || Some(WALLPAPERS[index.get()].id.to_owned());

    view! {
        box(class = "de-pic", class = class, attr:data-wall = wall, a11y:hidden = true) {
            box(class = "de-pic__glow")
            box(class = "de-pic__far")
            box(class = "de-pic__near")
            box(class = "de-pic__front")
        }
    }
}
