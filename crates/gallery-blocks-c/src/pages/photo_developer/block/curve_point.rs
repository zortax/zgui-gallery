use zgui::prelude::*;
use zgui::{component, view};

use super::curve::{INPUTS, NAMES};
use super::darkroom::Darkroom;
use super::pointer::{arrow_steps, fraction};

/// One point of the tone curve. It moves up and down only, between its neighbours; the pointer
/// is captured for the drag, the arrow keys nudge it and a double-click puts it back on the
/// diagonal.
#[component]
pub fn CurvePoint(
    room: Darkroom,
    plot: NodeRef,
    index: usize,
    active: RwSignal<Option<usize>, LocalStorage>,
) -> impl IntoView {
    let node = NodeRef::new();
    let dragging = RwSignal::new_local(false);
    let y = move || room.edit().curve.0[index];
    let set = move |to: f64| room.update(|edit| edit.curve = edit.curve.with_point(index, to));

    view! {
        control(
            node_ref = node,
            class = "pd-curve__point",
            tabindex = Focus::Sequential,
            style:left = format!("{:.1}%", INPUTS[index] * 100.0),
            style:top = move || Some(format!("{:.3}%", (1.0 - y()) * 100.0)),
            attr:data-active = move || (active.get() == Some(index)).then(|| "true".to_owned()),
            attr:data-dragging = move || dragging.get().then(|| "true".to_owned()),
            a11y:role = {Role::Slider},
            a11y:label = NAMES[index],
            a11y:numeric_value = move || (y() * 255.0).round(),
            on:pointer_enter = move |_| active.set(Some(index)),
            on:pointer_leave = move |_| {
                if !dragging.get_untracked() {
                    active.set(None);
                }
            },
            on:pointer_down = move |ev| {
                if !ev.primary {
                    return;
                }
                ev.capture_pointer();
                dragging.set(true);
                active.set(Some(index));
                node.focus();
            },
            on:pointer_move = move |ev| {
                if !dragging.get_untracked() {
                    return;
                }
                if let Some((_, fy)) = fraction(plot, (ev.position.x.0, ev.position.y.0)) {
                    set(1.0 - fy);
                }
            },
            on:pointer_up = move |ev| {
                if dragging.get_untracked() {
                    ev.release_pointer();
                    dragging.set(false);
                    room.commit();
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                dragging.set(false);
            },
            on:double_click = move |_| {
                set(INPUTS[index]);
                room.commit();
            },
            on:focus_in = move |_| active.set(Some(index)),
            on:focus_out = move |_| active.set(None),
            on:key_down = move |ev| {
                let Some(steps) = arrow_steps(&ev.key, ev.modifiers) else { return };
                ev.prevent_default();
                ev.stop_propagation();
                set(y() + steps / 255.0);
                room.commit();
            }
        )
    }
}
