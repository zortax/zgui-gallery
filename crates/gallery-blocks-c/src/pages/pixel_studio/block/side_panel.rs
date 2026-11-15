use zgui::prelude::*;
use zgui::{component, view};

use super::colour_wells::ColourWellsProps;
use super::palette_grid::PaletteGridProps;
use super::preview::PreviewProps;
use super::studio::Studio;

/// The right-hand panel: the animation preview, the two colours and the palette.
#[component]
pub fn SidePanel(studio: Studio) -> impl IntoView {
    view! {
        column(class = "ps-side") {
            Preview(studio = studio)
            ColourWells(studio = studio)
            PaletteGrid(studio = studio)
        }
    }
}
