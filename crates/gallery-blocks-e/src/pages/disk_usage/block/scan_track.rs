use zgui::prelude::*;
use zgui::{component, view};

use super::usage::{Phase, Usage};

/// The scan's progress along the top edge of the map: a 2px track that is always there, so
/// starting and finishing a scan moves nothing. The fill grows by `transform`, and fades once
/// the scan is done.
#[component]
pub fn ScanTrack(usage: Usage) -> impl IntoView {
    let scale = move || format!("scaleX({:.4})", usage.progress());
    let busy = move || (usage.phase.get() == Phase::Scanning).then(|| "true".to_owned());

    view! {
        box(
            class = "dusage-track",
            a11y:role = {Role::ProgressIndicator},
            a11y:label = "Scan progress",
            attr:data-busy = busy
        ) {
            box(class = "dusage-track__fill", style:transform = move || Some(scale()))
        }
    }
}
