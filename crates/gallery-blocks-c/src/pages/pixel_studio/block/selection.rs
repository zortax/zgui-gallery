//! The selection: making it, moving the pixels under it and clearing them.

use zgui::prelude::*;

use super::raster::{Px, PxRect};
use super::sprite::{CLEAR, Cel, index};
use super::studio::Studio;

/// Pixels a move picked up, kept until the selection is dropped. The next move starts again
/// from the cel as it was before they were lifted, so pixels they pass over come back, as long
/// as nothing else has changed the cel since.
#[derive(Clone, Debug)]
pub struct Lift {
    layer: u32,
    frame: usize,
    /// The cel before the pixels were lifted, and where they were lifted from.
    base: Cel,
    from: PxRect,
    /// The cel and the selection when the last move ended.
    placed: Cel,
    at: PxRect,
}

impl Studio {
    /// The active cel as it is now.
    pub fn active_cel(self) -> Option<Cel> {
        let layer = self.active_position()?;
        let frame = self.frame.get_untracked();
        self.sprite
            .with_untracked(|s| s.layers[layer].cels.get(frame).cloned())
    }

    /// What a move of the selection `rect` starts from: the cel before its pixels were lifted
    /// and where they were lifted from, if the last move left them there; otherwise the cel as
    /// it is and `rect` itself.
    pub fn lift(self, rect: PxRect) -> Option<(Cel, PxRect)> {
        let cel = self.active_cel()?;
        let (layer, frame) = (self.layer.get_untracked(), self.frame.get_untracked());
        let kept = self.lifted.with_value(|lift| {
            lift.as_ref()
                .filter(|l| l.layer == layer && l.frame == frame && l.at == rect && l.placed == cel)
                .map(|l| (l.base.clone(), l.from))
        });
        Some(kept.unwrap_or((cel, rect)))
    }

    /// Remembers where a move left the pixels it lifted from `base` at `from`, for the next
    /// move to continue.
    pub fn settle(self, base: Cel, from: PxRect) {
        let (Some(placed), Some(at)) = (self.active_cel(), self.selection.get_untracked()) else {
            return;
        };
        self.lifted.set_value(Some(Lift {
            layer: self.layer.get_untracked(),
            frame: self.frame.get_untracked(),
            base,
            from,
            placed,
            at,
        }));
    }

    /// Puts the pixels of `base` inside `rect` down `(dx, dy)` away: they leave a hole where
    /// they were and cover what is under where they land. The selection moves with them.
    pub fn shift_selection(self, base: &Cel, rect: PxRect, dx: i32, dy: i32) {
        let (Some(layer), frame) = (self.active_position(), self.frame.get_untracked()) else {
            return;
        };
        let mut cel = base.clone();
        let lifted: Vec<(Px, u8)> = rect
            .pixels()
            .filter_map(|(x, y)| index(x, y).map(|at| ((x, y), base[at])))
            .collect();
        for &((x, y), _) in &lifted {
            if let Some(at) = index(x, y) {
                cel[at] = CLEAR;
            }
        }
        for ((x, y), ink) in lifted {
            if let Some(at) = index(x + dx, y + dy)
                && ink != CLEAR
            {
                cel[at] = ink;
            }
        }
        if self
            .sprite
            .with_untracked(|s| s.layers[layer].cels[frame] != cel)
        {
            self.sprite.update(|s| s.layers[layer].cels[frame] = cel);
        }
        self.place_selection(Some(rect.moved(dx, dy)));
    }

    /// Clears the selected pixels, or the whole cel with nothing selected.
    pub fn erase_selection(self) {
        if let Some(reason) = self.blocked() {
            self.notify(reason);
            return;
        }
        let within = self.selection.get_untracked().unwrap_or_else(PxRect::whole);
        let pixels: Vec<usize> = within.pixels().filter_map(|(x, y)| index(x, y)).collect();
        self.write(&pixels, CLEAR);
        self.commit();
    }

    /// Selects `rect`, or nothing, dropping any pixels a move lifted: they stay where they are.
    pub fn select(self, rect: Option<PxRect>) {
        self.lifted.set_value(None);
        self.place_selection(rect);
    }

    pub fn select_all(self) {
        self.select(Some(PxRect::whole()));
    }

    pub fn deselect(self) {
        self.select(None);
    }

    pub(super) fn place_selection(self, rect: Option<PxRect>) {
        Studio::put(self.selection, rect);
    }

    /// The selection's size as the status line shows it.
    pub fn selection_size(self) -> Option<(i32, i32)> {
        let rect = self.selection.get()?;
        let shown = rect.clipped()?;
        Some((shown.w, shown.h))
    }
}
