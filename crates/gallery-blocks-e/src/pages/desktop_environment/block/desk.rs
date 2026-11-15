use zgui::prelude::*;
use zgui::{component, view};

use super::apps::APPS;
use super::desk_surface::DeskSurfaceProps;
use super::desktop::Desktop;
use super::dock::DockProps;
use super::overview_backdrop::OverviewBackdropProps;
use super::snap_preview::SnapPreviewProps;
use super::switcher_overlay::SwitcherOverlayProps;
use super::window_frame::WindowFrameProps;
use super::workspace_strip::WorkspaceStripProps;

/// The area under the panel. Everything in it is positioned against it: the icons, the
/// windows, the dock, and what the overview and the switcher float over them. Its own size
/// never changes with what happens inside.
#[component]
pub fn Desk(desktop: Desktop) -> impl IntoView {
    let frames = APPS
        .into_iter()
        .map(|app| view! { WindowFrame(desktop = desktop, app = app) }.into_view())
        .collect::<Vec<_>>();

    view! {
        box(node_ref = desktop.desk, class = "de-desk") {
            // The windows come first in the tree; their `z-index` puts them over the desktop
            // and the overview's backdrop, in stacking order.
            {frames}
            DeskSurface(desktop = desktop)
            OverviewBackdrop(desktop = desktop)
            SnapPreview(desktop = desktop)
            Dock(desktop = desktop)
            WorkspaceStrip(desktop = desktop)
            SwitcherOverlay(desktop = desktop)
        }
    }
}
