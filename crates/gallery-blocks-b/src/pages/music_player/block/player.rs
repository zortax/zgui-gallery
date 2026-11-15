use zgui::prelude::*;

use super::data::{ALBUMS, Album, Track};

/// What happens at the end of a track.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Repeat {
    Off,
    All,
    One,
}

impl Repeat {
    pub fn next(self) -> Self {
        match self {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        }
    }
}

/// The player's state. Every field is a signal handle, so `Player` is `Copy`.
#[derive(Copy, Clone)]
pub struct Player {
    /// The album whose tracks are the queue.
    pub album: RwSignal<usize, LocalStorage>,
    pub track: RwSignal<usize, LocalStorage>,
    /// How far into the track, in seconds.
    pub position: RwSignal<f64, LocalStorage>,
    pub playing: RwSignal<bool, LocalStorage>,
    pub shuffle: RwSignal<bool, LocalStorage>,
    pub repeat: RwSignal<Repeat, LocalStorage>,
    /// From 0 to 100.
    pub volume: RwSignal<f64, LocalStorage>,
    pub liked: RwSignal<Vec<(usize, usize)>, LocalStorage>,
}

impl Player {
    pub fn new() -> Self {
        Self {
            album: RwSignal::new_local(0),
            track: RwSignal::new_local(1),
            position: RwSignal::new_local(74.0),
            playing: RwSignal::new_local(true),
            shuffle: RwSignal::new_local(false),
            repeat: RwSignal::new_local(Repeat::Off),
            volume: RwSignal::new_local(68.0),
            liked: RwSignal::new_local(vec![(0, 1), (2, 0)]),
        }
    }

    pub fn current_album(self) -> Album {
        ALBUMS[self.album.get()]
    }

    pub fn current(self) -> Track {
        self.current_album().tracks[self.track.get()]
    }

    /// Starts an album from its first track.
    pub fn play_album(self, album: usize) {
        self.album.set(album);
        self.play_track(0);
    }

    pub fn play_track(self, track: usize) {
        self.track.set(track);
        self.position.set(0.0);
        self.playing.set(true);
    }

    pub fn toggle(self) {
        self.playing.update(|playing| *playing = !*playing);
    }

    /// The next track: a different one at random when shuffling, otherwise the one after.
    /// At the end of the album it stops, unless the whole album repeats.
    pub fn next(self) {
        let count = ALBUMS[self.album.get_untracked()].tracks.len();
        let at = self.track.get_untracked();
        if self.shuffle.get_untracked() && count > 1 {
            // A fixed stride stands in for a random pick: it visits every track in turn.
            self.play_track((at + 3) % count);
        } else if at + 1 < count {
            self.play_track(at + 1);
        } else if self.repeat.get_untracked() == Repeat::All {
            self.play_track(0);
        } else {
            self.position.set(0.0);
            self.playing.set(false);
        }
    }

    /// Back to the start of the track, or to the track before when it has only just begun.
    pub fn previous(self) {
        if self.position.get_untracked() > 3.0 {
            self.position.set(0.0);
        } else {
            let at = self.track.get_untracked();
            self.play_track(at.saturating_sub(1));
        }
    }

    /// One second of playback.
    pub fn tick(self) {
        if !self.playing.get_untracked() {
            return;
        }
        let length =
            f64::from(ALBUMS[self.album.get_untracked()].tracks[self.track.get_untracked()].length);
        let position = self.position.get_untracked() + 1.0;
        if position < length {
            self.position.set(position);
        } else if self.repeat.get_untracked() == Repeat::One {
            self.position.set(0.0);
        } else {
            self.next();
        }
    }

    pub fn is_liked(self, album: usize, track: usize) -> bool {
        self.liked.with(|liked| liked.contains(&(album, track)))
    }

    pub fn toggle_like(self) {
        let key = (self.album.get_untracked(), self.track.get_untracked());
        self.liked
            .update(|liked| match liked.iter().position(|k| *k == key) {
                Some(i) => {
                    liked.remove(i);
                }
                None => liked.push(key),
            });
    }
}
