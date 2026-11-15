//! What changes how the stacks are arranged rather than which tabs they hold: maximising,
//! floating and docking back, resizing, and presets.

use zgui::prelude::*;

use super::dock::Dock;
use super::geometry::Px;
use super::home::Home;
use super::layout::{Float, Layout};
use super::panel::PanelId;
use super::presets::Preset;
use super::tree::{Node, NodeId, Stack, Zone};

impl Dock {
    /// Maximises the docked stack `id` over the others, or puts it back.
    pub fn toggle_maximize(self, id: NodeId) {
        let docked = self
            .layout
            .with_untracked(|l| !l.floating(id) && l.stack(id).is_some());
        if docked {
            self.layout.update(|l| {
                l.maximized = if l.maximized == Some(id) {
                    None
                } else {
                    Some(id)
                };
            });
        }
    }

    /// Puts a maximised stack back. Answers whether there was one.
    pub fn restore(self) -> bool {
        let big = self.layout.with_untracked(|l| l.maximized.is_some());
        if big {
            self.layout.update(|l| l.maximized = None);
        }
        big
    }

    /// Takes `panel` out into a floating stack of its own, over the place it was docked in.
    pub fn float(self, panel: PanelId) {
        let field = self.field_px();
        let from = self.stack_of(panel).and_then(|id| {
            self.arranged
                .with_untracked(|a| a.stack(id).map(|s| s.place.card(field)))
        });
        let card = from.unwrap_or(Px {
            x: field.0 / 3.0,
            y: field.1 / 4.0,
            w: 380.0,
            h: 280.0,
        });
        let (w, h) = (card.w.clamp(300.0, 420.0), card.h.clamp(220.0, 300.0));
        let x = (card.x + 28.0).clamp(8.0, (field.0 - w - 8.0).max(8.0));
        let y = (card.y + 28.0).clamp(8.0, (field.1 - h - 8.0).max(8.0));
        self.change(|l, mint| {
            l.take(panel);
            l.floats.push(Float {
                stack: Stack::new(mint(), &[panel]),
                x,
                y,
                w,
                h,
            });
        });
        self.focus(panel);
    }

    /// Docks a floating panel back where it was before it floated.
    pub fn dock_back(self, panel: PanelId) {
        let home = self.homes.with_value(|h| h.get(&panel).copied());
        self.change(|l, mint| {
            l.take(panel);
            settle(l, panel, home, mint);
        });
        self.activate(panel);
    }

    /// The shares of the children of split `id`, and the smallest each child may be along the
    /// split in CSS pixels: a child that is itself split needs room for all of its own children.
    pub fn shares(self, id: NodeId) -> Option<(Vec<f64>, Vec<f64>)> {
        self.layout
            .with_untracked(|l| match l.root.as_ref()?.split(id)? {
                Node::Split {
                    axis,
                    children,
                    sizes,
                    ..
                } => Some((
                    sizes.clone(),
                    children.iter().map(|c| c.min_along(*axis)).collect(),
                )),
                Node::Stack(_) => None,
            })
    }

    /// Gives the children of split `id` new shares.
    pub fn resize(self, id: NodeId, sizes: Vec<f64>) {
        self.layout.update(|l| {
            if let Some(held) = l.root.as_mut().and_then(|r| r.sizes_mut(id)) {
                *held = sizes;
            }
        });
    }

    /// Moves and sizes the floating stack `id`, kept inside the dock.
    pub fn place_float(self, id: NodeId, rect: Px) {
        let field = self.field_px();
        self.layout.update(|l| {
            if let Some(float) = l.floats.iter_mut().find(|f| f.stack.id == id) {
                float.w = rect.w.clamp(240.0, field.0.max(240.0));
                float.h = rect.h.clamp(160.0, field.1.max(160.0));
                float.x = rect.x.clamp(0.0, (field.0 - float.w).max(0.0));
                float.y = rect.y.clamp(0.0, (field.1 - float.h).max(0.0));
            }
        });
    }

    /// Switches to `preset`. The stacks it shares with the current layout glide to their new
    /// places; panels in windows come back first.
    pub fn apply(self, preset: Preset) {
        self.close_windows();
        self.layout.set(preset.layout());
        self.preset.set(preset);
        self.remember();
        let near = self.focused.get_untracked().and_then(|p| self.stack_of(p));
        self.refocus(near);
    }

    /// Puts the current preset back as it was.
    pub fn reset(self) {
        self.apply(self.preset.get_untracked());
    }
}

/// Puts `panel` back where it was docked: in its stack if that is still docked, and otherwise
/// in that stack made again, beside its old neighbour if that is left or along the right edge.
pub(super) fn settle(
    l: &mut Layout,
    panel: PanelId,
    home: Option<Home>,
    mint: &mut dyn FnMut() -> NodeId,
) {
    let docked = |id: NodeId| l.root.as_ref().is_some_and(|r| r.contains(id));
    if let Some(home) = home
        && docked(home.stack)
    {
        l.add_to(home.stack, panel, None);
        return;
    }
    let id = home
        .map(|h| h.stack)
        .filter(|id| l.stack(*id).is_none())
        .unwrap_or_else(&mut *mint);
    let fresh = Stack::new(id, &[panel]);
    match home.and_then(|h| h.beside) {
        Some(at) if docked(at.node) => l.split(at, fresh, mint),
        _ => l.edge(Zone::Right, fresh, mint),
    }
}
