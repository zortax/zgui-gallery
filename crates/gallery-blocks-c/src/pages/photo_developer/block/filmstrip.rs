use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::data::PHOTOS;
use super::film_frame::FilmFrameProps;

/// Every photo in the catalogue, as equal cells across the bottom. The strip never scrolls:
/// the cells share its width.
#[component]
pub fn Filmstrip(room: Darkroom) -> impl IntoView {
    let frames = (0..PHOTOS.len())
        .map(|index| view! { FilmFrame(room = room, index = index) }.into_view())
        .collect::<Vec<_>>();
    view! {
        box(class = "pd-filmstrip", a11y:role = {Role::ListBox}, a11y:label = "Filmstrip") {
            {frames}
        }
    }
}
