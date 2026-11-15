use zgui::prelude::*;
use zgui::{component, view};

use super::frame_head::FrameHeadProps;
use super::layer_row::{LayerRowProps, ROW};
use super::studio::Studio;
use super::timeline_bar::TimelineBarProps;

/// Layers down, frames across, as in Aseprite: each row is a layer with its toggles, name and
/// opacity, then one cell per frame, filled where the layer has pixels in that frame. Rows
/// have one height and are placed by `transform` from their index, so adding, removing and
/// reordering layers slides them; cells and frame numbers slide the same way across.
#[component]
pub fn Timeline(studio: Studio) -> impl IntoView {
    // The top of the stack first, as a timeline lists it.
    let ids = Memo::new(move |_| {
        studio
            .layers
            .with(|l| l.iter().rev().map(|l| l.id).collect::<Vec<u32>>())
    });
    let count = move || studio.layers.with(Vec::len);

    view! {
        column(class = "ps-timeline") {
            TimelineBar(studio = studio)
            row(class = "ps-timeline__head") {
                row(class = "ps-timeline__corner") {
                    text(class = "ps-timeline__label") {"Layers"}
                    text(class = "ps-timeline__count") {{move || format!("{:02}", count())}}
                }
                box(class = "ps-frame-heads", a11y:role = {Role::Group}, a11y:label = "Frames") {
                    for id in move || studio.frames.get(), key = |id: &u32| *id {
                        FrameHead(studio = studio, id = id)
                    }
                }
            }
            box(class = "ps-timeline__scroll") {
                box(
                    class = "ps-timeline__rows",
                    a11y:role = {Role::List},
                    a11y:label = "Layers",
                    style:height = move || Some(format!("{}px", count() as f64 * ROW))
                ) {
                    for id in move || ids.get(), key = |id: &u32| *id {
                        LayerRow(studio = studio, id = id, order = ids)
                    }
                }
            }
        }
    }
}
