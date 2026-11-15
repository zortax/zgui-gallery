use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::*;

use super::apps::App;
use super::desktop::Desktop;
use super::open_window::OpenWindowProps;

/// One application's window, while it is open.
///
/// The window is absolutely placed in the desktop area at its own `left`, `top`, `width` and
/// `height`; dragging and resizing change only those, so only this window moves. Going into
/// the dock, into the overview's grid or onto another workspace is a `transform` on top of
/// them, so it animates without moving anything else either. Opening and closing play keyframes
/// on the frame, and `Presence` keeps a closing window mounted until its animation ends.
#[component]
pub fn WindowFrame(desktop: Desktop, app: App) -> impl IntoView {
    let window = desktop.window(app);
    let open = Signal::derive_local(move || window.open.get());

    view! {
        Presence(present = open, surface = window.frame) {
            OpenWindow(desktop = desktop, app = app)
        }
    }
}
