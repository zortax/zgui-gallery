//! Dragging a source from the bin onto the timeline. The bin item holds the pointer; the editor
//! works out where the clip would land and shows it there, and the release edits it in: over
//! what is there, or, with Shift, pushing later clips right.

use zgui::prelude::*;

use super::clip::{Clip, Fx, Track};
use super::cut;
use super::data::MEDIA;
use super::editor::Editor;
use super::kinds::{BinDrag, Landing};
use super::media::Kind;

impl Editor {
    /// The source moved to `at` in the editor, and to `over` in the lanes when it is above them.
    pub fn bin_move(self, media: usize, at: (f64, f64), over: Option<(f64, f64)>, insert: bool) {
        let source = &MEDIA[media];
        let len = source.take.1;
        let landing = over.and_then(|(x, y)| {
            let track = self
                .track_at(y)
                .filter(|t| t.takes(source.kind) && !self.locked(*t))?;
            let start = self.view.get_untracked().frame_at(x).round().max(0.0) as i64;
            let start = (start + self.snap_shift(&[start, start + len], &[])).max(0);
            let sound = (source.kind == Kind::Video && source.sound.is_some())
                .then(|| track.sound())
                .filter(|t| !self.locked(*t));
            Some(Landing {
                media,
                track,
                start,
                len,
                sound,
                insert,
            })
        });
        if landing.is_none() {
            Editor::put(self.snap, None);
        }
        Editor::put(
            self.bin_drag,
            Some(BinDrag {
                media,
                x: at.0,
                y: at.1,
                landing,
            }),
        );
    }

    /// The button came up: the clip goes in where it was shown landing.
    pub fn bin_drop(self) {
        let landing = self.bin_drag.get_untracked().and_then(|d| d.landing);
        self.bin_cancel();
        if let Some(landing) = landing {
            self.land(landing);
        }
    }

    /// Enter on a source: it goes over whatever is at the playhead, on the first open track
    /// that takes it.
    pub fn place_at_playhead(self, media: usize) {
        let source = &MEDIA[media];
        let order = match source.kind {
            Kind::Video => [Track::V1, Track::V2],
            Kind::Title => [Track::V2, Track::V1],
            Kind::Audio => [Track::A2, Track::A1],
        };
        let Some(track) = order.into_iter().find(|t| !self.locked(*t)) else {
            return;
        };
        let sound = (source.kind == Kind::Video && source.sound.is_some())
            .then(|| track.sound())
            .filter(|t| !self.locked(*t));
        self.land(Landing {
            media,
            track,
            start: self.playhead.get_untracked(),
            len: source.take.1,
            sound,
            insert: false,
        });
    }

    fn land(self, landing: Landing) {
        let Landing {
            media,
            track,
            start,
            len,
            sound,
            insert,
        } = landing;
        let src_in = MEDIA[media].take.0;
        let open = self.open_tracks();
        let (picture, partner) = (self.fresh_id(), self.fresh_id());
        let placed = |id, track, link| Clip {
            id,
            media,
            track,
            start,
            len,
            src_in,
            link,
            fx: Fx::default(),
        };
        let landed = self.edit(|clips, fresh| {
            if insert {
                cut::open_gap(clips, start, len, &open, fresh);
            }
            cut::overwrite(clips, track, start, start + len, &[], fresh);
            clips.push(placed(picture, track, sound.map(|_| partner)));
            if let Some(sound) = sound {
                cut::overwrite(clips, sound, start, start + len, &[], fresh);
                clips.push(placed(partner, sound, Some(picture)));
            }
        });
        if landed {
            self.select(Some(picture));
        }
    }

    pub fn bin_cancel(self) {
        Editor::put(self.bin_drag, None);
        Editor::put(self.snap, None);
    }
}
