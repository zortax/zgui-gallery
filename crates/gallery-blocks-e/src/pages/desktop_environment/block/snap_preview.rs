use zgui::prelude::*;
use zgui::{component, view};

use super::desktop::Desktop;
use super::window::tiled;

/// The translucent area a dragged window would fill if dropped at the screen's edge. It sits
/// just under the window being dragged, and slides between a half and the whole screen.
#[component]
pub fn SnapPreview(desktop: Desktop) -> impl IntoView {
    let area = move || {
        desktop
            .snap
            .get()
            .and_then(|layout| tiled(layout, desktop.size()))
    };
    let px = move |pick: fn(super::geometry::Rect) -> f32| {
        move || area().map(|r| format!("{}px", pick(r)))
    };
    // Under the window in front, which is the one being dragged.
    let z = move || {
        let top = desktop.stack.with(|s| s.last().copied());
        Some(top.map_or(9, |app| desktop.z(app) - 1).to_string())
    };

    view! {
        if move || desktop.snap.with(Option::is_some) {
            box(
                class = "de-snap",
                style:left = px(|r| r.x),
                style:top = px(|r| r.y),
                style:width = px(|r| r.w),
                style:height = px(|r| r.h),
                style:z-index = z,
                a11y:hidden = true
            )
        } else {}
    }
}
