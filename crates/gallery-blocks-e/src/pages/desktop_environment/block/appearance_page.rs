use zgui::prelude::*;
use zgui::{component, view};

use super::accent_swatch::AccentSwatchProps;
use super::data::{ACCENTS, WALLPAPERS};
use super::desktop::Desktop;
use super::wallpaper_choice::WallpaperChoiceProps;

/// The background pictures and the accent colours. Choosing one changes the desktop at once:
/// the background cross-fades and every folder, selection and control takes the new colour.
#[component]
pub fn AppearancePage(desktop: Desktop) -> impl IntoView {
    let walls = (0..WALLPAPERS.len())
        .map(|index| view! { WallpaperChoice(desktop = desktop, index = index) }.into_view())
        .collect::<Vec<_>>();
    let accents = (0..ACCENTS.len())
        .map(|index| view! { AccentSwatch(desktop = desktop, index = index) }.into_view())
        .collect::<Vec<_>>();

    view! {
        scroll(class = "de-settings__scroll") {
            column(class = "de-settings__content") {
                text(class = "de-settings__heading") {"Background"}
                box(class = "de-settings__walls", a11y:role = {Role::RadioGroup}, a11y:label = "Background") {{walls}}
                text(class = "de-settings__heading") {"Accent Colour"}
                row(class = "de-settings__accents", a11y:role = {Role::RadioGroup}, a11y:label = "Accent colour") {{accents}}
            }
        }
    }
}
