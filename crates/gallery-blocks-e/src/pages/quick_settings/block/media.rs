use zgui::prelude::*;

use super::data::{START_POSITION, START_TRACK, TRACKS, Track};

/// The media player the flyout shows: which track, whether it plays, and where in it it is.
#[derive(Copy, Clone)]
pub struct Media {
    pub track: RwSignal<usize, LocalStorage>,
    pub playing: RwSignal<bool, LocalStorage>,
    /// Seconds into the track.
    pub position: RwSignal<u32, LocalStorage>,
}

impl Media {
    pub fn new() -> Self {
        Self {
            track: RwSignal::new_local(START_TRACK),
            playing: RwSignal::new_local(true),
            position: RwSignal::new_local(START_POSITION),
        }
    }

    pub fn current(self) -> Track {
        TRACKS[self.track.get()]
    }

    /// One second of playback; the end of a track starts the next.
    pub fn tick(self) {
        if !self.playing.get_untracked() {
            return;
        }
        let length = TRACKS[self.track.get_untracked()].length;
        if self.position.get_untracked() + 1 >= length {
            self.next();
        } else {
            self.position.update(|p| *p += 1);
        }
    }

    pub fn toggle(self) {
        self.playing.update(|playing| *playing = !*playing);
    }

    pub fn next(self) {
        self.track.update(|t| *t = (*t + 1) % TRACKS.len());
        self.position.set(0);
    }

    /// Back to the start of the track, or to the track before when it has only just begun.
    pub fn previous(self) {
        if self.position.get_untracked() > 3 {
            self.position.set(0);
        } else {
            self.track
                .update(|t| *t = (*t + TRACKS.len() - 1) % TRACKS.len());
            self.position.set(0);
        }
    }

    /// How far through the track it is, in percent.
    pub fn progress(self) -> f64 {
        f64::from(self.position.get()) / f64::from(self.current().length) * 100.0
    }
}

/// `m:ss`, the way a player shows a time.
pub fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
