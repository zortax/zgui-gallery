use zgui::prelude::*;

use super::apps::App;
use super::desktop::Desktop;
use super::dock_layout::DockItem;
use super::places::Place;

/// Starting applications, opening and closing their windows.
impl Desktop {
    /// A press on a dock icon: start the application, bring its window back, or put its
    /// window away when it is already in front.
    pub fn activate(self, item: DockItem) {
        match item {
            DockItem::Overview => self.toggle_overview(),
            DockItem::Trash => self.show_place(Place::Trash),
            DockItem::Open(app) => {
                let window = self.window(app);
                if !window.open.get_untracked() {
                    self.launch(app);
                } else if self.focused_untracked() == Some(app) && !self.overview.get_untracked() {
                    self.minimize(app);
                } else {
                    self.leave_overview();
                    self.focus(app, true);
                }
            }
        }
    }

    /// Starts an application: its dock icon bounces, and the window opens when the bounce ends.
    pub fn launch(self, app: App) {
        if self.window(app).open.get_untracked() {
            self.focus(app, true);
            return;
        }
        if !self.launching.with_untracked(|l| l.contains(&app)) {
            self.launching.update(|l| l.push(app));
        }
    }

    /// The bounce has ended: the window opens on this workspace, in front, with the keyboard.
    pub fn finish_launch(self, app: App) {
        self.launching.update(|l| l.retain(|&a| a != app));
        let window = self.window(app);
        window.reset();
        window.workspace.set(self.workspace.get_untracked());
        window.open.set(true);
        self.stack.update(|stack| {
            stack.retain(|&a| a != app);
            stack.push(app);
        });
        self.leave_overview();
        self.wants_keyboard.set_value(Some(app));
    }

    /// Whether a window that just appeared should take the keyboard; asking answers once.
    pub fn claim_keyboard(self, app: App) -> bool {
        let wanted = self.wants_keyboard.get_value() == Some(app);
        if wanted {
            self.wants_keyboard.set_value(None);
        }
        wanted
    }

    /// Opens Files on a folder.
    pub fn show_place(self, place: Place) {
        self.place.set(place);
        if self.window(App::Files).open.get_untracked() {
            self.leave_overview();
            self.focus(App::Files, true);
        } else {
            self.launch(App::Files);
        }
    }

    /// Closes a window. Its application quits, so it starts afresh next time.
    pub fn close(self, app: App) {
        self.window(app).open.set(false);
        self.stack.update(|stack| stack.retain(|&a| a != app));
        if self.hovered.get_untracked() == Some(app) {
            self.hovered.set(None);
        }
        self.refocus();
    }
}
