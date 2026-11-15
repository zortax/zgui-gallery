use zgui::prelude::*;
use zgui::{component, view};

use super::brush_cursor::BrushCursorProps;
use super::gesture::{self, Gesture};
use super::pixel_grid::PixelGridProps;
use super::pointer::{flag, local, wheel_pixels};
use super::selection_ants::SelectionAntsProps;
use super::sprite::SIZE;
use super::sprite_canvas::SpriteCanvasProps;
use super::studio::{Drag, Studio};
use super::tool::Tool;

/// The canvas area. The sprite sits on it at a whole-number zoom, placed by the camera's
/// `transform`, with the selection's ants and the brush outline over it.
///
/// The stage owns every gesture: it captures the pointer on a press, so a stroke continues
/// past its edge, and releases the capture itself on the way up. Each move reads the pointer
/// samples folded into it, so a fast stroke is drawn through every point the pointer passed.
/// The wheel zooms around the pointer.
#[component]
pub fn Stage(studio: Studio, node: NodeRef) -> impl IntoView {
    let gesture = StoredValue::new_local(None::<Gesture>);
    // Wheel travel not yet turned into a zoom step, so a trackpad zooms as a mouse does.
    let wheel = StoredValue::new_local(0.0_f64);

    let cursor = move || {
        let held = studio.spacebar.get();
        let value = match studio.drag.get() {
            Some(Drag::Pan) => "grabbing",
            Some(Drag::Move) => "move",
            _ if held => "grab",
            _ if studio.effective_tool() == Tool::Eyedropper => "eyedropper",
            _ => "crosshair",
        };
        Some(value.to_owned())
    };
    // The pixel under the pointer, written only when it changes.
    let hover = move |at: (f64, f64)| {
        let (x, y) = studio.camera.get_untracked().to_pixel(at);
        let on = (0..SIZE as i32).contains(&x) && (0..SIZE as i32).contains(&y);
        Studio::put(studio.cursor, on.then_some((x, y)));
    };
    let end = move || {
        if let Some(g) = gesture.write_value().take() {
            gesture::release(studio, g);
        }
        Studio::put(studio.drag, None);
    };
    let place = move || {
        let c = studio.camera.get();
        Some(format!("translate({}px, {}px)", c.x, c.y))
    };
    let side = move || Some(format!("{}px", studio.camera.get().side()));

    view! {
        box(
            node_ref = node,
            class = "ps-stage",
            tabindex = Focus::Sequential,
            a11y:label = "Canvas",
            attr:data-cursor = cursor,
            on:pointer_down = move |ev| {
                let Some(button) = ev.button else { return };
                let usable = matches!(
                    button,
                    PointerButton::Primary | PointerButton::Secondary | PointerButton::Middle
                );
                if !ev.primary || !usable || gesture.with_value(Option::is_some) {
                    return;
                }
                let Some(at) = local(node, ev.position) else { return };
                node.focus();
                ev.capture_pointer();
                ev.prevent_default();
                let alt = ev.modifiers.alt() || studio.alt.get_untracked();
                let started = gesture::press(studio, at, button, alt);
                studio.drag.set(started.as_ref().and_then(Gesture::drag));
                gesture.set_value(started);
            },
            on:pointer_move = move |ev| {
                let Some(at) = local(node, ev.position) else { return };
                hover(at);
                // Alt can come up outside the window; the pointer's modifiers say how it is now.
                Studio::put(studio.alt, ev.modifiers.alt());
                if gesture.with_value(Option::is_none) {
                    return;
                }
                let mut path: Vec<(f64, f64)> = ev
                    .coalesced()
                    .iter()
                    .filter_map(|sample| local(node, sample.position))
                    .collect();
                path.push(at);
                if let Some(g) = gesture.write_value().as_mut() {
                    gesture::drag(studio, g, &path, ev.modifiers.shift());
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
                    Studio::put(studio.cursor, None);
                }
            },
            on:wheel = move |ev| {
                let Some(at) = local(node, ev.position) else { return };
                ev.prevent_default();
                ev.stop_propagation();
                let mut travel = wheel.get_value() + wheel_pixels(ev.delta);
                while travel.abs() >= 40.0 {
                    studio.zoom_step(travel < 0.0, Some(at));
                    travel -= 40.0 * travel.signum();
                }
                wheel.set_value(travel);
                hover(at);
            }
        ) {
            box(
                class = "ps-world",
                style:transform = place,
                style:width = side,
                style:height = side
            ) {
                SpriteCanvas(studio = studio)
                PixelGrid()
                SelectionAnts(studio = studio)
                BrushCursor(studio = studio, mirrored = false)
                BrushCursor(studio = studio, mirrored = true)
            }
            box(
                class = "ps-mirror-axis",
                attr:data-shown = move || flag(studio.mirror.get()),
                style:transform = move || {
                    let c = studio.camera.get();
                    Some(format!("translate({}px, {}px)", c.x + c.side() / 2.0, c.y))
                },
                style:height = side,
                a11y:hidden = true
            )
            // Why the last press drew nothing. It floats over the canvas and fades out.
            box(
                class = "ps-notice",
                attr:data-shown = move || flag(studio.notice_shown.get()),
                a11y:role = {Role::Status}
            ) {
                text {{move || studio.notice.get()}}
            }
        }
    }
}
