use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::developed::DevelopedProps;
use super::modes::Zoom;
use super::placement::{clamp_focus, place};
use super::pointer::fraction;

/// The whole photo, small, with a box around the part the viewer shows. Pressing it zooms to
/// 100% there, and dragging moves the view.
#[component]
pub fn Navigator(room: Darkroom) -> impl IntoView {
    let node = NodeRef::new();
    let dragging = RwSignal::new_local(false);
    let visible = move || room.placement.get().visible;
    let pct = |v: f64| Some(format!("{:.3}%", v * 100.0));
    let partial = move || {
        let v = visible();
        (v.w < 0.999 || v.h < 0.999).then(|| "true".to_owned())
    };
    let look_at = move |x: f32, y: f32| {
        let Some((nx, ny)) = fraction(node, (x, y)) else {
            return;
        };
        let crop = room.edit_untracked().crop;
        let at = ((nx - crop.x) / crop.w, (ny - crop.y) / crop.h);
        let actual = place(room.viewport.get_untracked(), crop, Zoom::Actual, at);
        room.zoom.set(Zoom::Actual);
        room.focus.set(clamp_focus(&actual, crop, at));
    };
    let zoom_text = move || match room.zoom.get() {
        Zoom::Fit => "Fit",
        Zoom::Actual => "100%",
    };

    view! {
        column(class = "pd-navigator") {
            row(class = "pd-pane-head") {
                text(class = "pd-pane-head__title") {"Navigator"}
                text(class = "pd-pane-head__meta") {{move || zoom_text()}}
            }
            box(
                node_ref = node,
                class = "pd-navigator__view",
                attr:data-disabled = move || room.cropping.get().then(|| "true".to_owned()),
                on:pointer_down = move |ev| {
                    if !ev.primary || room.cropping.get_untracked() {
                        return;
                    }
                    ev.capture_pointer();
                    dragging.set(true);
                    look_at(ev.position.x.0, ev.position.y.0);
                },
                on:pointer_move = move |ev| {
                    if dragging.get_untracked() {
                        look_at(ev.position.x.0, ev.position.y.0);
                    }
                },
                on:pointer_up = move |ev| {
                    if dragging.get_untracked() {
                        ev.release_pointer();
                        dragging.set(false);
                    }
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    dragging.set(false);
                }
            ) {
                Developed(
                    src = Signal::derive_local(move || room.photo().thumb),
                    look = Signal::derive_local(move || room.look.get()),
                    scale = Signal::stored_local(0.15)
                )
                box(
                    class = "pd-navigator__visible",
                    attr:data-shown = partial,
                    style:left = move || pct(visible().x),
                    style:top = move || pct(visible().y),
                    style:width = move || pct(visible().w),
                    style:height = move || pct(visible().h)
                )
            }
        }
    }
}
