use zgui::prelude::*;

use super::data;
use super::editor::Editor;
use super::model::{Kind, Object, Pick, World};
use super::outline::Row;

/// Where new objects go, in order: the first spot clear of every object.
const SPOTS: [(f64, f64); 6] = [
    (0.0, 1.6),
    (-1.9, -1.4),
    (2.2, -1.2),
    (-0.4, 2.8),
    (3.0, 2.4),
    (-3.2, 1.2),
];

/// The colours new objects take, in turn.
const FRESH_COLOURS: [usize; 4] = [10, 8, 13, 5];

impl Editor {
    pub fn select(self, pick: Pick) {
        if self
            .renaming
            .get_untracked()
            .is_some_and(|id| pick != Pick::Object(id))
        {
            self.renaming.set(None);
        }
        Editor::put(self.pick, pick);
        // The objects folder picks nothing too, so the keys stay on it when it is picked.
        if Row::of(pick) != self.cursor.get_untracked()
            && self.cursor.get_untracked().pick() != pick
        {
            self.cursor.set(Row::of(pick));
        }
        self.settle();
    }

    /// Changes one object; the caller commits.
    pub fn edit(self, id: u32, change: impl FnOnce(&mut Object)) {
        self.objects.update(|all| {
            if let Some(o) = all.iter_mut().find(|o| o.id == id) {
                change(o);
            }
        });
    }

    pub fn edit_world(self, change: impl FnOnce(&mut World)) {
        let mut world = self.world.get_untracked();
        change(&mut world);
        Editor::put(self.world, world);
    }

    pub fn add(self, kind: Kind) {
        if self.objects.with_untracked(|all| all.len() >= data::SLOTS) {
            return;
        }
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        let (names, taken): (Vec<String>, Vec<(f64, f64)>) = self.objects.with_untracked(|all| {
            all.iter()
                .map(|o| (o.name.clone(), (o.location[0], o.location[2])))
                .unzip()
        });
        let clear =
            |&(x, z): &(f64, f64)| taken.iter().all(|(tx, tz)| (tx - x).hypot(tz - z) > 1.5);
        let (x, z) = SPOTS.into_iter().find(clear).unwrap_or(SPOTS[0]);
        let object = Object {
            id,
            name: data::fresh_name(kind, &names),
            kind,
            location: [x, kind.rest(), z],
            rotation: [0.0; 3],
            scale: 1.0,
            colour: FRESH_COLOURS[id as usize % FRESH_COLOURS.len()],
            roughness: 0.5,
            metallic: 0.0,
            visible: true,
        };
        let label = format!("Add {}", object.name);
        self.objects.update(|all| all.push(object));
        self.select(Pick::Object(id));
        self.commit(label);
    }

    pub fn duplicate_selected(self) {
        let Some(id) = self.selected_id_untracked() else {
            return;
        };
        if self.objects.with_untracked(|all| all.len() >= data::SLOTS) {
            return;
        }
        let Some(source) = self.object_untracked(id) else {
            return;
        };
        let names: Vec<String> = self
            .objects
            .with_untracked(|all| all.iter().map(|o| o.name.clone()).collect());
        let base = source
            .name
            .split('.')
            .next()
            .unwrap_or(&source.name)
            .to_owned();
        let name = (1..)
            .map(|n| format!("{base}.{n:03}"))
            .find(|n| !names.contains(n))
            .unwrap_or(base);
        let copy_id = self.next_id.get_value();
        self.next_id.set_value(copy_id + 1);
        let [x, y, z] = source.location;
        let copy = Object {
            id: copy_id,
            name,
            location: [(x + 0.8).min(16.0), y, (z + 0.8).min(16.0)],
            ..source.clone()
        };
        let label = format!("Duplicate {}", source.name);
        self.objects.update(|all| {
            let at = all
                .iter()
                .position(|o| o.id == id)
                .map_or(all.len(), |i| i + 1);
            all.insert(at, copy);
        });
        self.select(Pick::Object(copy_id));
        self.commit(label);
    }

    pub fn delete_selected(self) {
        let Some(id) = self.selected_id_untracked() else {
            return;
        };
        let Some(gone) = self.object_untracked(id) else {
            return;
        };
        self.objects.update(|all| all.retain(|o| o.id != id));
        self.select(Pick::Nothing);
        self.commit(format!("Delete {}", gone.name));
    }

    pub fn toggle_visible(self, id: u32) {
        let Some(o) = self.object_untracked(id) else {
            return;
        };
        self.edit(id, |o| o.visible = !o.visible);
        let verb = if o.visible { "Hide" } else { "Show" };
        self.commit(format!("{verb} {}", o.name));
    }

    pub fn rename(self, id: u32, name: String) {
        self.renaming.set(None);
        let name = name.trim().to_owned();
        let Some(o) = self.object_untracked(id) else {
            return;
        };
        if name.is_empty() || name == o.name {
            return;
        }
        self.edit(id, |o| o.name = name.clone());
        self.commit(format!("Rename {} to {name}", o.name));
    }

    pub fn selected_id_untracked(self) -> Option<u32> {
        match self.pick.get_untracked() {
            Pick::Object(id) => Some(id),
            _ => None,
        }
    }

    /// The name of the selected object, for undo labels.
    pub fn selected_name(self) -> String {
        self.selected_id_untracked()
            .and_then(|id| self.object_untracked(id))
            .map(|o| o.name)
            .unwrap_or_default()
    }
}
