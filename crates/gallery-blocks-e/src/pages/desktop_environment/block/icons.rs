use zgui::prelude::*;

use super::geometry::Rect;

/// What a desktop icon stands for.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum IconKind {
    Home,
    Project,
    Trash,
    Folder,
}

/// An icon on the desktop and the grid cell it sits in.
#[derive(Clone, Debug, PartialEq)]
pub struct DeskIcon {
    pub id: u32,
    pub name: String,
    pub kind: IconKind,
    pub slot: usize,
}

/// The grid icons snap to: cells of this size, filled down a column and then across.
pub const CELL_W: f32 = 96.0;
pub const CELL_H: f32 = 96.0;
const ROWS: usize = 6;
const LEFT: f32 = 10.0;
const TOP: f32 = 10.0;

/// The box of the icon in `slot`.
pub fn cell(slot: usize) -> Rect {
    let (col, row) = (slot / ROWS, slot % ROWS);
    Rect::new(
        LEFT + col as f32 * CELL_W,
        TOP + row as f32 * CELL_H,
        CELL_W,
        CELL_H,
    )
}

/// Where a rubber band started, and what was selected before it, which Ctrl keeps.
#[derive(Clone, Debug)]
struct Anchor {
    from: (f32, f32),
    kept: Vec<u32>,
}

/// The desktop's icons, which are selected and where. Its methods are the only code that
/// changes them.
#[derive(Copy, Clone)]
pub struct Icons {
    pub list: RwSignal<Vec<DeskIcon>, LocalStorage>,
    pub selected: RwSignal<Vec<u32>, LocalStorage>,
    /// The rubber band being dragged over the desktop.
    pub band: RwSignal<Option<Rect>, LocalStorage>,
    anchor: StoredValue<Option<Anchor>, LocalStorage>,
    next: StoredValue<u32, LocalStorage>,
}

impl Icons {
    pub fn new() -> Self {
        let icon = |id: u32, name: &str, kind: IconKind| DeskIcon {
            id,
            name: name.to_owned(),
            kind,
            slot: id as usize,
        };
        Self {
            list: RwSignal::new_local(vec![
                icon(0, "Home", IconKind::Home),
                icon(1, "zgui-gallery", IconKind::Project),
                icon(2, "Trash", IconKind::Trash),
            ]),
            selected: RwSignal::new_local(Vec::new()),
            band: RwSignal::new_local(None),
            anchor: StoredValue::new_local(None),
            next: StoredValue::new_local(3),
        }
    }

    pub fn is_selected(self, id: u32) -> bool {
        self.selected.with(|s| s.contains(&id))
    }

    /// A press on an icon: it alone is selected, or with Ctrl it joins or leaves the selection.
    pub fn press(self, id: u32, toggle: bool) {
        self.selected.update(|s| {
            if toggle {
                if let Some(at) = s.iter().position(|&x| x == id) {
                    s.remove(at);
                } else {
                    s.push(id);
                }
            } else if !(s.len() == 1 && s[0] == id) {
                *s = vec![id];
            }
        });
    }

    /// A press on the bare desktop starts a rubber band. Without Ctrl it clears the selection.
    pub fn begin_band(self, at: (f32, f32), keep: bool) {
        let kept = if keep {
            self.selected.get_untracked()
        } else {
            self.selected.set(Vec::new());
            Vec::new()
        };
        self.anchor.set_value(Some(Anchor { from: at, kept }));
    }

    /// The band follows the pointer and selects every icon it touches.
    pub fn stretch_band(self, to: (f32, f32)) {
        let Some(Anchor { from, kept }) = self.anchor.get_value() else {
            return;
        };
        let band = Rect::spanning(from, to);
        let mut chosen = kept;
        self.list.with_untracked(|list| {
            for icon in list {
                if band.intersects(cell(icon.slot)) && !chosen.contains(&icon.id) {
                    chosen.push(icon.id);
                }
            }
        });
        self.band.set(Some(band));
        self.selected.set(chosen);
    }

    pub fn end_band(self) {
        self.anchor.set_value(None);
        self.band.set(None);
    }

    /// A new folder in the first free cell, selected.
    pub fn new_folder(self) {
        let id = self.next.get_value();
        self.next.set_value(id + 1);
        self.list.update(|list| {
            let taken = |slot: usize| list.iter().any(|icon| icon.slot == slot);
            let slot = (0..).find(|&slot| !taken(slot)).unwrap_or(0);
            let count = list
                .iter()
                .filter(|icon| icon.kind == IconKind::Folder)
                .count();
            let name = match count {
                0 => "Untitled Folder".to_owned(),
                n => format!("Untitled Folder {}", n + 1),
            };
            list.push(DeskIcon {
                id,
                name,
                kind: IconKind::Folder,
                slot,
            });
        });
        self.selected.set(vec![id]);
    }

    /// Lines the icons up by name from the first cell. Each slides to its new cell.
    pub fn arrange(self) {
        self.list.update(|list| {
            let mut order: Vec<usize> = (0..list.len()).collect();
            order.sort_by_key(|&i| list[i].name.to_lowercase());
            for (slot, i) in order.into_iter().enumerate() {
                list[i].slot = slot;
            }
        });
    }
}
