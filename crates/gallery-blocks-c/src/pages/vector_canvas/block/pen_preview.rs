use zgui::prelude::*;
use zgui::{component, view};

use super::placed::px;
use super::studio::Studio;
use super::tool::Tool;

/// The pen's line so far, in screen pixels: a point for each click and a rubber band from the
/// last one to the pointer. A click on the first point closes the shape.
#[component]
pub fn PenPreview(studio: Studio) -> impl IntoView {
    let points = move || {
        let camera = studio.camera.get();
        studio
            .pen
            .get()
            .into_iter()
            .map(|p| camera.to_screen(p))
            .collect::<Vec<_>>()
    };
    let line = move || {
        let mut at = points();
        if studio.tool.get() == Tool::Pen
            && let (Some(cursor), false) = (studio.cursor.get(), at.is_empty())
        {
            at.push(studio.camera.get().to_screen(cursor));
        }
        let mut d = String::new();
        for (i, (x, y)) in at.iter().enumerate() {
            d.push_str(&format!("{}{x:.1} {y:.1} ", if i == 0 { 'M' } else { 'L' }));
        }
        PropValue::from(d.trim())
    };
    let dots = move || {
        points()
            .into_iter()
            .enumerate()
            .map(|(i, (x, y))| {
                view! {
                    box(
                        class = "vc-pen__point",
                        attr:data-first = (i == 0).then(|| "true".to_owned()),
                        style:left = px(x),
                        style:top = px(y)
                    )
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    };
    view! {
        box(class = "vc-pen") {
            {move || dots()}
            vector(class = "vc-pen__line", prop:d = line)
        }
    }
}
