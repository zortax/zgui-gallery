use zgui::prelude::*;
use zgui::{component, view};

use super::gesture::{self, Gesture};
use super::overlay::OverlayProps;
use super::pointer::{local, wheel_pixels};
use super::press;
use super::studio::{Drag, Studio};
use super::tool::Tool;
use super::world::WorldProps;

/// The canvas itself: the world layer, drawn through the camera's transform, and over it the
/// screen-space overlay of selection handles, guides and labels.
///
/// The stage owns every gesture. It captures the pointer on a press, so a drag continues past
/// its edge, and it releases the capture on the way up. The wheel pans; with Ctrl it zooms
/// around the pointer.
#[component]
pub fn Stage(studio: Studio, node: NodeRef) -> impl IntoView {
    let gesture = StoredValue::new_local(None::<Gesture>);
    let cursor = move || {
        let held = studio.spacebar.get() || studio.tool.get() == Tool::Hand;
        let value = match studio.drag.get() {
            Some(Drag::Pan) => "grabbing",
            _ if held => "grab",
            _ => match studio.tool.get() {
                Tool::Move => "default",
                Tool::Text => "text",
                _ => "crosshair",
            },
        };
        Some(value.to_owned())
    };
    let end = move || {
        if let Some(g) = gesture.write_value().take() {
            gesture::release(studio, g);
        }
        studio.drag.set(None);
    };

    view! {
        box(
            node_ref = node,
            class = "vc-stage",
            tabindex = Focus::Sequential,
            a11y:label = "Canvas",
            attr:data-cursor = cursor,
            style:background-color = move || studio.page.get().map(|c| c.css()),
            on:pointer_down = move |ev| {
                // What the press landed on, recorded by that layer on its way up to here.
                let landed = studio.pressed.get_value();
                studio.pressed.set_value(None);
                let middle = ev.button == Some(PointerButton::Middle);
                if !ev.primary || !(middle || ev.button == Some(PointerButton::Primary)) {
                    return;
                }
                let Some(at) = local(node, ev.position) else { return };
                node.focus();
                ev.capture_pointer();
                let started = press::press(studio, at, landed, ev.modifiers, middle);
                studio.drag.set(started.as_ref().map(Gesture::drag));
                gesture.set_value(started);
            },
            on:pointer_move = move |ev| {
                let Some(at) = local(node, ev.position) else { return };
                studio.cursor.set(Some(studio.camera.get_untracked().to_world(at)));
                if let Some(g) = gesture.write_value().as_mut() {
                    gesture::drag(studio, g, at, ev.modifiers);
                }
            },
            on:pointer_up = move |ev| {
                ev.release_pointer();
                end();
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                end();
            },
            on:pointer_leave = move |_| {
                if gesture.with_value(Option::is_none) {
                    studio.cursor.set(None);
                }
            },
            on:wheel = move |ev| {
                let Some(at) = local(node, ev.position) else { return };
                let (dx, dy) = wheel_pixels(ev.delta);
                ev.prevent_default();
                ev.stop_propagation();
                if ev.modifiers.control() {
                    let zoom = studio.camera.get_untracked().zoom * (-dy / 300.0).exp();
                    studio.zoom_to(zoom, Some(at));
                } else if ev.modifiers.shift() {
                    studio.pan_by(-dy, -dx);
                } else {
                    studio.pan_by(-dx, -dy);
                }
            }
        ) {
            World(studio = studio)
            Overlay(studio = studio, stage = node)
        }
    }
}
