use zgui::prelude::*;

use super::apps::{APPS, App};
use super::desktop::Desktop;
use super::dock_layout;
use super::geometry::{Rect, Slot, spread};
use super::window::Layout;

/// What the overview keeps free at the top for the workspace strip.
const STRIP_ROOM: f32 = 112.0;
/// How small a window gets on its way into the dock.
const MINIMIZED: f32 = 0.06;

/// Where windows are laid out and where they are seen: maximizing and tiling, the snap at the
/// screen's edges, and the transforms into the dock, the overview and other workspaces.
impl Desktop {
    pub fn minimize(self, app: App) {
        self.window(app).minimized.set(true);
        self.refocus();
    }

    /// Maximizes a window, or puts a maximized or tiled one back where the user had it.
    pub fn toggle_maximize(self, app: App) {
        let window = self.window(app);
        let next = if window.layout.get_untracked() == Layout::Free {
            Layout::Maximized
        } else {
            Layout::Free
        };
        window.set_layout(next);
    }

    /// Ctrl+Alt+arrows: tiles the focused window to a half, maximizes it or restores it.
    pub fn tile_focused(self, layout: Layout) {
        let Some(app) = self.focused_untracked() else {
            return;
        };
        let window = self.window(app);
        let current = window.layout.get_untracked();
        // Tiling to the side a window is already on gives it back its own size.
        let next = if current == layout {
            Layout::Free
        } else {
            layout
        };
        window.set_layout(next);
    }

    /// Where a window dragged with the pointer at `at` would go if dropped: the screen's top
    /// edge maximizes it, its left and right edges tile it.
    pub fn snap_at(self, at: (f32, f32)) -> Option<Layout> {
        let (w, _) = self.size();
        if at.1 <= 2.0 {
            Some(Layout::Maximized)
        } else if at.0 <= 2.0 {
            Some(Layout::Left)
        } else if at.0 >= w - 2.0 {
            Some(Layout::Right)
        } else {
            None
        }
    }

    /// A move has ended: the window goes where the edge it was dropped at offered.
    pub fn drop_window(self, app: App) {
        if let Some(layout) = self.snap.get_untracked() {
            self.window(app).set_layout(layout);
        }
        self.snap.set(None);
    }

    /// What a window is doing, for the style sheet: on screen, in the dock, in the overview's
    /// grid, or on another workspace.
    pub fn state(self, app: App) -> &'static str {
        let window = self.window(app);
        if window.workspace.get() != self.workspace.get() {
            "away"
        } else if self.overview.get() {
            "overview"
        } else if window.minimized.get() {
            "minimized"
        } else {
            "shown"
        }
    }

    /// The transform that carries a window from where it is laid out to where it is seen. Only
    /// the transform changes, so nothing else on the desktop moves while a window goes into the
    /// dock or the overview.
    pub fn transform(self, app: App) -> (f32, f32, f32) {
        let window = self.window(app);
        let desk = self.size();
        let at = window.rect(desk);
        match self.state(app) {
            "away" => {
                let side = if window.workspace.get() > self.workspace.get() {
                    1.0
                } else {
                    -1.0
                };
                (side * (desk.0 + 48.0), 0.0, 1.0)
            }
            "overview" => self
                .overview_slots()
                .into_iter()
                .find(|(a, _)| *a == app)
                .map_or((0.0, 0.0, 1.0), |(_, slot)| {
                    (slot.x - at.x, slot.y - at.y, slot.scale)
                }),
            "minimized" => {
                let (cx, cy) = self.dock_centre(app);
                (
                    cx - MINIMIZED * at.w / 2.0 - at.x,
                    cy - MINIMIZED * at.h / 2.0 - at.y,
                    MINIMIZED,
                )
            }
            _ => (0.0, 0.0, 1.0),
        }
    }

    /// The centre of an application's dock icon, in the desktop's coordinates.
    pub fn dock_centre(self, app: App) -> (f32, f32) {
        let (w, h) = self.size();
        let left = (w - dock_layout::WIDTH) / 2.0;
        (
            left + dock_layout::centre(app.index()),
            h - dock_layout::BOTTOM - dock_layout::HEIGHT / 2.0,
        )
    }

    /// The overview's grid: every window of this workspace, the minimized ones too, spread out
    /// without overlapping, in application order so they keep their places.
    pub fn overview_slots(self) -> Vec<(App, Slot)> {
        let workspace = self.workspace.get();
        let desk = self.size();
        let apps: Vec<App> = APPS
            .into_iter()
            .filter(|&app| {
                let window = self.window(app);
                window.open.get() && window.workspace.get() == workspace
            })
            .collect();
        let sizes: Vec<(f32, f32)> = apps
            .iter()
            .map(|&app| {
                let r = self.window(app).rect(desk);
                (r.w, r.h)
            })
            .collect();
        let area = Rect::new(
            32.0,
            STRIP_ROOM,
            desk.0 - 64.0,
            desk.1 - STRIP_ROOM - dock_layout::ROOM,
        );
        apps.into_iter()
            .zip(spread(&sizes, area, 24.0, 36.0))
            .collect()
    }
}
