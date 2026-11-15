//! What the viewer shows: the picture at the playhead, worked out from the timeline as plain
//! data the producer thread can take.

use zgui::prelude::*;

use super::clip::{Fx, Track};
use super::editor::Editor;

/// One clip's frame in the picture, with its transform and opacity.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Layer {
    pub media: usize,
    /// The source frame.
    pub frame: i64,
    pub fx: Fx,
}

/// The picture at one timeline frame: its layers, bottom first, and how far below full size
/// to render it.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Picture {
    pub layers: Vec<Layer>,
    pub proxy: u32,
}

impl Editor {
    /// The visible video tracks' clips under the playhead, V1 under V2.
    pub fn picture(self) -> Picture {
        let at = self.playhead.get();
        let lanes = self.lanes.get();
        let layers = self.clips.with(|clips| {
            [Track::V1, Track::V2]
                .into_iter()
                .filter(|t| !lanes[t.index()].hidden)
                .filter_map(|t| clips.iter().find(|c| c.track == t && c.covers(at)))
                .map(|c| Layer {
                    media: c.media,
                    frame: c.source_at(at),
                    fx: c.fx,
                })
                .collect()
        });
        Picture {
            layers,
            proxy: self.proxy.get().divisor(),
        }
    }
}
