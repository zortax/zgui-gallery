use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::data::PHOTOS;

/// The line along the bottom: the file, where it is in the catalogue, and what the camera
/// recorded. Every value sits in a slot of fixed width with tabular figures, so moving to
/// another photo never nudges its neighbours; only the camera and lens take the slack.
#[component]
pub fn StatusBar(room: Darkroom) -> impl IntoView {
    let photo = move || room.photo();
    view! {
        row(class = "pd-status", a11y:role = {Role::Status}) {
            text(class = "pd-status__file") {{move || photo().file}}
            text(class = "pd-status__index") {
                {move || format!("{:02} of {:02}", room.current.get() + 1, PHOTOS.len())}
            }
            box(class = "pd-status__divider")
            text(class = "pd-status__lens") {
                {move || format!("{} · {}", photo().camera, photo().lens)}
            }
            text(class = "pd-status__focal") {{move || format!("{:.0} mm", photo().focal)}}
            text(class = "pd-status__iso") {{move || format!("ISO {}", photo().iso)}}
            text(class = "pd-status__shutter") {{move || format!("{} s", photo().shutter)}}
            text(class = "pd-status__aperture") {{move || format!("ƒ/{:.1}", photo().aperture)}}
            text(class = "pd-status__bias") {{move || format!("{:+.1} EV", photo().bias)}}
            box(class = "pd-status__divider")
            text(class = "pd-status__taken") {{move || photo().taken}}
        }
    }
}
