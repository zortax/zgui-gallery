use zgui::prelude::*;
use zgui::{component, view};

use super::apps::App;
use super::desktop::Desktop;
use super::geometry::{Edge, Rect};

/// The eight invisible strips and corners around a window that resize it. Each captures the
/// pointer on press, so the edge follows the pointer anywhere, and lets it go on release. The
/// application's minimum size holds, and no edge goes past the desktop's.
#[component]
pub fn ResizeHandles(desktop: Desktop, app: App) -> impl IntoView {
    let window = desktop.window(app);
    let handles = Edge::ALL
        .into_iter()
        .map(|edge| {
            let grab = StoredValue::new_local(None::<((f32, f32), Rect)>);
            view! {
                box(
                    class = "de-win__handle",
                    attr:data-edge = edge.id(),
                    a11y:hidden = true,
                    on:pointer_down = move |ev| {
                        if ev.button != Some(PointerButton::Primary) {
                            return;
                        }
                        ev.capture_pointer();
                        let from = desktop.local(ev.position);
                        grab.set_value(Some((from, window.loosen(desktop.size(), from.0))));
                    },
                    on:pointer_move = move |ev| {
                        if let Some((from, start)) = grab.get_value() {
                            // An edge goes no further than the screen's, however far the
                            // captured pointer goes.
                            let (w, h) = desktop.size();
                            let at = desktop.local(ev.position);
                            let at = (at.0.clamp(0.0, w), at.1.clamp(0.0, h));
                            window.resize_by(start, edge, at.0 - from.0, at.1 - from.1);
                        }
                    },
                    on:pointer_up = move |ev| {
                        if grab.get_value().is_some() {
                            ev.release_pointer();
                            grab.set_value(None);
                        }
                    },
                    on:pointer_cancel = move |ev| {
                        ev.release_pointer();
                        grab.set_value(None);
                    }
                )
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! { {handles} }
}
