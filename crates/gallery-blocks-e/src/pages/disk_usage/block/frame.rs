use std::collections::{HashMap, HashSet};

use super::rect::Rect;
use super::squarify::Cell;
use super::tree::Id;

/// A cell as it is drawn right now: where it is on its way, and how far it has appeared.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub cell: Cell,
    /// One for a cell that is there, rising from zero as it appears and falling as it goes.
    pub presence: f64,
}

/// Everything the treemap draws in one frame, with an index by node for the labels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    pub cells: Vec<Drawn>,
    index: HashMap<Id, usize>,
}

impl Frame {
    fn new(cells: Vec<Drawn>) -> Self {
        let index = cells
            .iter()
            .enumerate()
            .map(|(i, d)| (d.cell.id, i))
            .collect();
        Self { cells, index }
    }

    /// The layout itself, with nothing on its way.
    pub fn settled(cells: &[Cell]) -> Self {
        Self::new(
            cells
                .iter()
                .map(|&cell| Drawn {
                    cell,
                    presence: 1.0,
                })
                .collect(),
        )
    }

    /// Part of the way, `t` from 0 to 1, from what was drawn to a new layout. Cells in both
    /// move and resize; new ones grow out of their centre, and those that are gone shrink into
    /// theirs and fade. The ones going are drawn first, under everything that stays.
    pub fn between(from: &Frame, to: &[Cell], t: f64) -> Self {
        let mut cells = Vec::with_capacity(to.len() + from.cells.len() / 8);
        let target: HashSet<Id> = to.iter().map(|c| c.id).collect();
        for old in &from.cells {
            if !target.contains(&old.cell.id) && old.presence > 0.01 {
                let rect = old.cell.rect.lerp(&old.cell.rect.centre(), t);
                cells.push(Drawn {
                    cell: Cell { rect, ..old.cell },
                    presence: old.presence * (1.0 - t),
                });
            }
        }
        for new in to {
            let (rect, presence) = match from.get(new.id) {
                Some(old) => (
                    old.cell.rect.lerp(&new.rect, t),
                    old.presence + (1.0 - old.presence) * t,
                ),
                None => (new.rect.centre().lerp(&new.rect, t), t),
            };
            cells.push(Drawn {
                cell: Cell { rect, ..*new },
                presence,
            });
        }
        Self::new(cells)
    }

    pub fn get(&self, id: Id) -> Option<&Drawn> {
        self.index.get(&id).map(|&i| &self.cells[i])
    }

    pub fn rect(&self, id: Id) -> Option<Rect> {
        self.get(id).map(|d| d.cell.rect)
    }

    /// The innermost cell under a point. Contents come after their folder, so the last match
    /// is the deepest; cells on their way out are not hit.
    pub fn hit(&self, x: f64, y: f64) -> Option<Id> {
        self.cells
            .iter()
            .rev()
            .find(|d| d.presence > 0.5 && d.cell.rect.contains(x, y))
            .map(|d| d.cell.id)
    }
}
