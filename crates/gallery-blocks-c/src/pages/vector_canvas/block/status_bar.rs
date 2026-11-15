use zgui::prelude::*;
use zgui::{component, view};

use super::studio::Studio;
use super::tool::Tool;

/// The line along the bottom: the tool, where the pointer is on the page, the selection's
/// size and count, and the zoom. Every value sits in a slot of fixed width with tabular
/// figures, so a changing number never nudges its neighbours.
#[component]
pub fn StatusBar(studio: Studio) -> impl IntoView {
    let coord = move |pick: fn((f64, f64)) -> f64| {
        move || {
            studio
                .cursor
                .get()
                .map_or_else(|| "–".to_owned(), |p| format!("{:.0}", pick(p)))
        }
    };
    let size = move || {
        studio.selection_frame().map_or_else(
            || "–".to_owned(),
            |(r, _)| format!("{:.0} × {:.0}", r.w, r.h),
        )
    };
    let count = move || match studio.selection.with(Vec::len) {
        0 => "Nothing selected".to_owned(),
        1 => "1 layer selected".to_owned(),
        n => format!("{n} layers selected"),
    };
    let hint = move || {
        if studio.spacebar.get() {
            "Drag to pan"
        } else {
            match studio.tool.get() {
                Tool::Pen => "Click to add points · Enter to finish",
                Tool::Hand => "Drag to pan",
                Tool::Text => "Click to type · Drag to set the width",
                Tool::Move => "Space-drag to pan · Ctrl+wheel to zoom",
                _ => "Drag to draw · Shift keeps it square",
            }
        }
    };

    view! {
        row(class = "vc-status", a11y:role = {Role::Status}) {
            text(class = "vc-status__tool") {{move || studio.tool.get().label()}}
            box(class = "vc-status__divider")
            text(class = "vc-status__label") {"X"}
            text(class = "vc-status__coord vc-status__x") {{coord(|p| p.0)}}
            text(class = "vc-status__label") {"Y"}
            text(class = "vc-status__coord vc-status__y") {{coord(|p| p.1)}}
            box(class = "vc-status__divider")
            text(class = "vc-status__label") {"Size"}
            text(class = "vc-status__size") {{move || size()}}
            text(class = "vc-status__count") {{move || count()}}
            text(class = "vc-status__hint") {{move || hint()}}
            box(class = "vc-status__divider")
            text(class = "vc-status__zoom") {{move || studio.camera.get().percent()}}
        }
    }
}
