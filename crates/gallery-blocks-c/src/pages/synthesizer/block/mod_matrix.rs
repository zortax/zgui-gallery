use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::matrix_panel::MatrixPanelProps;
use super::synth::Synth;

/// The button that opens the modulation matrix, with the number of routes in a slot of fixed
/// width. The matrix floats in a popover, so opening it moves nothing in the window.
#[component]
pub fn ModMatrix(synth: Synth) -> impl IntoView {
    let routes = synth.sound.routes;
    view! {
        Popover {
            PopoverTrigger(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                class = "syn-matrix__trigger",
                a11y:label = "Modulation matrix"
            ) {
                Lucide(icon = lucide::CABLE, size = IconSize::Sm)
                text {"Matrix"}
                text(class = "syn-matrix__count") {{move || routes.with(Vec::len).to_string()}}
            }
            PopoverContent(
                placement = Placement::new(Side::Bottom, Align::Center),
                offset = 6.0,
                class = "syn-matrix"
            ) {
                MatrixPanel(synth = synth)
            }
        }
    }
}
