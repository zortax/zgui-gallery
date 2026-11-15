use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::param::Param;
use super::scrub_label::ScrubLabelProps;
use super::slider_track::SliderTrackProps;

/// One setting: its name, which scrubs, the slider, and the value in a slot of fixed width.
/// Double-clicking any of the three puts the setting back.
#[component]
pub fn SliderRow(room: Darkroom, param: Param) -> impl IntoView {
    let value = move || param.format(room.value(param));
    let changed = move || {
        ((room.value(param) - room.default_value(param)).abs() > 1e-9).then(|| "true".to_owned())
    };
    view! {
        row(class = "pd-slider", attr:data-changed = changed) {
            ScrubLabel(room = room, param = param)
            SliderTrack(room = room, param = param)
            box(
                class = "pd-slider__value",
                a11y:hidden = true,
                on:double_click = move |_| room.reset(param)
            ) {
                {move || value()}
            }
        }
    }
}
