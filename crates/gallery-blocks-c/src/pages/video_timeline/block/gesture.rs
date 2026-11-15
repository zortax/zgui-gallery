//! Dragging in the lanes: a press on a clip selects it and, once the pointer travels, moves it;
//! a press near either end trims that end; with the razor, a press cuts. The clips change as the
//! pointer moves, and the whole drag is recorded as one step when the button comes up.

use zgui::prelude::*;

use super::clip::Clip;
use super::cut;
use super::editor::Editor;
use super::hit::{Side, Zone};
use super::kinds::Tool;

/// How far the pointer travels before a press on a clip becomes a move, in pixels.
const SLOP: f64 = 4.0;

#[derive(Clone, PartialEq, Debug)]
pub enum Gesture {
    /// Pressed on a clip, not yet moved far enough to drag it.
    Press { id: u32, x: f64, y: f64, grab: f64 },
    /// Moving a clip and its partner; `grab` is how many frames into the clip it was held.
    Move {
        id: u32,
        group: Vec<u32>,
        grab: f64,
        origin: Vec<Clip>,
    },
    Trim {
        id: u32,
        group: Vec<u32>,
        side: Side,
        origin: Vec<Clip>,
    },
}

impl Editor {
    /// A press in the lanes. Returns whether a drag started, so the lanes capture the pointer.
    pub fn press(self, x: f64, y: f64) -> bool {
        let hit = self.hit(x, y);
        let Some((clip, zone)) = hit else {
            self.select(None);
            return false;
        };
        // A clip, or a partner, on a locked track is selected but not changed.
        let group = self.group(clip.id);
        let locked = !self.editable(clip.id);
        if self.tool.get_untracked() == Tool::Razor {
            if !locked {
                let frame = self.razor_frame(x);
                self.razor_at(clip.id, frame);
            }
            return false;
        }
        self.select(Some(clip.id));
        if locked {
            return false;
        }
        let origin = self.clips.get_untracked();
        let gesture = match zone {
            Zone::Body => {
                let grab = self.view.get_untracked().frame_at(x) - clip.start as f64;
                Gesture::Press {
                    id: clip.id,
                    x,
                    y,
                    grab,
                }
            }
            Zone::Edge(side) => {
                Editor::put(self.active, group.clone());
                Gesture::Trim {
                    id: clip.id,
                    group,
                    side,
                    origin,
                }
            }
        };
        self.gesture.set_value(Some(gesture));
        true
    }

    /// The pointer moved with the button down.
    pub fn drag(self, x: f64, y: f64) {
        let Some(gesture) = self.gesture.get_value() else {
            return;
        };
        match gesture {
            Gesture::Press {
                id,
                x: x0,
                y: y0,
                grab,
            } => {
                if (x - x0).abs() + (y - y0).abs() >= SLOP {
                    let group = self.group(id);
                    Editor::put(self.active, group.clone());
                    let origin = self.clips.get_untracked();
                    self.gesture.set_value(Some(Gesture::Move {
                        id,
                        group,
                        grab,
                        origin,
                    }));
                    self.drag(x, y);
                }
            }
            Gesture::Move {
                id,
                group,
                grab,
                origin,
            } => self.drag_move(id, &group, grab, &origin, x, y),
            Gesture::Trim {
                id,
                group,
                side,
                origin,
            } => self.drag_trim(id, &group, side, &origin, x),
        }
    }

    fn drag_move(self, id: u32, group: &[u32], grab: f64, origin: &[Clip], x: f64, y: f64) {
        let Some(held) = origin.iter().find(|c| c.id == id).copied() else {
            return;
        };
        let wanted = (self.view.get_untracked().frame_at(x) - grab).round() as i64;
        let earliest = origin
            .iter()
            .filter(|c| group.contains(&c.id))
            .map(|c| held.start - c.start)
            .max()
            .unwrap_or(0);
        let mut start = wanted.max(earliest);
        start += self.snap_shift(&[start, start + held.len], group);
        let shift = start.max(earliest) - held.start;
        // Across to another track of the same kind that is open; the partner keeps its track.
        let track = self
            .track_at(y)
            .filter(|t| t.is_video() == held.track.is_video() && !self.locked(*t))
            .unwrap_or(held.track);
        let mut moved = origin.to_vec();
        for c in moved.iter_mut().filter(|c| group.contains(&c.id)) {
            c.start += shift;
            if c.id == id {
                c.track = track;
            }
        }
        Editor::put(self.clips, moved);
    }

    /// The button came up: a move lands, overwriting what it covers, and the drag becomes
    /// one step of undo.
    pub fn release(self) {
        let Some(gesture) = self.gesture.write_value().take() else {
            return;
        };
        match gesture {
            Gesture::Press { .. } => {}
            Gesture::Move { group, origin, .. } => {
                let mut landed = self.clips.get_untracked();
                let placed: Vec<Clip> = landed
                    .iter()
                    .filter(|c| group.contains(&c.id))
                    .copied()
                    .collect();
                let mut fresh = move || self.fresh_id();
                for c in placed {
                    cut::overwrite(&mut landed, c.track, c.start, c.end(), &group, &mut fresh);
                }
                self.record(origin, landed);
            }
            Gesture::Trim { origin, .. } => {
                let trimmed = self.clips.get_untracked();
                self.record(origin, trimmed);
            }
        }
        self.end_gesture();
    }

    /// Escape, or a lost pointer: the clips go back to where the drag found them, and a source
    /// on its way from the bin is dropped nowhere.
    pub fn cancel(self) -> bool {
        if self.bin_drag.with_untracked(Option::is_some) {
            self.bin_cancel();
            return true;
        }
        let Some(gesture) = self.gesture.write_value().take() else {
            return false;
        };
        if let Gesture::Move { origin, .. } | Gesture::Trim { origin, .. } = gesture {
            Editor::put(self.clips, origin);
        }
        self.end_gesture();
        true
    }

    fn end_gesture(self) {
        Editor::put(self.active, Vec::new());
        Editor::put(self.snap, None);
        Editor::put(self.trim, None);
    }
}
