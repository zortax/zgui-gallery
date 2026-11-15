use zgui::prelude::*;
use zgui::{component, view};

use super::color::Hsv;
use super::lab::Lab;
use super::paint::Paint;
use super::pointer::{arrow_step, fraction};

/// The saturation and brightness plane of the current hue. Saturation runs left to right and
/// brightness bottom to top; pressing anywhere moves the handle there and dragging keeps it
/// under the pointer, even outside the plane, because the plane captures the pointer.
#[component]
pub fn ColorPlane(lab: Lab) -> impl IntoView {
    let node = NodeRef::new();
    let dragging = RwSignal::new_local(false);
    let hsv = move || lab.paint.get().hsv;

    let set_from = move |at: (f32, f32)| {
        if let Some((x, y)) = fraction(node, at) {
            let hsv = lab.paint.get_untracked().hsv;
            lab.set_hsv(Hsv {
                s: x,
                v: 1.0 - y,
                ..hsv
            });
        }
    };
    // What the pointer is over, for the status line. Nothing is set while dragging, because
    // then the handle is under the pointer and the colour itself is the answer.
    let hover_from = move |at: (f32, f32)| {
        let h = lab.paint.get_untracked().hsv.h;
        let under =
            fraction(node, at).map(|(s, y)| Paint::new(Hsv { h, s, v: 1.0 - y }.to_rgb(), 1.0));
        lab.hover.set(under);
    };
    let handle_x = move || Some(format!("{:.3}%", hsv().s * 100.0));
    let handle_y = move || Some(format!("{:.3}%", (1.0 - hsv().v) * 100.0));
    let solid = move || {
        Some(
            Paint {
                alpha: 1.0,
                ..lab.paint.get()
            }
            .css(),
        )
    };

    view! {
        box(
            node_ref = node,
            class = "lab-plane",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Slider},
            a11y:label = "Saturation and brightness",
            a11y:state_description = move || {
                format!("saturation {:.0}%, brightness {:.0}%", hsv().s * 100.0, hsv().v * 100.0)
            },
            style:background-color = move || {
                Some(Paint::new(Hsv { h: hsv().h, s: 1.0, v: 1.0 }.to_rgb(), 1.0).css())
            },
            attr:data-dragging = move || dragging.get().then(|| "true".to_owned()),
            on:pointer_down = move |ev| {
                if !ev.primary {
                    return;
                }
                ev.capture_pointer();
                dragging.set(true);
                lab.hover.set(None);
                set_from((ev.position.x.0, ev.position.y.0));
                node.focus();
            },
            on:pointer_move = move |ev| {
                let at = (ev.position.x.0, ev.position.y.0);
                if dragging.get_untracked() {
                    set_from(at);
                } else {
                    hover_from(at);
                }
            },
            on:pointer_up = move |ev| {
                if dragging.get_untracked() {
                    ev.release_pointer();
                    dragging.set(false);
                    lab.commit();
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                dragging.set(false);
            },
            on:pointer_leave = move |_| lab.hover.set(None),
            on:key_down = move |ev| {
                let Some((dx, dy)) = arrow_step(&ev.key, ev.modifiers) else { return };
                ev.prevent_default();
                ev.stop_propagation();
                let hsv = lab.paint.get_untracked().hsv;
                lab.set_hsv(Hsv {
                    s: (hsv.s + dx / 100.0).clamp(0.0, 1.0),
                    v: (hsv.v + dy / 100.0).clamp(0.0, 1.0),
                    ..hsv
                });
                lab.commit();
            }
        ) {
            box(class = "lab-plane__white")
            box(class = "lab-plane__black")
            box(
                class = "lab-plane__handle",
                style:left = handle_x,
                style:top = handle_y,
                style:background-color = solid
            )
            // While dragging, the code floats beside the handle. It is an overlay, so showing
            // it moves nothing.
            box(
                class = "lab-plane__readout",
                style:left = handle_x,
                style:top = handle_y,
                attr:data-below = move || (hsv().v > 0.8).then(|| "true".to_owned()),
                a11y:hidden = true
            ) {
                text {{move || lab.paint.get().to_hex()}}
            }
        }
    }
}
