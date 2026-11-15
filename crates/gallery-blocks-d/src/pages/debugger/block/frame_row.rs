use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::session::Session;
use super::trace::Frame;

/// The height of one call-stack row, in CSS pixels.
pub const FRAME_ROW: f32 = 24.0;

/// One frame: the function, and where in which file it stands. A frame in the standard library
/// has no source and reads dimmer; the innermost frame with source carries the arrow.
#[component]
pub fn FrameRow(session: Session, frames: Memo<Vec<Frame>>, call: u32) -> impl IntoView {
    let found = Memo::new(move |_| {
        frames.with(|f| {
            f.iter()
                .enumerate()
                .find(|(_, frame)| frame.call == call)
                .map(|(i, frame)| (i, frame.clone()))
        })
    });
    let index = move || found.with(|f| f.as_ref().map_or(0, |(i, _)| *i));
    let frame = move || found.with(|f| f.as_ref().map(|(_, f)| f.clone()));
    let place = move || Some(format!("translateY({}px)", index() as f32 * FRAME_ROW));
    let selected = move || session.frame.get() == index();
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let current = move || {
        let top = frames.with(|f| f.iter().position(|f| f.at.is_some()));
        top == Some(index())
    };
    let library = move || frame().is_some_and(|f| f.at.is_none());

    let node = NodeRef::new();
    let named = RenderEffect::new(move |_| session.mark_stack_row(node, selected()));
    on_cleanup_local(move || {
        drop(named);
        session.mark_stack_row(node, false);
    });
    let func = move || frame().map(|f| f.func.to_owned()).unwrap_or_default();
    let module = move || frame().map(|f| f.module.to_owned()).unwrap_or_default();
    let place_text = move || frame().map(|f| f.place()).unwrap_or_default();

    view! {
        row(
            node_ref = node,
            class = "dbg-row dbg-frame",
            style:transform = place,
            attr:data-selected = move || on(selected()),
            attr:data-current = move || on(current()),
            attr:data-library = move || on(library()),
            a11y:role = {Role::ListBoxOption},
            a11y:label = move || format!("{}::{} at {}", module(), func(), place_text()),
            a11y:selected = move || selected(),
            on:pointer_down = move |_| session.select_frame(index())
        ) {
            box(class = "dbg-frame__mark") {
                Lucide(icon = lucide::ARROW_RIGHT, size = IconSize::Sm)
            }
            text(class = "dbg-frame__func") {{move || func()}}
            text(class = "dbg-frame__place") {{move || place_text()}}
        }
    }
}
