use zgui::prelude::*;

use super::apps::App;

/// The Alt+Tab switcher: the windows, most recently used first, and the one Alt's release
/// will bring forward.
#[derive(Copy, Clone)]
pub struct Switcher {
    pub open: RwSignal<bool, LocalStorage>,
    pub order: RwSignal<Vec<App>, LocalStorage>,
    pub index: RwSignal<usize, LocalStorage>,
}

impl Switcher {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new_local(false),
            order: RwSignal::new_local(Vec::new()),
            index: RwSignal::new_local(0),
        }
    }

    /// Alt+Tab: opens on the window before the current one, or steps on while open.
    /// Shift steps back.
    pub fn step(self, recent: impl FnOnce() -> Vec<App>, back: bool) {
        if !self.open.get_untracked() {
            let order = recent();
            if order.is_empty() {
                return;
            }
            let start = if order.len() > 1 { 1 } else { 0 };
            let start = if back && order.len() > 1 {
                order.len() - 1
            } else {
                start
            };
            self.order.set(order);
            self.index.set(start);
            self.open.set(true);
            return;
        }
        let n = self.order.with_untracked(Vec::len).max(1);
        self.index
            .update(|i| *i = if back { (*i + n - 1) % n } else { (*i + 1) % n });
    }

    /// Closes the switcher and answers the window it was on.
    pub fn finish(self) -> Option<App> {
        if !self.open.get_untracked() {
            return None;
        }
        self.open.set(false);
        let index = self.index.get_untracked();
        self.order.with_untracked(|order| order.get(index).copied())
    }

    pub fn cancel(self) {
        self.open.set(false);
    }
}
