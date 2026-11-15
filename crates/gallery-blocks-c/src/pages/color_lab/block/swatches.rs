use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::data::Swatch;
use super::lab::Lab;
use super::paint::Paint;

/// The swatch library: picking, adding, renaming, duplicating and deleting.
impl Lab {
    pub fn swatch(self, id: u32) -> Option<Swatch> {
        self.library
            .with(|library| library.iter().find(|s| s.id == id).cloned())
    }

    /// Where a swatch sits in the list, which is what places its row.
    pub fn index_of(self, id: u32) -> usize {
        self.library
            .with(|library| library.iter().position(|s| s.id == id))
            .unwrap_or(0)
    }

    /// Selects a swatch and makes it the colour being edited.
    pub fn apply(self, id: u32) {
        if let Some(swatch) = self.swatch(id) {
            self.selected.set(Some(id));
            self.pick(swatch.paint);
        }
    }

    fn insert(self, at: usize, name: String, paint: Paint) -> u32 {
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        self.library.update(|library| {
            let at = at.min(library.len());
            library.insert(at, Swatch { id, name, paint });
        });
        self.selected.set(Some(id));
        id
    }

    /// Adds the colour being edited at the end of the library and starts naming it.
    pub fn add_current(self) -> u32 {
        let paint = self.paint.get_untracked();
        let count = self.library.with_untracked(Vec::len);
        let id = self.insert(count, format!("Swatch {}", count + 1), paint);
        self.renaming.set(Some(id));
        id
    }

    /// Adds every step of the scale, named after the step.
    pub fn add_scale(self, steps: Vec<(u16, Paint)>) {
        let count = self.library.with_untracked(Vec::len);
        for (offset, (step, paint)) in steps.into_iter().enumerate() {
            self.insert(count + offset, format!("Scale {step}"), paint);
        }
    }

    pub fn rename(self, id: u32, name: String) {
        let name = name.trim().to_owned();
        if !name.is_empty() {
            self.library.update(|library| {
                if let Some(swatch) = library.iter_mut().find(|s| s.id == id) {
                    swatch.name = name;
                }
            });
        }
        self.renaming.set(None);
    }

    /// Puts a copy right below the original.
    pub fn duplicate(self, id: u32) {
        if let Some(swatch) = self.swatch(id) {
            let at = self.index_of(id) + 1;
            self.insert(at, format!("{} copy", swatch.name), swatch.paint);
        }
    }

    /// Removes a swatch, with a toast that can put it back where it was.
    pub fn delete(self, id: u32) {
        let Some(swatch) = self.swatch(id) else {
            return;
        };
        let at = self.index_of(id);
        self.library
            .update(|library| library.retain(|s| s.id != id));
        if self.selected.get_untracked() == Some(id) {
            self.selected.set(None);
        }
        if let Some(toasts) = self.toasts {
            let name = swatch.name.clone();
            toasts.push(
                Toast::new(format!("Deleted “{name}”"))
                    .description(format!("{} left the library.", swatch.paint.to_hex()))
                    .action("Undo", move || self.restore(at, swatch.clone())),
            );
        }
    }

    fn restore(self, at: usize, swatch: Swatch) {
        self.library.update(|library| {
            if library.iter().all(|s| s.id != swatch.id) {
                library.insert(at.min(library.len()), swatch);
            }
        });
    }

    /// The library swatch closest to the colour, and how far it is.
    pub fn nearest(self) -> Option<(String, f64)> {
        let rgb = self.paint.get().rgb();
        self.library.with(|library| {
            library
                .iter()
                .map(|s| (s.name.clone(), s.paint.rgb().delta_e(rgb)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
        })
    }
}
