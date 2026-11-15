use zgui::prelude::*;
use zgui::{component, view};

use super::pointer::flag;
use super::sprite::index;
use super::studio::Studio;

/// The line along the bottom: the tool, the pixel under the pointer and its colour, the
/// selection's size, the frame and the zoom. Every value sits in a slot of fixed width with
/// tabular figures, so a changing number never nudges its neighbours.
#[component]
pub fn StatusBar(studio: Studio) -> impl IntoView {
    let coord = move |pick: fn((i32, i32)) -> i32| {
        move || {
            studio
                .cursor
                .get()
                .map_or_else(|| "–".to_owned(), |p| format!("{:02}", pick(p)))
        }
    };
    // The colour on top under the pointer, through every visible layer.
    let under = move || {
        let (x, y) = studio.cursor.get()?;
        let at = index(x, y)?;
        let frame = studio.frame.get();
        let ink = studio.sprite.with(|s| s.ink_at(frame, at))?;
        Some(studio.colour(ink))
    };
    let selection = move || {
        studio
            .selection_size()
            .map_or_else(|| "–".to_owned(), |(w, h)| format!("{w} × {h}"))
    };
    let frame = move || {
        format!(
            "{}/{}",
            studio.frame.get() + 1,
            studio.frames.with(Vec::len)
        )
    };
    let hint = move || {
        if studio.spacebar.get() {
            "Drag to pan"
        } else {
            studio.effective_tool().hint()
        }
    };

    view! {
        row(class = "ps-status", a11y:role = {Role::Status}) {
            text(class = "ps-status__tool") {{move || studio.effective_tool().label()}}
            box(class = "ps-status__divider")
            text(class = "ps-status__label") {"X"}
            text(class = "ps-status__coord ps-status__x") {{coord(|p| p.0)}}
            text(class = "ps-status__label") {"Y"}
            text(class = "ps-status__coord ps-status__y") {{coord(|p| p.1)}}
            box(class = "ps-status__divider")
            box(
                class = "ps-status__chip",
                attr:data-clear = move || flag(under().is_none()),
                style:background-color = move || under().map(|c| c.css())
            )
            text(class = "ps-status__hex") {{move || under().map_or_else(|| "Clear".to_owned(), |c| c.hex())}}
            box(class = "ps-status__divider")
            text(class = "ps-status__label") {"Selection"}
            text(class = "ps-status__selection") {{move || selection()}}
            box(class = "ps-status__divider")
            text(class = "ps-status__label") {"Frame"}
            text(class = "ps-status__frame") {{move || frame()}}
            box(class = "ps-status__divider")
            text(class = "ps-status__zoom") {{move || studio.camera.get().percent()}}
            text(class = "ps-status__hint") {{move || hint()}}
        }
    }
}
