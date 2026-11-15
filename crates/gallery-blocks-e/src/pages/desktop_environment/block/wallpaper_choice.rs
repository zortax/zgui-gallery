use zgui::prelude::*;
use zgui::{component, view};

use super::data::WALLPAPERS;
use super::desktop::Desktop;
use super::picture::PictureProps;

/// One background in Settings: the picture itself, drawn small, and its name.
#[component]
pub fn WallpaperChoice(desktop: Desktop, index: usize) -> impl IntoView {
    let chosen = move || desktop.prefs.wallpaper.get() == index;

    view! {
        control(
            class = "de-wallpick",
            tabindex = Focus::Sequential,
            attr:data-chosen = move || Some(chosen().to_string()),
            a11y:role = {Role::RadioButton},
            a11y:label = WALLPAPERS[index].name,
            a11y:toggled_on = chosen,
            on:click = move |_| desktop.prefs.wallpaper.set(index)
        ) {
            box(class = "de-wallpick__frame") { Picture(index = index, class = "de-wallpick__picture") }
            box(class = "de-wallpick__name") { text {{WALLPAPERS[index].name}} }
        }
    }
}
