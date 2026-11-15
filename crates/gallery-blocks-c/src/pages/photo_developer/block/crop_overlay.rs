use zgui::prelude::*;
use zgui::{component, view};

use super::crop_handle::{Corner, CropHandleProps};
use super::darkroom::Darkroom;
use super::edit::Crop;
use super::pointer::fraction;

/// The crop, drawn over the whole photo: the kept part is a rectangle whose shadow darkens the
/// rest, with rule-of-thirds guides and a handle at each corner. Dragging inside moves it.
/// It is an overlay inside the frame, so entering crop mode lays nothing out again.
#[component]
pub fn CropOverlay(room: Darkroom, frame: NodeRef) -> impl IntoView {
    // Where a move started, in frame fractions, and the crop then.
    let grab = StoredValue::new_local(None::<((f64, f64), Crop)>);
    let moving = RwSignal::new_local(false);
    let crop = move || room.edit().crop;
    let pct = |v: f64| Some(format!("{:.3}%", v * 100.0));

    view! {
        box(
            class = "pd-crop",
            attr:data-shown = move || room.cropping.get().then(|| "true".to_owned())
        ) {
            control(
                class = "pd-crop__rect",
                attr:data-moving = move || moving.get().then(|| "true".to_owned()),
                style:left = move || pct(crop().x),
                style:top = move || pct(crop().y),
                style:width = move || pct(crop().w),
                style:height = move || pct(crop().h),
                a11y:label = "Crop area",
                on:pointer_down = move |ev| {
                    if !ev.primary {
                        return;
                    }
                    let Some(at) = fraction(frame, (ev.position.x.0, ev.position.y.0)) else {
                        return;
                    };
                    ev.stop_propagation();
                    ev.capture_pointer();
                    grab.set_value(Some((at, room.edit_untracked().crop)));
                    moving.set(true);
                },
                on:pointer_move = move |ev| {
                    let Some(((x0, y0), start)) = grab.get_value() else { return };
                    let Some((x, y)) = fraction(frame, (ev.position.x.0, ev.position.y.0)) else {
                        return;
                    };
                    room.set_crop(Crop {
                        x: (start.x + x - x0).clamp(0.0, 1.0 - start.w),
                        y: (start.y + y - y0).clamp(0.0, 1.0 - start.h),
                        ..start
                    });
                },
                on:pointer_up = move |ev| {
                    if grab.get_value().is_some() {
                        ev.release_pointer();
                        grab.set_value(None);
                        moving.set(false);
                        room.commit();
                    }
                },
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    grab.set_value(None);
                    moving.set(false);
                }
            ) {
                box(class = "pd-crop__third pd-crop__third--v1")
                box(class = "pd-crop__third pd-crop__third--v2")
                box(class = "pd-crop__third pd-crop__third--h1")
                box(class = "pd-crop__third pd-crop__third--h2")
                CropHandle(room = room, frame = frame, corner = Corner::TopLeft)
                CropHandle(room = room, frame = frame, corner = Corner::TopRight)
                CropHandle(room = room, frame = frame, corner = Corner::BottomLeft)
                CropHandle(room = room, frame = frame, corner = Corner::BottomRight)
            }
        }
    }
}
