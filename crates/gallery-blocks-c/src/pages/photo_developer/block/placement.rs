//! Where the photo goes in the viewer. The viewer is measured, and from its size, the crop, the
//! zoom and the point the view is centred on, this works out two boxes in CSS pixels: the
//! *frame*, the part of the viewer the photo shows through, and the *sheet*, the whole
//! uncropped photo, placed inside the frame so that only the crop shows.

use super::data::PREVIEW;
use super::edit::Crop;
use super::modes::Zoom;

/// The space left around the photo when it is fitted.
const MARGIN: f64 = 24.0;

#[derive(Copy, Clone, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn px(v: f64) -> Option<String> {
        Some(format!("{v:.2}px"))
    }
}

#[derive(Copy, Clone, PartialEq, Debug, Default)]
pub struct Placement {
    /// Relative to the viewer.
    pub frame: Rect,
    /// Relative to the frame.
    pub sheet: Rect,
    /// CSS pixels per preview pixel.
    pub scale: f64,
    /// The part of the photo in view, as fractions of the whole photo.
    pub visible: Rect,
}

pub fn place(view: (f64, f64), crop: Crop, zoom: Zoom, focus: (f64, f64)) -> Placement {
    let (pw, ph) = PREVIEW;
    let (vw, vh) = view;
    if vw <= 1.0 || vh <= 1.0 {
        return Placement::default();
    }
    let (rw, rh) = (crop.w * pw, crop.h * ph);
    let fit = ((vw - 2.0 * MARGIN) / rw)
        .min((vh - 2.0 * MARGIN) / rh)
        .max(0.01);
    let scale = match zoom {
        Zoom::Fit => fit,
        Zoom::Actual => 1.0,
    };
    let (cw, ch) = (rw * scale, rh * scale);
    let (fw, fh) = (cw.min(vw), ch.min(vh));
    let frame = Rect {
        x: (vw - fw) / 2.0,
        y: (vh - fh) / 2.0,
        w: fw,
        h: fh,
    };
    // How far into the crop the frame looks, kept inside it.
    let ox = (focus.0 * cw - fw / 2.0).clamp(0.0, cw - fw);
    let oy = (focus.1 * ch - fh / 2.0).clamp(0.0, ch - fh);
    let sheet = Rect {
        x: -(crop.x * pw * scale) - ox,
        y: -(crop.y * ph * scale) - oy,
        w: pw * scale,
        h: ph * scale,
    };
    let visible = Rect {
        x: crop.x + ox / (pw * scale),
        y: crop.y + oy / (ph * scale),
        w: fw / (pw * scale),
        h: fh / (ph * scale),
    };
    Placement {
        frame,
        sheet,
        scale,
        visible,
    }
}

/// The centre a pan should move to, clamped so the frame stays on the crop: a drag past the
/// edge does not wind up slack that has to be dragged back first.
pub fn clamp_focus(placement: &Placement, crop: Crop, focus: (f64, f64)) -> (f64, f64) {
    let (pw, ph) = PREVIEW;
    let (cw, ch) = (crop.w * pw * placement.scale, crop.h * ph * placement.scale);
    let half = |frame: f64, content: f64| {
        if content <= 0.0 {
            0.5
        } else {
            (frame / content / 2.0).min(0.5)
        }
    };
    let (hx, hy) = (half(placement.frame.w, cw), half(placement.frame.h, ch));
    (focus.0.clamp(hx, 1.0 - hx), focus.1.clamp(hy, 1.0 - hy))
}
