//! The edits a command, a key or the inspector makes: selecting, cutting, deleting, track
//! switches, marks and clip settings.

use zgui::prelude::*;

use super::clip::{Clip, Fx, Track};
use super::cut;
use super::editor::Editor;
use super::kinds::Tool;

impl Editor {
    pub fn select(self, id: Option<u32>) {
        Editor::put(self.selected, id);
    }

    pub fn set_tool(self, tool: Tool) {
        Editor::put(self.tool, tool);
        if tool == Tool::Select {
            Editor::put(self.razor, None);
        }
    }

    /// Cuts a clip, and its partner, at a frame.
    pub fn razor_at(self, id: u32, frame: i64) {
        let group = self.group(id);
        self.edit(|clips, fresh| {
            cut::split(clips, frame, |c| group.contains(&c.id), fresh);
        });
    }

    /// Cuts the selected clip at the playhead, or, with nothing selected there, every clip the
    /// playhead crosses on a track that is not locked.
    pub fn split_at_playhead(self) {
        let at = self.playhead.get_untracked();
        let selected = self
            .selected
            .get_untracked()
            .filter(|id| self.clip_untracked(*id).is_some_and(|c| c.covers(at)));
        let group = selected.map(|id| self.group(id));
        let open = self.open_tracks();
        self.edit(|clips, fresh| {
            cut::split(
                clips,
                at,
                |c| match &group {
                    Some(group) => group.contains(&c.id),
                    None => open.contains(&c.track),
                },
                fresh,
            );
        });
    }

    /// Takes the selected clip, and its partner, off the timeline. A ripple delete also closes
    /// the gap, moving later clips on the clip's tracks and their partners' tracks; when that
    /// would run one clip into another, the gap is left and a toast says which.
    pub fn delete_selected(self, ripple: bool) {
        let Some(id) = self.selected.get_untracked() else {
            return;
        };
        let group = self.group(id);
        let taken: Vec<Clip> = group
            .iter()
            .filter_map(|id| self.clip_untracked(*id))
            .collect();
        let Some(first) = taken.first().copied() else {
            return;
        };
        if !self.editable(id) {
            return;
        }
        let open = self.open_tracks();
        let mut blocked = None;
        let deleted = self.edit(|clips, _| {
            cut::remove(clips, &group);
            if ripple {
                let tracks = taken.iter().map(|c| c.track).collect();
                let tracks = cut::ripple_tracks(clips, first.start, tracks, &open);
                let stuck = cut::ripple(clips, first.start, first.len, &tracks).err();
                let find = |id| clips.iter().find(|c: &&Clip| c.id == id).copied();
                blocked = stuck.and_then(|(moving, stays)| Some((find(moving)?, find(stays)?)));
            }
        });
        if !deleted {
            return;
        }
        self.select(None);
        if let Some((moving, stays)) = blocked {
            self.toast(
                "Gap left open",
                format!(
                    "Closing it would run {} into {} on {}.",
                    moving.media().name,
                    stays.media().name,
                    stays.track.code()
                ),
            );
        }
    }

    /// Flips one of a track's switches.
    pub fn toggle_lane(self, track: Track, flip: fn(&mut super::clip::Lane)) {
        self.lanes.update(|lanes| flip(&mut lanes[track.index()]));
        if track.is_video() {
            self.clear_cache();
        }
    }

    pub fn mark_in(self) {
        let at = self.playhead.get_untracked();
        self.marks.update(|m| {
            m.mark_in = Some(at);
            if m.mark_out.is_some_and(|out| out <= at) {
                m.mark_out = None;
            }
        });
    }

    pub fn mark_out(self) {
        let at = self.playhead.get_untracked() + 1;
        self.marks.update(|m| {
            m.mark_out = Some(at);
            if m.mark_in.is_some_and(|i| i >= at) {
                m.mark_in = None;
            }
        });
    }

    pub fn clear_marks(self) {
        Editor::put(self.marks, Default::default());
    }

    /// The clip whose picture the inspector edits: the selected one, unless it is sound.
    pub fn picture_clip(self) -> Option<Clip> {
        self.clip(self.selected.get()?)
            .filter(|c| c.track.is_video())
    }

    /// The clip whose sound the inspector edits: the selected one if it is sound, or else its
    /// partner.
    pub fn sound_clip(self) -> Option<Clip> {
        let clip = self.clip(self.selected.get()?)?;
        if clip.track.is_video() {
            self.clip(clip.link?)
        } else {
            Some(clip)
        }
    }

    /// Changes a clip's settings as a field is dragged. The first change keeps the clips as
    /// they were, and `settle` records the whole drag as one step.
    pub fn adjust(self, ids: &[u32], change: impl Fn(&mut Fx)) {
        if self.pending.with_value(Option::is_none) {
            self.pending.set_value(Some(self.clips.get_untracked()));
        }
        let speed = |c: &Clip| c.fx.speed;
        self.clips.update(|clips| {
            for c in clips.iter_mut().filter(|c| ids.contains(&c.id)) {
                let before = speed(c);
                change(&mut c.fx);
                // A faster clip reads more of its source in the same time: it is shortened
                // when the source would run out.
                if c.fx.speed != before {
                    c.len = c.len.min(c.max_len()).max(cut::MIN_LEN);
                }
            }
        });
    }

    /// Records the changes since the first `adjust` as one step of undo.
    pub fn settle(self) {
        if let Some(before) = self.pending.write_value().take() {
            let after = self.clips.get_untracked();
            self.record(before, after);
        }
    }

    /// Puts a clip's settings back to how it came in.
    pub fn reset_fx(self, id: u32) {
        self.edit(|clips, _| {
            if let Some(c) = clips.iter_mut().find(|c| c.id == id) {
                c.fx = Fx::default();
            }
        });
    }
}
