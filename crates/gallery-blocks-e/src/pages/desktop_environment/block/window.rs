use std::rc::Rc;

use zgui::prelude::*;

use super::apps::App;
use super::dock_layout;
use super::geometry::{Edge, Rect, resize};

/// How a window is laid out: where the user left it, or filling the screen or one half of it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Layout {
    Free,
    Maximized,
    Left,
    Right,
}

impl Layout {
    /// Selector-visible name, for the style sheet.
    pub fn id(self) -> &'static str {
        match self {
            Layout::Free => "free",
            Layout::Maximized => "maximized",
            Layout::Left => "left",
            Layout::Right => "right",
        }
    }
}

/// The screen, or the half of it, that a layout fills: the desktop area above the dock.
/// `None` for a window where the user left it.
pub fn tiled(layout: Layout, desk: (f32, f32)) -> Option<Rect> {
    let (w, h) = (desk.0, desk.1 - dock_layout::ROOM);
    let half = (w / 2.0).floor();
    match layout {
        Layout::Free => None,
        Layout::Maximized => Some(Rect::new(0.0, 0.0, w, h)),
        Layout::Left => Some(Rect::new(0.0, 0.0, half, h)),
        Layout::Right => Some(Rect::new(half, 0.0, w - half, h)),
    }
}

/// How much of a window stays on screen however far it is dragged off.
const KEEP: f32 = 96.0;

/// One application's window. Every field is a signal handle, so a `Window` is `Copy`; it exists
/// from the start and `open` says whether it is on screen.
#[derive(Copy, Clone)]
pub struct Window {
    pub app: App,
    pub open: RwSignal<bool, LocalStorage>,
    /// Where the user put it and how large they made it. Maximizing and tiling leave this
    /// alone, so restoring brings it back.
    pub free: RwSignal<Rect, LocalStorage>,
    pub layout: RwSignal<Layout, LocalStorage>,
    pub minimized: RwSignal<bool, LocalStorage>,
    /// Whether a change of geometry animates: on for maximize and tile, off while the pointer
    /// moves or resizes the window, which must follow it without lag.
    pub glide: RwSignal<bool, LocalStorage>,
    pub workspace: RwSignal<usize, LocalStorage>,
    pub title: RwSignal<String, LocalStorage>,
    /// The window's frame, which takes the focus when its application names nothing better.
    pub frame: NodeRef,
    /// What gets the keyboard when the window is brought forward: the application says.
    keyboard: StoredValue<Option<Rc<dyn Fn()>>, LocalStorage>,
}

impl Window {
    pub fn new(app: App) -> Self {
        Self {
            app,
            open: RwSignal::new_local(false),
            free: RwSignal::new_local(app.home()),
            layout: RwSignal::new_local(Layout::Free),
            minimized: RwSignal::new_local(false),
            glide: RwSignal::new_local(false),
            workspace: RwSignal::new_local(0),
            title: RwSignal::new_local(app.title().to_owned()),
            frame: NodeRef::new(),
            keyboard: StoredValue::new_local(None),
        }
    }

    /// Where the window is drawn in a desktop of size `desk`.
    pub fn rect(self, desk: (f32, f32)) -> Rect {
        tiled(self.layout.get(), desk).unwrap_or_else(|| self.free.get())
    }

    /// Lays the window out, animating the change.
    pub fn set_layout(self, layout: Layout) {
        self.glide.set(true);
        self.layout.set(layout);
    }

    /// Back where it opens, as a fresh start does.
    pub fn reset(self) {
        self.free.set(self.app.home());
        self.layout.set(Layout::Free);
        self.minimized.set(false);
        self.glide.set(false);
        self.title.set(self.app.title().to_owned());
    }

    /// The application names what takes the keyboard when its window comes forward, for as
    /// long as it runs.
    pub fn take_keyboard(self, focus: impl Fn() + 'static) {
        self.keyboard.set_value(Some(Rc::new(focus)));
        let keyboard = self.keyboard;
        on_cleanup_local(move || keyboard.set_value(None));
    }

    /// Gives the keyboard to the window: to what its application named, or to the frame.
    pub fn focus_keyboard(self) {
        match self.keyboard.get_value() {
            Some(focus) => focus(),
            None => self.frame.focus(),
        }
    }

    /// A move or a resize is starting, at `x` across the window: a maximized or tiled window
    /// comes loose at its own size, under the pointer where it was grabbed. Answers the
    /// geometry the gesture starts from.
    pub fn loosen(self, desk: (f32, f32), x: f32) -> Rect {
        self.glide.set(false);
        let shown = self.rect(desk);
        if self.layout.get_untracked() == Layout::Free {
            return shown;
        }
        let mut free = self.free.get_untracked();
        let along = ((x - shown.x) / shown.w).clamp(0.0, 1.0);
        free.x = x - free.w * along;
        free.y = shown.y;
        self.free.set(free);
        self.layout.set(Layout::Free);
        free
    }

    /// Moves the window by the pointer's travel since `start`, keeping enough of it on screen
    /// to grab again.
    pub fn move_by(self, start: Rect, dx: f32, dy: f32, desk: (f32, f32)) {
        let x = (start.x + dx).clamp(KEEP - start.w, desk.0 - KEEP);
        let y = (start.y + dy).clamp(0.0, desk.1 - 48.0);
        self.free.set(Rect::new(x, y, start.w, start.h));
    }

    /// Resizes the window by one edge or corner.
    pub fn resize_by(self, start: Rect, edge: Edge, dx: f32, dy: f32) {
        self.free.set(resize(start, edge, dx, dy, self.app.min()));
    }
}
