use zgui::prelude::*;
use zgui::{component, view};

use super::frame_label::FrameLabelProps;
use super::shape::Kind;
use super::studio::Studio;
use super::tree;

/// The name over each frame on the page. A press on it picks the frame itself, where a press
/// on the frame's empty space starts a rubber band.
#[component]
pub fn FrameLabels(studio: Studio) -> impl IntoView {
    let frames = Memo::new(move |_| {
        studio.shapes.with(|s| {
            tree::children(s, None)
                .filter(|s| s.kind == Kind::Frame)
                .map(|s| s.id)
                .collect::<Vec<u32>>()
        })
    });
    view! {
        for id in move || frames.get(), key = |id: &u32| *id {
            FrameLabel(studio = studio, id = id)
        }
    }
}
