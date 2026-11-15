use zgui::prelude::*;
use zgui::{component, view};

use super::layer_row::CELL;
use super::pointer::flag;
use super::studio::Studio;

/// A frame's number above its column. The current frame's number is filled, and its column is
/// tinted in every row. It is placed by `transform` from the frame's index, so frames added or
/// removed before it slide it along.
#[component]
pub fn FrameHead(studio: Studio, id: u32) -> impl IntoView {
    let index = Memo::new(move |_| {
        studio
            .frames
            .with(|f| f.iter().position(|&f| f == id).unwrap_or(0))
    });
    let current = move || studio.frame.get() == index.get();
    let playing = move || studio.play.playing.get() && studio.shown_frame() == index.get();
    view! {
        control(
            class = "ps-frame-head",
            tabindex = Focus::Programmatic,
            attr:data-current = move || flag(current()),
            attr:data-playing = move || flag(playing()),
            style:transform = move || Some(format!("translateX({}px)", index.get() as f64 * CELL)),
            a11y:role = {Role::Button},
            a11y:label = move || format!("Frame {}", index.get() + 1),
            on:click = move |_| studio.go_to_frame(index.get_untracked())
        ) {
            text {{move || format!("{}", index.get() + 1)}}
        }
    }
}
