use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::ROUTES;
use super::matrix_row::{MatrixRowProps, ROW};
use super::patch::Route;
use super::pointer::flag;
use super::synth::Synth;

/// The modulation matrix: up to six routes from a source to a destination, each with an
/// amount.
///
/// The list has a fixed height of six slots. The empty slots are drawn underneath, and each
/// route's row is keyed by its id and placed over its slot with `transform: translateY`, so
/// removing one slides the rows under it up rather than laying the list out again. Add is
/// disabled, not hidden, once every slot is used.
#[component]
pub fn MatrixPanel(synth: Synth) -> impl IntoView {
    let sound = synth.sound;
    let used = move || sound.routes.with(Vec::len);
    let empties = (0..ROUTES)
        .map(|slot| {
            view! {
                row(
                    class = "syn-matrix__empty",
                    attr:data-filled = move || flag(slot < used()),
                    style:transform = format!("translateY({}px)", slot as f64 * ROW)
                ) {
                    text {"Empty slot"}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "syn-matrix__panel") {
            row(class = "syn-matrix__head") {
                column(class = "syn-matrix__heading") {
                    text(class = "syn-matrix__title") {"Modulation matrix"}
                    text(class = "syn-matrix__hint") {
                        "Each route moves a destination by its source"
                    }
                }
                text(class = "syn-matrix__used") {{move || format!("{} of {ROUTES}", used())}}
            }
            row(class = "syn-matrix__columns") {
                text {"Source"}
                text {"Destination"}
                text {"Amount"}
            }
            box(class = "syn-matrix__rows") {
                {empties}
                for route in move || sound.routes.get(), key = |route: &Route| route.id {
                    MatrixRow(synth = synth, id = route.id)
                }
            }
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                class = "syn-matrix__add",
                disabled = Signal::derive_local(move || used() >= ROUTES),
                on:click = move |_| sound.add_route()
            ) {
                Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                "Add route"
            }
        }
    }
}
