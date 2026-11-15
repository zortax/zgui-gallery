use zgui::prelude::*;
use zgui::{component, view};

use super::rect::Rect;
use super::usage::Usage;

/// A ring around the hovered cell, or the one being dragged, laid over the map as an element.
/// It is always there and only fades, so hovering never changes anything's layout.
#[component]
pub fn HoverRing(usage: Usage) -> impl IntoView {
    let rect = move || {
        let dragged = usage.drag.with(|d| d.map(|d| d.id));
        let id = dragged.or_else(|| usage.hovered.get())?;
        usage.frame.with(|f| f.rect(id))
    };
    let px = move |pick: fn(&Rect) -> f64| rect().map(|r| format!("{:.1}px", pick(&r)));

    view! {
        box(
            class = "dusage-ring",
            a11y:hidden = true,
            attr:data-shown = move || rect().map(|_| "true".to_owned()),
            style:left = move || px(|r| r.x),
            style:top = move || px(|r| r.y),
            style:width = move || px(|r| r.w),
            style:height = move || px(|r| r.h)
        )
    }
}
