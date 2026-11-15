use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::data::PREVIEW;
use super::edit::Crop;
use super::pointer::fraction;

/// The smallest crop, as a fraction of either side.
const MIN: f64 = 0.08;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    fn key(self) -> &'static str {
        match self {
            Corner::TopLeft => "tl",
            Corner::TopRight => "tr",
            Corner::BottomLeft => "bl",
            Corner::BottomRight => "br",
        }
    }

    /// The corner across from this one, which stays put while this one is dragged.
    fn anchor(self, crop: Crop) -> (f64, f64) {
        let (left, top, right, bottom) = (crop.x, crop.y, crop.x + crop.w, crop.y + crop.h);
        match self {
            Corner::TopLeft => (right, bottom),
            Corner::TopRight => (left, bottom),
            Corner::BottomLeft => (right, top),
            Corner::BottomRight => (left, top),
        }
    }
}

/// The crop spanned by a fixed corner and the pointer, held to `ratio` (width over height, in
/// pixels) when one is set, and kept inside the photo.
fn spanned((ax, ay): (f64, f64), (px, py): (f64, f64), ratio: Option<f64>) -> Crop {
    let (sx, sy) = (
        if px < ax { -1.0 } else { 1.0 },
        if py < ay { -1.0 } else { 1.0 },
    );
    let room_x = if sx < 0.0 { ax } else { 1.0 - ax };
    let room_y = if sy < 0.0 { ay } else { 1.0 - ay };
    let mut w = (px - ax).abs().clamp(MIN, room_x.max(MIN));
    let mut h = (py - ay).abs().clamp(MIN, room_y.max(MIN));
    if let Some(ratio) = ratio {
        // Height in photo fractions that gives the ratio for this width.
        let k = PREVIEW.0 / (PREVIEW.1 * ratio);
        h = w * k;
        if h > room_y {
            h = room_y;
            w = h / k;
        }
    }
    Crop {
        x: if sx < 0.0 { ax - w } else { ax },
        y: if sy < 0.0 { ay - h } else { ay },
        w,
        h,
    }
}

/// One corner of the crop. It captures the pointer, so the drag continues past the frame and
/// ends where the photo ends.
#[component]
pub fn CropHandle(room: Darkroom, frame: NodeRef, corner: Corner) -> impl IntoView {
    let anchor = StoredValue::new_local(None::<(f64, f64)>);
    view! {
        control(
            class = "pd-crop__handle",
            attr:data-corner = corner.key(),
            a11y:hidden = true,
            on:pointer_down = move |ev| {
                if !ev.primary {
                    return;
                }
                ev.stop_propagation();
                ev.capture_pointer();
                anchor.set_value(Some(corner.anchor(room.edit_untracked().crop)));
            },
            on:pointer_move = move |ev| {
                let Some(fixed) = anchor.get_value() else { return };
                let Some(at) = fraction(frame, (ev.position.x.0, ev.position.y.0)) else {
                    return;
                };
                room.set_crop(spanned(fixed, at, room.aspect.get_untracked().ratio()));
            },
            on:pointer_up = move |ev| {
                if anchor.get_value().is_some() {
                    ev.stop_propagation();
                    ev.release_pointer();
                    anchor.set_value(None);
                    room.commit();
                }
            },
            on:pointer_cancel = move |ev| {
                ev.release_pointer();
                anchor.set_value(None);
            }
        )
    }
}
