use zgui::prelude::*;
use zgui::{component, view};

use super::pointer::local;
use super::resize::Resize;
use super::studio::{Drag, Studio};

/// The name of a handle's side, for its cursor and its place on the box.
fn side_key((hx, hy): (f64, f64)) -> &'static str {
    match (hx as i8, hy as i8) {
        (-1, -1) => "nw",
        (0, -1) => "n",
        (1, -1) => "ne",
        (1, 0) => "e",
        (1, 1) => "se",
        (0, 1) => "s",
        (-1, 1) => "sw",
        _ => "w",
    }
}

/// One resize handle. It captures the pointer, so the drag goes on past the canvas's edge;
/// Shift keeps the proportions from a corner and Ctrl lets go of the guides.
#[component]
pub fn Handle(studio: Studio, stage: NodeRef, side: (f64, f64)) -> impl IntoView {
    let resize = StoredValue::new_local(None::<Resize>);
    let end = move || {
        resize.set_value(None);
        studio.drag.set(None);
        studio.guides.set(Vec::new());
    };
    view! {
        control(
            class = "vc-handle",
            attr:data-side = side_key(side),
            a11y:hidden = true,
            on:pointer_down = move |ev| {
                if !ev.primary {
                    return;
                }
                ev.stop_propagation();
                ev.capture_pointer();
                resize.set_value(Resize::begin(studio, side));
                studio.drag.set(Some(Drag::Resize));
            },
            on:pointer_move = move |ev| {
                let Some(at) = local(stage, ev.position) else { return };
                let world = studio.camera.get_untracked().to_world(at);
                studio.cursor.set(Some(world));
                resize.with_value(|r| {
                    if let Some(r) = r {
                        r.update(studio, world, ev.modifiers.shift(), ev.modifiers.control());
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
