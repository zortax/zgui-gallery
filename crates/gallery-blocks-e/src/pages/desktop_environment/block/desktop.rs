use zgui::geom::{Css, CssPx, Device, DevicePx, Point, Size};
use zgui::prelude::*;

use super::apps::{APPS, App};
use super::data::{NOTE, START_TIME, START_UPTIME};
use super::icons::Icons;
use super::places::Place;
use super::prefs::Prefs;
use super::switcher::Switcher;
use super::window::{Layout, Window};

/// How many workspaces there are.
pub const WORKSPACES: usize = 3;
/// The desktop's size before its first layout, close to the frame it is shown in.
const FIRST_SIZE: (f32, f32) = (930.0, 730.0);

/// The desktop's state. Every field is a signal handle, so `Desktop` is `Copy`. Its methods,
/// and those of the parts it holds (`Window`, `Icons`, `Switcher`, `Prefs`), are the only code
/// that changes anything.
#[derive(Copy, Clone)]
pub struct Desktop {
    /// One window per application, in `APPS` order.
    pub windows: [Window; APPS.len()],
    /// The open windows, bottom to top: the stacking order, and so the focus order.
    pub stack: RwSignal<Vec<App>, LocalStorage>,
    /// Applications whose dock icon is bouncing while they start.
    pub launching: RwSignal<Vec<App>, LocalStorage>,
    pub overview: RwSignal<bool, LocalStorage>,
    /// The window under the pointer in the overview.
    pub hovered: RwSignal<Option<App>, LocalStorage>,
    pub workspace: RwSignal<usize, LocalStorage>,
    /// Where a dragged window would go if dropped now: a half or the whole screen.
    pub snap: RwSignal<Option<Layout>, LocalStorage>,
    /// The pointer's distance from the dock's left edge, while it is over the dock.
    pub dock_pointer: RwSignal<Option<f32>, LocalStorage>,
    /// The area windows live in, below the top panel.
    pub desk: NodeRef,
    size: Signal<Option<Size<DevicePx, Device>>, LocalStorage>,
    pub prefs: Prefs,
    pub icons: Icons,
    pub switcher: Switcher,
    /// The folder the Files window shows.
    pub place: RwSignal<Place, LocalStorage>,
    /// The note in the Notes window. It outlives the window, as a saved note does.
    pub note: RwSignal<String, LocalStorage>,
    /// The time of day, in seconds since midnight, and how long the machine has been up.
    pub now: RwSignal<u32, LocalStorage>,
    pub uptime: RwSignal<u32, LocalStorage>,
    pub locked: RwSignal<bool, LocalStorage>,
    /// A window that opened and wants the keyboard as soon as it exists.
    pub(super) wants_keyboard: StoredValue<Option<App>, LocalStorage>,
}

impl Desktop {
    pub fn new() -> Self {
        let desk = NodeRef::new();
        let desktop = Self {
            windows: APPS.map(Window::new),
            stack: RwSignal::new_local(Vec::new()),
            launching: RwSignal::new_local(Vec::new()),
            overview: RwSignal::new_local(false),
            hovered: RwSignal::new_local(None),
            workspace: RwSignal::new_local(0),
            snap: RwSignal::new_local(None),
            dock_pointer: RwSignal::new_local(None),
            desk,
            size: desk.observe_border_size(),
            prefs: Prefs::new(),
            icons: Icons::new(),
            switcher: Switcher::new(),
            place: RwSignal::new_local(Place::Home),
            note: RwSignal::new_local(NOTE.to_owned()),
            now: RwSignal::new_local(START_TIME),
            uptime: RwSignal::new_local(START_UPTIME),
            locked: RwSignal::new_local(false),
            wants_keyboard: StoredValue::new_local(None),
        };
        // A session restored from last time: Files, Notes and a terminal, the terminal in front.
        for app in [App::Files, App::Notes, App::Terminal] {
            let window = desktop.window(app);
            window.open.set(true);
            desktop.stack.update(|stack| stack.push(app));
        }
        desktop
    }

    pub fn window(self, app: App) -> Window {
        self.windows[app.index()]
    }

    /// The desktop area's size in CSS pixels, from its last layout.
    pub fn size(self) -> (f32, f32) {
        let scale = self.desk.scale();
        self.size.get().map_or(FIRST_SIZE, |size| {
            (size.width.0 / scale, size.height.0 / scale)
        })
    }

    /// A pointer position, which is in window coordinates, in the desktop's coordinates.
    pub fn local(self, position: Point<CssPx, Css>) -> (f32, f32) {
        let (x, y) = (position.x.0, position.y.0);
        let scale = self.desk.scale();
        self.desk.window_bounds().map_or((x, y), |b| {
            (x - b.origin.x.0 / scale, y - b.origin.y.0 / scale)
        })
    }

    /// One second passes.
    pub fn tick(self) {
        self.now.update(|now| *now = (*now + 1) % 86_400);
        self.uptime.update(|up| *up += 1);
    }

    // ---- stacking and focus ----------------------------------------------------------------

    /// The window in front on this workspace, which has the focus.
    pub fn focused(self) -> Option<App> {
        let workspace = self.workspace.get();
        self.stack.with(|stack| {
            stack.iter().rev().copied().find(|&app| {
                let window = self.window(app);
                !window.minimized.get() && window.workspace.get() == workspace
            })
        })
    }

    /// Where a window is in the stacking order, as a `z-index`.
    pub fn z(self, app: App) -> i32 {
        let at = self
            .stack
            .with(|stack| stack.iter().position(|&a| a == app).unwrap_or(0));
        10 + 2 * at as i32
    }

    /// Raises a window and gives it the focus, bringing it back from the dock or from another
    /// workspace. `keyboard` moves the keyboard focus into it too, which a press inside the
    /// window does by itself.
    pub fn focus(self, app: App, keyboard: bool) {
        let window = self.window(app);
        if !window.open.get_untracked() {
            return;
        }
        window.minimized.set(false);
        self.workspace.set(window.workspace.get_untracked());
        let on_top = self.stack.with_untracked(|s| s.last() == Some(&app));
        if !on_top {
            self.stack.update(|stack| {
                stack.retain(|&a| a != app);
                stack.push(app);
            });
        }
        if keyboard {
            window.focus_keyboard();
        }
    }

    /// Gives the keyboard to the window in front, after the one that had it went away: into the
    /// dock, off this workspace or closed.
    pub fn refocus(self) {
        if let Some(app) = self.focused_untracked() {
            self.window(app).focus_keyboard();
        }
    }

    /// The windows on this workspace, most recently used first, for the switcher.
    pub fn recent(self) -> Vec<App> {
        let workspace = self.workspace.get_untracked();
        self.stack.with_untracked(|stack| {
            stack
                .iter()
                .rev()
                .copied()
                .filter(|&app| self.window(app).workspace.get_untracked() == workspace)
                .collect()
        })
    }

    /// The focused window, read without subscribing, for event handlers.
    pub fn focused_untracked(self) -> Option<App> {
        let workspace = self.workspace.get_untracked();
        self.stack.with_untracked(|stack| {
            stack.iter().rev().copied().find(|&app| {
                let window = self.window(app);
                !window.minimized.get_untracked() && window.workspace.get_untracked() == workspace
            })
        })
    }
}
