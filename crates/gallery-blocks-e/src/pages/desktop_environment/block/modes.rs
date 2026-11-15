use zgui::prelude::*;

use super::apps::App;
use super::desktop::{Desktop, WORKSPACES};

/// The overview, the workspaces, the switcher and the lock screen.
impl Desktop {
    pub fn toggle_overview(self) {
        if self.overview.get_untracked() {
            self.leave_overview();
        } else {
            self.switcher.cancel();
            self.overview.set(true);
        }
    }

    pub fn leave_overview(self) {
        if self.overview.get_untracked() {
            self.overview.set(false);
            self.hovered.set(None);
            self.refocus();
        }
    }

    /// A press on a window in the overview: it comes forward and the overview closes.
    pub fn pick(self, app: App) {
        self.leave_overview();
        self.focus(app, true);
    }

    pub fn show_workspace(self, workspace: usize) {
        self.workspace.set(workspace.min(WORKSPACES - 1));
        self.hovered.set(None);
    }

    pub fn switch_step(self, back: bool) {
        self.leave_overview();
        self.switcher.step(|| self.recent(), back);
    }

    pub fn switch_finish(self) {
        if let Some(app) = self.switcher.finish() {
            self.focus(app, true);
        }
    }

    /// Escape: closes the switcher, then the overview.
    pub fn escape(self) -> bool {
        if self.switcher.open.get_untracked() {
            self.switcher.cancel();
            true
        } else if self.overview.get_untracked() {
            self.leave_overview();
            true
        } else {
            false
        }
    }

    pub fn lock(self) {
        self.switcher.cancel();
        self.leave_overview();
        self.locked.set(true);
    }

    /// The session comes back with the keyboard where it was: in the window in front.
    pub fn unlock(self) {
        self.locked.set(false);
        self.refocus();
    }
}
