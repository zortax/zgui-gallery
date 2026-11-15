//! Adding, removing, ordering and setting up layers.

use zgui::prelude::*;

use super::sprite::{Layer, Sprite};
use super::studio::Studio;

impl Studio {
    pub fn select_layer(self, id: u32) {
        Studio::put(self.layer, id);
    }

    /// Adds an empty layer above the active one and makes it active.
    pub fn add_layer(self) {
        let id = self.fresh_id();
        let above = self.active_position().map_or(0, |at| at + 1);
        self.sprite.update(|s| {
            let name = format!("Layer {}", s.layers.len() + 1);
            s.layers.insert(above, Layer::new(id, name, s.frames.len()));
        });
        self.layer.set(id);
        self.commit();
    }

    pub fn can_delete_layer(self) -> bool {
        self.layers.with(Vec::len) > 1
    }

    /// Removes the active layer; the one below it, or else above it, becomes active.
    pub fn delete_layer(self) {
        let Some(at) = self.active_position() else {
            return;
        };
        if self.sprite.with_untracked(|s| s.layers.len()) < 2 {
            return;
        }
        self.sprite.update(|s| {
            s.layers.remove(at);
        });
        let next = self
            .sprite
            .with_untracked(|s| s.layers[at.saturating_sub(1)].id);
        self.layer.set(next);
        self.renaming.set(None);
        self.commit();
    }

    /// Whether the active layer can go up (towards the top of the stack) or down.
    pub fn can_move_layer(self, up: bool) -> bool {
        let id = self.layer.get();
        self.layers
            .with(|l| match l.iter().position(|l| l.id == id) {
                Some(at) if up => at + 1 < l.len(),
                Some(at) => at > 0,
                None => false,
            })
    }

    /// Moves the active layer one place up or down the stack.
    pub fn move_layer(self, up: bool) {
        let Some(at) = self.active_position() else {
            return;
        };
        let to = if up { at + 1 } else { at.wrapping_sub(1) };
        if to >= self.sprite.with_untracked(|s| s.layers.len()) {
            return;
        }
        self.sprite.update(|s| s.layers.swap(at, to));
        self.commit();
    }

    pub fn toggle_visible(self, id: u32) {
        self.edit_layer(id, |l| l.visible = !l.visible);
        self.commit();
    }

    pub fn toggle_locked(self, id: u32) {
        self.edit_layer(id, |l| l.locked = !l.locked);
        self.commit();
    }

    /// Sets a layer's opacity without recording it; a scrub commits once, when it ends.
    pub fn set_opacity(self, id: u32, percent: f64) {
        let percent = percent.round().clamp(0.0, 100.0) as u8;
        self.edit_layer(id, |l| l.opacity = percent);
    }

    pub fn opacity(self, id: u32) -> f64 {
        self.layers.with(|l| {
            l.iter()
                .find(|l| l.id == id)
                .map_or(0.0, |l| f64::from(l.opacity))
        })
    }

    /// Ends a rename, keeping a new name that is not blank.
    pub fn rename(self, id: u32, name: String) {
        self.renaming.set(None);
        let name = name.trim().to_owned();
        if !name.is_empty() {
            self.edit_layer(id, |l| l.name = name);
            self.commit();
        }
    }

    /// Changes one layer, writing the sprite only when the change changed something.
    fn edit_layer(self, id: u32, change: impl FnOnce(&mut Layer)) {
        let Some(at) = self.sprite.with_untracked(|s| s.position(id)) else {
            return;
        };
        let mut layer = self.sprite.with_untracked(|s| meta(s, at));
        change(&mut layer);
        if self.sprite.with_untracked(|s| meta(s, at) != layer) {
            self.sprite.update(|s| {
                let target = &mut s.layers[at];
                target.name = layer.name;
                target.visible = layer.visible;
                target.locked = layer.locked;
                target.opacity = layer.opacity;
            });
        }
    }
}

/// A layer's settings, with its cels left out, to compare and change cheaply.
fn meta(sprite: &Sprite, at: usize) -> Layer {
    let layer = &sprite.layers[at];
    Layer {
        id: layer.id,
        name: layer.name.clone(),
        visible: layer.visible,
        locked: layer.locked,
        opacity: layer.opacity,
        cels: Vec::new(),
    }
}
