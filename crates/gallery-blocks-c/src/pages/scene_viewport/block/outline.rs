use zgui::prelude::*;

use super::editor::Editor;
use super::model::Pick;

/// One row of the outliner: the scene, its camera and sun, the objects folder, and each object.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Row {
    Scene,
    Camera,
    Sun,
    Objects,
    Object(u32),
}

impl Row {
    /// The row that shows `pick`. Nothing picked is the scene itself, whose panel is the world.
    pub fn of(pick: Pick) -> Row {
        match pick {
            Pick::Nothing => Row::Scene,
            Pick::Camera => Row::Camera,
            Pick::Sun => Row::Sun,
            Pick::Object(id) => Row::Object(id),
        }
    }

    /// What selecting the row picks.
    pub fn pick(self) -> Pick {
        match self {
            Row::Scene | Row::Objects => Pick::Nothing,
            Row::Camera => Pick::Camera,
            Row::Sun => Pick::Sun,
            Row::Object(id) => Pick::Object(id),
        }
    }

    pub fn depth(self) -> usize {
        match self {
            Row::Scene => 0,
            Row::Camera | Row::Sun | Row::Objects => 1,
            Row::Object(_) => 2,
        }
    }

    pub fn is_folder(self) -> bool {
        matches!(self, Row::Scene | Row::Objects)
    }

    pub fn parent(self) -> Option<Row> {
        match self {
            Row::Scene => None,
            Row::Camera | Row::Sun | Row::Objects => Some(Row::Scene),
            Row::Object(_) => Some(Row::Objects),
        }
    }

    /// A key for the row, for `for` loops and for the element's `data-row`.
    pub fn key(self) -> String {
        match self {
            Row::Scene => "scene".to_owned(),
            Row::Camera => "camera".to_owned(),
            Row::Sun => "sun".to_owned(),
            Row::Objects => "objects".to_owned(),
            Row::Object(id) => format!("object-{id}"),
        }
    }
}

impl Editor {
    /// The rows the outliner shows, top first, tracked.
    pub fn rows(self) -> Vec<Row> {
        let folded = self.folded.get();
        let mut rows = vec![Row::Scene];
        if folded.contains(&Row::Scene) {
            return rows;
        }
        rows.extend([Row::Camera, Row::Sun, Row::Objects]);
        if !folded.contains(&Row::Objects) {
            self.objects
                .with(|all| rows.extend(all.iter().map(|o| Row::Object(o.id))));
        }
        rows
    }

    /// Puts the keys on `row` and picks what it shows.
    pub fn select_row(self, row: Row) {
        Editor::put(self.cursor, row);
        self.select(row.pick());
    }

    /// Up and down in the outliner.
    pub fn step_row(self, by: i32) {
        let rows = self.rows();
        let at = rows
            .iter()
            .position(|r| *r == self.cursor.get_untracked())
            .unwrap_or(0) as i32;
        let to = (at + by).clamp(0, rows.len() as i32 - 1) as usize;
        self.select_row(rows[to]);
    }

    /// Right opens the folder the keys are on, then goes into it; Left closes it, then goes to
    /// the folder above.
    pub fn sideways(self, open: bool) {
        let row = self.cursor.get_untracked();
        let closed = self.folded.with_untracked(|f| f.contains(&row));
        match (row.is_folder(), open, closed) {
            (true, true, true) | (true, false, false) => self.toggle_fold(row),
            (true, true, false) => self.step_row(1),
            (_, false, _) => {
                if let Some(parent) = row.parent() {
                    self.select_row(parent);
                }
            }
            _ => {}
        }
    }

    pub fn toggle_fold(self, row: Row) {
        self.folded.update(|f| {
            if let Some(at) = f.iter().position(|r| *r == row) {
                f.remove(at);
            } else {
                f.push(row);
            }
        });
        // The keys never stay on a row that folded away.
        let cursor = self.cursor.get_untracked();
        if !self.rows().contains(&cursor) {
            self.select_row(row);
        }
    }
}
