use zgui::prelude::*;
use zgui::{component, view};

use super::frame_band::FrameBandProps;
use super::ruler::RulerProps;
use super::session::Session;
use super::timeline_head::TimelineHeadProps;
use super::tracks::TracksProps;

/// The timeline: a ruler, the frames, and one track per thread, all over the same window of
/// time. Everything that zooming, panning and hovering changes is inside this pane.
#[component]
pub fn Timeline(session: Session) -> impl IntoView {
    view! {
        column(class = "prof-timeline") {
            TimelineHead(session = session)
            Ruler(session = session)
            FrameBand(session = session)
            Tracks(session = session)
        }
    }
}
