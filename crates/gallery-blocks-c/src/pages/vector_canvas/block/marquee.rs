use zgui::prelude::*;
use zgui::{component, view};

use super::placed::px;
use super::studio::Studio;

/// The rubber band of a drag over empty canvas.
#[component]
pub fn Marquee(studio: Studio) -> impl IntoView {
    let band = move || {
        let camera = studio.camera.get();
        studio.marquee.get().map(|r| camera.screen_rect(r))
    };
    view! {
        box(
            class = "vc-marquee",
            attr:data-shown = move || band().map(|_| "true".to_owned()),
            style:left = move || band().and_then(|r| px(r.x)),
            style:top = move || band().and_then(|r| px(r.y)),
            style:width = move || band().and_then(|r| px(r.w)),
            style:height = move || band().and_then(|r| px(r.h))
        )
    }
}
