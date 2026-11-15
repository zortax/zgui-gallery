use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::modes::Zoom;

/// What floats over the viewer: the Before and After tags while comparing, and the zoom. They
/// are overlays, so showing them moves nothing.
#[component]
pub fn ViewerTags(room: Darkroom) -> impl IntoView {
    let shown = move || room.compare.get().then(|| "true".to_owned());
    let zoom = move || match room.zoom.get() {
        Zoom::Fit => format!("Fit · {:>3.0}%", room.placement.get().scale * 100.0),
        Zoom::Actual => "100%".to_owned(),
    };
    view! {
        box(class = "pd-tag pd-tag--before", attr:data-shown = shown) {"Before"}
        box(class = "pd-tag pd-tag--after", attr:data-shown = shown) {"After"}
        box(class = "pd-tag pd-tag--zoom", a11y:role = {Role::Status}) {
            text(class = "pd-tag__zoom") {{move || zoom()}}
        }
    }
}
