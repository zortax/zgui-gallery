use zgui::prelude::*;
use zgui::{component, view};

use super::desktop::Desktop;

/// The rubber band, drawn over the icons while the pointer drags it. It floats: drawing it
/// moves nothing.
#[component]
pub fn Marquee(desktop: Desktop) -> impl IntoView {
    let band = desktop.icons.band;
    let px = move |pick: fn(&super::geometry::Rect) -> f32| {
        move || band.with(|b| b.as_ref().map(|b| format!("{}px", pick(b))))
    };

    view! {
        if move || band.with(Option::is_some) {
            box(
                class = "de-marquee",
                style:left = px(|b| b.x),
                style:top = px(|b| b.y),
                style:width = px(|b| b.w),
                style:height = px(|b| b.h),
                a11y:hidden = true
            )
        } else {}
    }
}
