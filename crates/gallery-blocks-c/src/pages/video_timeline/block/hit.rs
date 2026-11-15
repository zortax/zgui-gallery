//! What is under the pointer in the lanes: the track from the rows' boxes, the clip and the
//! part of it from the zoom. A press uses it to choose a gesture, and a hover to show the
//! cursor, the lit trim handle and the razor line.

use zgui::prelude::*;

use super::clip::{Clip, Track};
use super::editor::Editor;
use super::kinds::Tool;
use super::pointer::span_in;

/// How wide the trim zone at each end of a clip is, in pixels.
const EDGE: f64 = 8.0;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Side {
    Head,
    Tail,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Zone {
    Body,
    Edge(Side),
}

impl Editor {
    /// The track under a point of the lanes.
    pub fn track_at(self, y: f64) -> Option<Track> {
        Track::ALL.into_iter().find(|t| {
            span_in(self.rows[t.index()], self.lanes_node)
                .is_some_and(|(top, bottom)| (top..bottom).contains(&y))
        })
    }

    /// The clip under a point of the lanes, and which part of it.
    pub fn hit(self, x: f64, y: f64) -> Option<(Clip, Zone)> {
        let track = self.track_at(y)?;
        let view = self.view.get_untracked();
        self.clips.with_untracked(|clips| {
            let clip = clips
                .iter()
                .find(|c| c.track == track && (view.x(c.start)..view.x(c.end())).contains(&x))?;
            let (left, right) = (view.x(clip.start), view.x(clip.end()));
            let edge = EDGE.min((right - left) / 4.0);
            let zone = if x - left < edge {
                Zone::Edge(Side::Head)
            } else if right - x < edge {
                Zone::Edge(Side::Tail)
            } else {
                Zone::Body
            };
            Some((*clip, zone))
        })
    }

    /// The pointer moved with no button down: the cursor shows what a press would do, and the
    /// razor shows where it would cut.
    pub fn hover(self, x: f64, y: f64) {
        let hit = self.hit(x, y).filter(|(c, _)| self.editable(c.id));
        let razor = self.tool.get_untracked() == Tool::Razor;
        let cursor = match hit {
            None => None,
            Some(_) if razor => Some("razor"),
            Some((_, Zone::Edge(_))) => Some("trim"),
            Some((_, Zone::Body)) => Some("move"),
        };
        Editor::put(self.cursor, cursor);
        let edge = match hit {
            Some((clip, Zone::Edge(side))) if !razor => Some((clip.id, side)),
            _ => None,
        };
        Editor::put(self.edge, edge);
        let line = hit.filter(|_| razor).map(|(clip, _)| {
            let mut tracks = [false; 4];
            for c in self
                .group(clip.id)
                .iter()
                .filter_map(|id| self.clip_untracked(*id))
            {
                tracks[c.track.index()] = true;
            }
            (self.razor_frame(x), tracks)
        });
        Editor::put(self.razor, line);
    }

    pub fn leave(self) {
        if self.gesture.with_value(Option::is_none) {
            Editor::put(self.cursor, None);
            Editor::put(self.razor, None);
            Editor::put(self.edge, None);
        }
    }

    /// Whether a clip and its partner are all on unlocked tracks, so an edit may change them.
    pub fn editable(self, id: u32) -> bool {
        self.group(id)
            .iter()
            .filter_map(|id| self.clip_untracked(*id))
            .all(|c| !self.locked(c.track))
    }

    /// The frame the razor cuts at for a pointer at `x`: the frame under it, or the playhead
    /// when it is in snapping reach.
    pub(super) fn razor_frame(self, x: f64) -> i64 {
        let frame = self.view.get_untracked().frame_at(x).round() as i64;
        let playhead = self.playhead.get_untracked();
        let reach = 8.0 / self.view.get_untracked().ppf;
        if self.snapping.get_untracked() && ((playhead - frame) as f64).abs() <= reach {
            playhead
        } else {
            frame
        }
    }
}
