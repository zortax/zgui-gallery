use zgui::prelude::*;
use zgui::{component, view};

use super::layer_row::CELL;
use super::pointer::flag;
use super::studio::Studio;

/// A layer's cel in one frame: a filled dot where the layer has pixels, a ring where it is
/// empty. Clicking it goes to that frame and makes the layer active. It is placed by
/// `transform` from the frame's index, so it slides when frames are added or removed.
#[component]
pub fn CelCell(studio: Studio, layer: u32, frame: u32) -> impl IntoView {
    let index = Memo::new(move |_| {
        studio
            .frames
            .with(|f| f.iter().position(|&f| f == frame).unwrap_or(0))
    });
    let filled = move || {
        let row = studio.layers.with(|l| l.iter().position(|l| l.id == layer));
        let at = index.get();
        studio.filled.with(|f| {
            row.and_then(|row| f.get(row))
                .and_then(|cels| cels.get(at).copied())
                .unwrap_or(false)
        })
    };
    let current = move || studio.frame.get() == index.get();
    let active = move || current() && studio.layer.get() == layer;

    view! {
        control(
            class = "ps-cel",
            attr:data-filled = move || flag(filled()),
            attr:data-current = move || flag(current()),
            attr:data-active = move || flag(active()),
            style:transform = move || Some(format!("translateX({}px)", index.get() as f64 * CELL)),
            a11y:hidden = true,
            on:click:stop = move |_| {
                studio.select_layer(layer);
                studio.go_to_frame(index.get_untracked());
            }
        ) {
            box(class = "ps-cel__dot")
        }
    }
}
