use zgui::prelude::*;
use zgui::{component, view};

use super::data::WALLPAPERS;
use super::desktop::Desktop;
use super::picture::PictureProps;

/// The desktop background: every picture in one cell, the chosen one opaque. Changing the
/// background cross-fades from one to the next.
#[component]
pub fn Wallpaper(desktop: Desktop) -> impl IntoView {
    let layers = (0..WALLPAPERS.len())
        .map(|index| {
            let shown = move || Some((desktop.prefs.wallpaper.get() == index).to_string());
            view! {
                box(class = "de-wall__layer", attr:data-shown = shown) {
                    Picture(index = index)
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        stack(class = "de-wall", a11y:hidden = true) {
            {layers}
        }
    }
}
