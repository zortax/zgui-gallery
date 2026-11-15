use zgui::prelude::*;
use zgui::{component, view};

use super::editor::Editor;
use super::pointer::{flag, local};

/// The timeline's horizontal scroll bar. The lanes scroll by a transform rather than by
/// overflow, so the bar is the editor's own: always there, as tall in every state, with a
/// thumb as wide as the view is of the whole timeline.
#[component]
pub fn Scrollbar(editor: Editor) -> impl IntoView {
    let node = NodeRef::new();
    // Where a thumb drag started, and the scroll then.
    let grab = StoredValue::new_local(None::<(f64, f64)>);
    let dragging = RwSignal::new_local(false);
    let thumb = move || {
        let extent = editor.extent().max(1.0);
        let width = editor.width.get();
        let view = editor.view.get();
        let size = (width / extent * width).max(24.0).min(width.max(24.0));
        let left = view.scroll / extent * width;
        (left.min(width - size).max(0.0), size)
    };
    view! {
        box(
            node_ref = node,
            class = "vt-scrollbar",
            a11y:hidden = true,
            on:pointer_down = move |ev| {
                if ev.button != Some(PointerButton::Primary) {
                    return;
                }
                let Some((x, _)) = local(node, ev.position) else { return };
                let (left, size) = thumb();
                if !(left..left + size).contains(&x) {
                    // A press beside the thumb pages towards it.
                    let page = editor.width.get_untracked() * 0.9;
                    editor.scroll_by(if x < left { -page } else { page });
                    return;
                }
                ev.capture_pointer();
                grab.set_value(Some((x, editor.view.get_untracked().scroll)));
                dragging.set(true);
            },
            on:pointer_move = move |ev| {
                let Some((x0, scroll)) = grab.get_value() else { return };
                let Some((x, _)) = local(node, ev.position) else { return };
                let ratio = editor.extent() / editor.width.get_untracked().max(1.0);
                editor.scroll_to(scroll + (x - x0) * ratio);
            },
            on:pointer_up = move |ev| {
                ev.release_pointer();
                grab.set_value(None);
                dragging.set(false);
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                grab.set_value(None);
                dragging.set(false);
            }
        ) {
            box(
                class = "vt-scrollbar__thumb",
                attr:data-dragging = move || flag(dragging.get()),
                style:transform = move || Some(format!("translateX({}px)", thumb().0)),
                style:width = move || Some(format!("{}px", thumb().1))
            )
        }
    }
}
