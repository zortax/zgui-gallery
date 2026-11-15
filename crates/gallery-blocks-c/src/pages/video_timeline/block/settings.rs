//! What the inspector's fields edit: each setting's limits and format, and a field's value and
//! setter for the selected clip.

use zgui::prelude::*;

use super::clip::{Clip, Fx};
use super::editor::Editor;
use super::scrub_field::Format;

pub const POSITION: Format = Format {
    decimals: 0,
    unit: "px",
    min: -1920.0,
    max: 1920.0,
    per_px: 2.0,
};
pub const ZOOM: Format = Format {
    decimals: 1,
    unit: "%",
    min: 10.0,
    max: 400.0,
    per_px: 0.5,
};
pub const ANGLE: Format = Format {
    decimals: 1,
    unit: "°",
    min: -180.0,
    max: 180.0,
    per_px: 0.5,
};
pub const OPACITY: Format = Format {
    decimals: 1,
    unit: "%",
    min: 0.0,
    max: 100.0,
    per_px: 0.5,
};
pub const SPEED: Format = Format {
    decimals: 0,
    unit: "%",
    min: 25.0,
    max: 400.0,
    per_px: 1.0,
};
pub const VOLUME: Format = Format {
    decimals: 1,
    unit: "dB",
    min: -60.0,
    max: 12.0,
    per_px: 0.1,
};
pub const PAN: Format = Format {
    decimals: 0,
    unit: "",
    min: -100.0,
    max: 100.0,
    per_px: 1.0,
};

/// One of a clip's settings as a field's value and setter: `None` when the field does not apply
/// or the clip is locked.
/// A setting of the whole group, like speed, changes the clip's partner too.
pub fn setting(
    editor: Editor,
    target: Memo<Option<Clip>>,
    read: fn(&Fx) -> f64,
    write: fn(&mut Fx, f64),
    whole_group: bool,
) -> (Signal<Option<f64>, LocalStorage>, UnsyncCallback<f64>) {
    // A clip on a locked track cannot change: its fields disable.
    let value = Signal::derive_local(move || {
        target
            .get()
            .filter(|c| !editor.lane(c.track).locked)
            .map(|c| read(&c.fx))
    });
    let set = UnsyncCallback::new(move |v: f64| {
        if let Some(clip) = target.get_untracked() {
            let ids = if whole_group {
                editor.group(clip.id)
            } else {
                vec![clip.id]
            };
            editor.adjust(&ids, |fx| write(fx, v));
        }
    });
    (value, set)
}
