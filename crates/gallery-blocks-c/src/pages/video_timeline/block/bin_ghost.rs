use zgui::prelude::*;
use zgui::{component, view};

use super::data::MEDIA;
use super::editor::Editor;
use super::pointer::flag;
use super::thumb::ThumbProps;

/// The source following the pointer while it is dragged from the bin. It floats over the whole
/// editor and says what a release would do.
#[component]
pub fn BinGhost(editor: Editor) -> impl IntoView {
    // Beside the pointer, on its left near the editor's right edge so it is never cut off.
    let ghost = NodeRef::new();
    let ghost_size = ghost.observe_content_size();
    let room = editor.root.observe_content_size();
    let place = move || {
        let scale = f64::from(editor.root.scale().max(0.01));
        let width = f64::from(ghost_size.get().width.0) / scale;
        let right = f64::from(room.get().width.0) / scale;
        editor.bin_drag.with(|d| {
            d.map(|d| {
                let x = if d.x + 14.0 + width > right {
                    d.x - 14.0 - width
                } else {
                    d.x + 14.0
                };
                format!("translate({x}px, {}px)", d.y + 10.0)
            })
        })
    };
    // The source alone, so the poster is built once per drag rather than once per move.
    let media = Memo::new(move |_| editor.bin_drag.with(|d| d.map(|d| d.media)));
    let hint = move || {
        editor.bin_drag.with(|d| match d.and_then(|d| d.landing) {
            Some(l) if l.insert => format!("Insert on {}, pushing clips right", l.track.code()),
            Some(l) => format!("Overwrite on {} · Shift inserts", l.track.code()),
            None => "Drop on a matching track".to_owned(),
        })
    };
    view! {
        if move || media.get().is_some() {
            row(
                node_ref = ghost,
                class = "vt-ghost",
                style:transform = place,
                attr:data-landing = move || {
                    flag(editor.bin_drag.with(|d| d.is_some_and(|d| d.landing.is_some())))
                },
                a11y:hidden = true
            ) {
                {move || {
                    media
                        .get()
                        .map(|media| view! { Thumb(media = media, class = "vt-ghost__thumb") }.into_view())
                }}
                column(class = "vt-ghost__text") {
                    text(class = "vt-ghost__name") {
                        {move || media.get().map(|m| MEDIA[m].name)}
                    }
                    text(class = "vt-ghost__hint") {{move || hint()}}
                }
            }
        } else {}
    }
}
