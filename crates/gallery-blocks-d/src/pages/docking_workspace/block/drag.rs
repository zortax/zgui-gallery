//! Dragging a tab: along its own strip it reorders, out of it the panel is undocked and follows
//! the pointer until it is dropped on a zone, or nowhere, or Escape cancels it.

use zgui::prelude::*;

use super::dock::Dock;
use super::geometry::{Arranged, Placed, Px};
use super::panel::PanelId;
use super::targets::{
    TitleWidths, compass_button, guide, on_button, slot_at, strip, tab_widths, tabs_left,
};
use super::tree::{NodeId, Zone};

/// Where a drop would put the panel.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Target {
    /// Into a stack's tabs (at `index` when it was dropped on the strip), or beside it.
    Stack {
        stack: NodeId,
        zone: Zone,
        index: Option<usize>,
    },
    /// Along an edge of the whole dock.
    Edge(Zone),
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Phase {
    /// Moving along its own strip; the other tabs make room at `index`.
    Reorder { index: usize },
    /// Out of its strip. `over` is the stack under the pointer, whose compass shows.
    Undocked {
        over: Option<NodeId>,
        target: Option<Target>,
    },
    /// Escape was pressed. The pointer is still down, and its release does nothing.
    Cancelled,
}

/// A tab being dragged. `grab` is where along the tab it was picked up, and `x`, `y` are the
/// pointer in CSS pixels from the dock's corner.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Drag {
    pub panel: PanelId,
    pub from: NodeId,
    pub grab: f32,
    pub x: f32,
    pub y: f32,
    pub phase: Phase,
}

/// How far beyond its strip, up or down, a tab can stray and still be reordering.
const STRIP_SLACK: f32 = 14.0;

impl Dock {
    /// Where along the tab `panel` a press at a window position landed.
    pub fn grab_offset(self, stack: NodeId, panel: PanelId, x: f32, y: f32) -> f32 {
        let (x, _) = self.local(x, y);
        let field = self.field_px();
        let card = self
            .arranged
            .with_untracked(|a| a.stack(stack).map(|s| s.place.card(field)));
        match (card, self.tab_x(stack, panel)) {
            (Some(card), Some((at, _))) => x - tabs_left(card) - at,
            _ => 16.0,
        }
    }

    pub fn begin_drag(self, panel: PanelId, from: NodeId, grab: f32, x: f32, y: f32) {
        let (x, y) = self.local(x, y);
        let index = self
            .layout
            .with_untracked(|l| {
                l.stack(from)
                    .and_then(|s| s.tabs.iter().position(|p| *p == panel))
            })
            .unwrap_or(0);
        self.drag.set(Some(Drag {
            panel,
            from,
            grab,
            x,
            y,
            phase: Phase::Reorder { index },
        }));
    }

    pub fn drag_to(self, x: f32, y: f32) {
        let Some(mut drag) = self.drag.get_untracked() else {
            return;
        };
        if drag.phase == Phase::Cancelled {
            return;
        }
        (drag.x, drag.y) = self.local(x, y);
        let field = self.field_px();
        let titles = self.titles();
        drag.phase = self
            .arranged
            .with_untracked(|a| phase_at(a, field, &titles, &drag));
        self.drag.set(Some(drag));
    }

    /// Carries out whatever the drag was over when the pointer came up.
    pub fn end_drag(self) {
        let Some(drag) = self.drag.get_untracked() else {
            return;
        };
        self.drag.set(None);
        match drag.phase {
            Phase::Reorder { index } => self.reorder(drag.from, drag.panel, index),
            Phase::Undocked {
                target: Some(target),
                ..
            } => self.drop_on(drag.panel, drag.from, target),
            _ => {}
        }
    }

    /// Escape: the drag stops showing anything, and its release will do nothing.
    pub fn cancel_drag(self) -> bool {
        let live = self
            .drag
            .with_untracked(|d| d.is_some_and(|d| d.phase != Phase::Cancelled));
        if live {
            self.drag.update(|d| {
                if let Some(d) = d {
                    d.phase = Phase::Cancelled;
                }
            });
        }
        live
    }

    /// Where the tab `panel` of stack `id` sits along its strip, and how wide it is, tracked.
    ///
    /// A tab's place is the sum of the widths before it. While a tab is dragged along its strip,
    /// it follows the pointer and the others are placed as if it were already where it would
    /// drop, so they slide aside to make room.
    pub fn tab_x(self, id: NodeId, panel: PanelId) -> Option<(f32, f32)> {
        let placed = self.placed(id)?;
        let card = placed.place.card(self.field_px());
        let mut order = widths(card, &placed.tabs, placed.active, &self.titles());
        let width = order.iter().find(|(p, _)| *p == panel)?.1;
        let reorder = self.drag.get().and_then(|d| match d.phase {
            Phase::Reorder { index } if d.from == id => Some((d, index)),
            _ => None,
        });
        if let Some((drag, index)) = reorder {
            let total: f32 = order.iter().map(|(_, w)| w).sum();
            if drag.panel == panel {
                let x = drag.x - drag.grab - tabs_left(card);
                return Some((x.clamp(0.0, (total - width).max(0.0)), width));
            }
            let at = order.iter().position(|(p, _)| *p == drag.panel)?;
            let moving = order.remove(at);
            order.insert(index.min(order.len()), moving);
        }
        let before: f32 = order
            .iter()
            .take_while(|(p, _)| *p != panel)
            .map(|(_, w)| w)
            .sum();
        Some((before, width))
    }
}

/// The tabs of a card with their widths, in order.
fn widths(
    card: Px,
    tabs: &[PanelId],
    active: PanelId,
    titles: &TitleWidths,
) -> Vec<(PanelId, f32)> {
    tabs.iter()
        .copied()
        .zip(tab_widths(card.w, tabs, active, titles))
        .collect()
}

/// What the drag is doing with the pointer at its position.
fn phase_at(arranged: &Arranged, field: (f32, f32), titles: &TitleWidths, drag: &Drag) -> Phase {
    let (x, y) = (drag.x, drag.y);
    if let Some(own) = arranged.stack(drag.from) {
        let card = own.place.card(field);
        let band = strip(card);
        let middle = band.y + band.h / 2.0;
        if x >= band.x && x <= band.x + band.w && (y - middle).abs() <= band.h / 2.0 + STRIP_SLACK {
            let mut order = widths(card, &own.tabs, own.active, titles);
            let width = order
                .iter()
                .find(|(p, _)| *p == drag.panel)
                .map_or(0.0, |(_, w)| *w);
            order.retain(|(p, _)| *p != drag.panel);
            let middle = x - drag.grab - tabs_left(card) + width / 2.0;
            return Phase::Reorder {
                index: slot_at(&order, middle),
            };
        }
    }
    let over = arranged.stack_at(field, x, y);
    let edge = Zone::EDGES
        .into_iter()
        .find(|zone| on_button(guide(field, *zone), x, y));
    if let Some(zone) = edge {
        return Phase::Undocked {
            over: over.map(|s| s.id),
            target: Some(Target::Edge(zone)),
        };
    }
    let Some(over) = over else {
        return Phase::Undocked {
            over: None,
            target: None,
        };
    };
    let card = over.place.card(field);
    let band = strip(card);
    let target = if over.id != drag.from && band.contains(x, y) {
        let order = widths(card, &over.tabs, over.active, titles);
        let index = slot_at(&order, x - tabs_left(card));
        Some(Target::Stack {
            stack: over.id,
            zone: Zone::Center,
            index: Some(index),
        })
    } else {
        Zone::ALL
            .into_iter()
            .find(|zone| {
                allowed(over, drag, *zone) && on_button(compass_button(card.center(), *zone), x, y)
            })
            .map(|zone| Target::Stack {
                stack: over.id,
                zone,
                index: None,
            })
    };
    Phase::Undocked {
        over: Some(over.id),
        target,
    }
}

/// Whether the dragged panel may be dropped on `zone` of `over`. A floating stack takes tabs
/// only; the panel's own stack can be split only when the panel is not all it holds.
pub fn allowed(over: &Placed, drag: &Drag, zone: Zone) -> bool {
    if over.floating() && zone != Zone::Center {
        return false;
    }
    if over.id == drag.from {
        return zone != Zone::Center && over.tabs.len() > 1;
    }
    true
}
