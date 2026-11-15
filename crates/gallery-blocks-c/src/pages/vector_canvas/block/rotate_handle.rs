use zgui::prelude::*;
use zgui::{component, view};

use super::pointer::local;
use super::rotate::Rotate;
use super::studio::{Drag, Studio};

/// The knob on a stalk above the selection. Dragging it around turns the selection about its
/// centre; Shift turns in 15° steps.
#[component]
pub fn RotateHandle(studio: Studio, stage: NodeRef) -> impl IntoView {
    let rotate = StoredValue::new_local(None::<Rotate>);
    let end = move || {
        rotate.set_value(None);
        studio.drag.set(None);
    };
    let world =
        move |position| local(stage, position).map(|at| studio.camera.get_untracked().to_world(at));
    view! {
        box(class = "vc-rotate") {
            box(class = "vc-rotate__stalk")
            control(
                class = "vc-rotate__knob",
                a11y:hidden = true,
                on:pointer_down = move |ev| {
                    if !ev.primary {
                        return;
                    }
                    let Some(at) = world(ev.position) else { return };
                    ev.stop_propagation();
                    ev.capture_pointer();
                    rotate.set_value(Rotate::begin(studio, at));
                    studio.drag.set(Some(Drag::Rotate));
                },
                on:pointer_move = move |ev| {
                    let Some(at) = world(ev.position) else { return };
                    rotate.with_value(|r| {
                        if let Some(r) = r {
                            r.update(studio, at, ev.modifiers.shift());
                        }
                    });
                },
                on:pointer_up = move |ev| {
                    ev.stop_propagation();
                    ev.release_pointer();
                    end();
                    studio.commit();
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    end();
                }
            )
        }
    }
}
