use zgui::prelude::*;
use zgui::{component, view};

use super::placed::px;
use super::studio::{Press, Studio};

/// One frame's name, placed over the frame's top-left corner in screen pixels.
#[component]
pub fn FrameLabel(studio: Studio, id: u32) -> impl IntoView {
    let shape = Memo::new(move |_| studio.shape(id));
    let spot = move || {
        let camera = studio.camera.get();
        shape.with(|s| s.as_ref().map(|s| camera.screen_rect(s.rect)))
    };
    view! {
        box(
            class = "vc-frame-label",
            attr:data-selected = move || studio.is_selected(id).then(|| "true".to_owned()),
            style:left = move || spot().and_then(|r| px(r.x)),
            style:top = move || spot().and_then(|r| px(r.y)),
            style:max-width = move || spot().and_then(|r| px(r.w.max(24.0))),
            style:visibility = move || shape.with(|s| s.as_ref().is_some_and(|s| !s.visible)).then(|| "hidden".to_owned()),
            on:pointer_down = move |_| studio.pressed.set_value(Some(Press { id, label: true })),
            on:pointer_enter = move |_| studio.hover.set(Some(id)),
            on:pointer_leave = move |_| {
                if studio.hover.get_untracked() == Some(id) {
                    studio.hover.set(None);
                }
            }
        ) {
            text(class = "vc-frame-label__name") {{move || {
                shape.with(|s| s.as_ref().map(|s| s.name.clone()).unwrap_or_default())
            }}}
        }
    }
}
