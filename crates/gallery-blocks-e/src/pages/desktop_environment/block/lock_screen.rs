use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::*;

use super::desktop::Desktop;
use super::lock_surface::LockSurfaceProps;

/// The lock screen, over the whole desktop panel included. It fades in and out.
#[component]
pub fn LockScreen(desktop: Desktop) -> impl IntoView {
    let surface = NodeRef::new();
    let locked = Signal::derive_local(move || desktop.locked.get());

    view! {
        Presence(present = locked, surface = surface) {
            LockSurface(desktop = desktop, surface = surface)
        }
    }
}
