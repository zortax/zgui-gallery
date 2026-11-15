use zgui::prelude::*;
use zgui::{component, view};

use super::before_layer::BeforeLayerProps;
use super::crop_bar::CropBarProps;
use super::crop_overlay::CropOverlayProps;
use super::darkroom::Darkroom;
use super::data::PREVIEW;
use super::developed::DevelopedProps;
use super::modes::Zoom;
use super::placement::{Rect, clamp_focus};
use super::pointer::fraction;
use super::split_divider::SplitDividerProps;
use super::viewer_tags::ViewerTagsProps;

/// A press on the photo: where it started, what the view was centred on then, and whether it
/// has moved far enough to be a pan rather than a click.
#[derive(Copy, Clone)]
struct Grab {
    x: f32,
    y: f32,
    focus: (f64, f64),
    moved: bool,
}

/// The photo on a dark surround. A click zooms to 100% around the point clicked and another
/// fits it again; at 100% a drag pans. The original, the divider and the crop are overlays
/// inside the frame, so none of them moves anything else.
#[component]
pub fn Viewer(room: Darkroom, node: NodeRef) -> impl IntoView {
    let frame = NodeRef::new();
    let grab = StoredValue::new_local(None::<Grab>);
    let panning = RwSignal::new_local(false);
    let frame_px = move |pick: fn(Rect) -> f64| move || Rect::px(pick(room.placement.get().frame));
    let sheet_px = move |pick: fn(Rect) -> f64| move || Rect::px(pick(room.placement.get().sheet));

    let release = move |ev: &mut EventCx<'_, events::PointerUp>| {
        let Some(g) = grab.get_value() else { return };
        ev.release_pointer();
        grab.set_value(None);
        panning.set(false);
        if g.moved {
            return;
        }
        match room.zoom.get_untracked() {
            Zoom::Fit => {
                // The frame shows the whole crop when fitted, so where the click fell in the
                // frame is the point to centre on.
                let at = fraction(frame, (ev.position.x.0, ev.position.y.0)).unwrap_or((0.5, 0.5));
                room.zoom.set(Zoom::Actual);
                room.focus.set(at);
            }
            Zoom::Actual => room.zoom.set(Zoom::Fit),
        }
    };

    view! {
        box(
            node_ref = node,
            class = "pd-viewer",
            attr:data-zoom = move || Some(match room.zoom.get() {
                Zoom::Fit => "fit".to_owned(),
                Zoom::Actual => "actual".to_owned(),
            }),
            attr:data-panning = move || panning.get().then(|| "true".to_owned())
        ) {
            box(
                node_ref = frame,
                class = "pd-frame",
                style:left = frame_px(|r| r.x),
                style:top = frame_px(|r| r.y),
                style:width = frame_px(|r| r.w),
                style:height = frame_px(|r| r.h),
                on:pointer_down = move |ev| {
                    if !ev.primary || room.cropping.get_untracked() {
                        return;
                    }
                    ev.capture_pointer();
                    grab.set_value(Some(Grab {
                        x: ev.position.x.0,
                        y: ev.position.y.0,
                        focus: room.focus.get_untracked(),
                        moved: false,
                    }));
                },
                on:pointer_move = move |ev| {
                    let Some(mut g) = grab.get_value() else { return };
                    let (dx, dy) = (ev.position.x.0 - g.x, ev.position.y.0 - g.y);
                    if !g.moved && dx.hypot(dy) > 4.0 {
                        g.moved = true;
                        grab.set_value(Some(g));
                        panning.set(room.zoom.get_untracked() == Zoom::Actual);
                    }
                    if !g.moved || room.zoom.get_untracked() != Zoom::Actual {
                        return;
                    }
                    let placement = room.placement.get_untracked();
                    let crop = room.edit_untracked().crop;
                    let (cw, ch) = (
                        crop.w * PREVIEW.0 * placement.scale,
                        crop.h * PREVIEW.1 * placement.scale,
                    );
                    let to = (
                        g.focus.0 - f64::from(dx) / cw,
                        g.focus.1 - f64::from(dy) / ch,
                    );
                    room.focus.set(clamp_focus(&placement, crop, to));
                },
                on:pointer_up = release,
                on:pointer_cancel = move |ev| {
                    ev.release_pointer();
                    grab.set_value(None);
                    panning.set(false);
                }
            ) {
                box(
                    class = "pd-sheet",
                    style:left = sheet_px(|r| r.x),
                    style:top = sheet_px(|r| r.y),
                    style:width = sheet_px(|r| r.w),
                    style:height = sheet_px(|r| r.h)
                ) {
                    Developed(
                        src = Signal::derive_local(move || room.photo().image),
                        look = Signal::derive_local(move || room.look.get()),
                        scale = Signal::derive_local(move || room.placement.get().scale),
                        grain = true,
                        label = "The photo, developed"
                    )
                }
                BeforeLayer(room = room)
                SplitDivider(room = room, frame = frame)
                CropOverlay(room = room, frame = frame)
            }
            ViewerTags(room = room)
            CropBar(room = room)
        }
    }
}
