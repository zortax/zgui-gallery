use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::*;

use super::desktop::Desktop;
use super::switcher_panel::SwitcherPanelProps;

/// The Alt+Tab switcher, over everything in the desktop area while it is open.
#[component]
pub fn SwitcherOverlay(desktop: Desktop) -> impl IntoView {
    let surface = NodeRef::new();
    let open = Signal::derive_local(move || desktop.switcher.open.get());

    view! {
        Presence(present = open, surface = surface) {
            SwitcherPanel(desktop = desktop, surface = surface)
        }
    }
}
