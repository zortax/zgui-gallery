use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::*;

use super::backdrop::BackdropProps;
use super::desktop::Desktop;

/// The overview's dimmed background, under the windows, with each window's name below it. A
/// press on the background closes the overview; a press on a name picks that window.
#[component]
pub fn OverviewBackdrop(desktop: Desktop) -> impl IntoView {
    let surface = NodeRef::new();
    let open = Signal::derive_local(move || desktop.overview.get());

    view! {
        Presence(present = open, surface = surface) {
            Backdrop(desktop = desktop, surface = surface)
        }
    }
}
