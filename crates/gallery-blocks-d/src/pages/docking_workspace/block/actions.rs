//! What the tabs, the menus and the drops do to which stack holds which panel.

use zgui::prelude::*;

use super::arranging::settle;
use super::dock::Dock;
use super::drag::Target;
use super::home::Beside;
use super::panel::PanelId;
use super::tree::{NodeId, Stack, Zone};

impl Dock {
    /// Gives `panel` the focus, and brings its floating stack to the top.
    pub fn focus(self, panel: PanelId) {
        if self.focused.get_untracked() != Some(panel) {
            self.focused.set(Some(panel));
        }
        if let Some(id) = self.stack_of(panel)
            && self.layout.with_untracked(|l| {
                l.floating(id) && l.floats.last().map(|f| f.stack.id) != Some(id)
            })
        {
            self.layout.update(|l| l.raise(id));
        }
    }

    /// Shows the tab `panel` in its stack and focuses it.
    pub fn activate(self, panel: PanelId) {
        if let Some(id) = self.layout.with_untracked(|l| l.stack_of(panel)) {
            let showing = self
                .layout
                .with_untracked(|l| l.stack(id).map(|s| s.active));
            if showing != Some(panel) {
                self.layout.update(|l| {
                    if let Some(stack) = l.stack_mut(id) {
                        stack.active = panel;
                    }
                });
            }
        }
        self.focus(panel);
    }

    /// Brings `panel` forward wherever it is: shown in its stack, its window raised, or opened
    /// again where it last was.
    pub fn show(self, panel: PanelId) {
        if self.layout.with_untracked(|l| l.popped.contains(&panel)) {
            self.windows.with_value(|w| {
                if let Some((_, handle)) = w.iter().find(|(p, _)| *p == panel) {
                    handle.focus();
                }
            });
            return;
        }
        if self.layout.with_untracked(|l| l.stack_of(panel).is_none()) {
            self.reopen(panel);
        }
        self.activate(panel);
    }

    pub fn close(self, panel: PanelId) {
        let near = self.stack_of(panel);
        self.change(|l, _| l.take(panel));
        self.refocus(near);
    }

    /// Moves the focus off a panel that no longer shows: to the tab its stack `near` shows now,
    /// or to the first stack's.
    pub(super) fn refocus(self, near: Option<NodeId>) {
        let next = self.layout.with_untracked(|l| {
            let shows = |p: PanelId| {
                l.stack_of(p)
                    .and_then(|id| l.stack(id))
                    .is_some_and(|s| s.active == p)
            };
            if self.focused.get_untracked().is_some_and(shows) {
                return self.focused.get_untracked();
            }
            near.and_then(|id| l.stack(id))
                .or_else(|| l.stacks().first().copied())
                .map(|s| s.active)
        });
        if self.focused.get_untracked() != next {
            self.focused.set(next);
        }
    }

    /// Closes every other tab of the stack `panel` is in.
    pub fn close_others(self, panel: PanelId) {
        let Some(id) = self.stack_of(panel) else {
            return;
        };
        let others: Vec<PanelId> = self.layout.with_untracked(|l| {
            l.stack(id)
                .map(|s| s.tabs.iter().copied().filter(|p| *p != panel).collect())
                .unwrap_or_default()
        });
        self.change(|l, _| l.retain(|p| !others.contains(&p)));
        self.activate(panel);
    }

    /// Opens a closed panel where it was last docked.
    pub fn reopen(self, panel: PanelId) {
        let home = self.homes.with_value(|h| h.get(&panel).copied());
        self.change(|l, mint| settle(l, panel, home, mint));
    }

    /// Opens or closes `panel`, for the Window menu.
    pub fn set_open(self, panel: PanelId, open: bool) {
        match (open, self.is_open(panel)) {
            (true, false) => self.show(panel),
            (false, true) if self.is_popped(panel) => self.pop_in(panel),
            (false, true) => self.close(panel),
            _ => {}
        }
    }

    /// Moves the tab `panel` of stack `id` to `index`.
    pub fn reorder(self, id: NodeId, panel: PanelId, index: usize) {
        self.layout.update(|l| {
            if let Some(stack) = l.stack_mut(id) {
                stack.insert(panel, Some(index));
            }
        });
        self.focus(panel);
    }

    /// Moves the focused tab one place along its strip, for Ctrl+Shift+Page Up and Page Down.
    pub fn nudge(self, panel: PanelId, by: isize) {
        let Some(id) = self.stack_of(panel) else {
            return;
        };
        let at = self.layout.with_untracked(|l| {
            l.stack(id).and_then(|s| {
                let at = s.tabs.iter().position(|p| *p == panel)? as isize + by;
                (0..s.tabs.len() as isize)
                    .contains(&at)
                    .then_some(at as usize)
            })
        });
        if let Some(at) = at {
            self.reorder(id, panel, at);
        }
    }

    /// Drops `panel`, dragged from stack `from`, on `target`.
    pub fn drop_on(self, panel: PanelId, from: NodeId, target: Target) {
        if target
            == (Target::Stack {
                stack: from,
                zone: Zone::Center,
                index: None,
            })
        {
            return;
        }
        self.change(|l, mint| {
            l.take(panel);
            let fresh = |mint: &mut dyn FnMut() -> NodeId| Stack::new(mint(), &[panel]);
            match target {
                Target::Stack {
                    stack,
                    zone: Zone::Center,
                    index,
                } => {
                    if !l.add_to(stack, panel, index) {
                        l.edge(Zone::Right, fresh(mint), mint);
                    }
                }
                Target::Stack { stack, zone, .. } => {
                    let at = Beside {
                        node: stack,
                        zone,
                        share: 0.5,
                    };
                    l.split(at, fresh(mint), mint);
                }
                Target::Edge(zone) => l.edge(zone, fresh(mint), mint),
            }
        });
        self.activate(panel);
    }
}
