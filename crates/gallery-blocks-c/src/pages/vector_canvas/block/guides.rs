use zgui::prelude::*;
use zgui::{component, view};

use super::placed::px;
use super::snap::Line;
use super::studio::Studio;

/// The smart guides of a drag in magenta: a line where the selection lines up with another
/// shape, and the gap to each neighbour with its distance in a pill.
#[component]
pub fn Guides(studio: Studio) -> impl IntoView {
    let draw = move |lines: Vec<Line>, measured: bool| {
        let camera = studio.camera.get();
        lines
            .into_iter()
            .map(|line| {
                let (a, b) = line.ends();
                let (a, b) = (camera.to_screen(a), camera.to_screen(b));
                let pill = measured.then(|| {
                    view! { box(class = "vc-guide__length") { text {{line.length()}} } }.into_view()
                });
                view! {
                    box(
                        class = "vc-guide",
                        attr:data-vertical = line.vertical.then(|| "true".to_owned()),
                        style:left = px(a.0),
                        style:top = px(a.1),
                        // A line is one pixel across, set by the sheet; only its length is here.
                        style:width = (!line.vertical).then(|| px(b.0 - a.0)).flatten(),
                        style:height = line.vertical.then(|| px(b.1 - a.1)).flatten()
                    ) {
                        {pill}
                    }
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    };
    view! {
        box(class = "vc-guides") {
            {move || draw(studio.guides.get(), false)}
            {move || draw(studio.measures.get(), true)}
        }
    }
}
