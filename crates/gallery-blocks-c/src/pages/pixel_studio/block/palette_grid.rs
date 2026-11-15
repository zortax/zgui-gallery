use gallery_kit::icons::lucide;
use zgui::prelude::*;
use zgui::{component, view};

use super::data::PALETTE_NAME;
use super::palette_swatch::PaletteSwatchProps;
use super::studio::Studio;
use super::tool_button::ToolButtonProps;

/// The palette, eight swatches to a row. The left button makes a swatch the primary colour,
/// the right button the secondary.
#[component]
pub fn PaletteGrid(studio: Studio) -> impl IntoView {
    let count = studio.sprite.with_untracked(|s| s.palette.len());
    let swatches = (0..count)
        .map(|ink| view! { PaletteSwatch(studio = studio, ink = ink as u8) }.into_view())
        .collect::<Vec<_>>();

    view! {
        column(class = "ps-section ps-palette") {
            row(class = "ps-section__head") {
                text(class = "ps-section__title") {"Palette"}
                text(class = "ps-section__meta") {{PALETTE_NAME}}
                ToolButton(
                    icon = lucide::CLIPBOARD_COPY,
                    label = "Copy as hex palette",
                    class = "ps-palette__copy",
                    on:click = move |_| studio.copy_palette()
                )
            }
            box(class = "ps-palette__grid", a11y:role = {Role::Group}, a11y:label = "Palette") {
                {swatches}
            }
        }
    }
}
