use zgui::prelude::*;

use super::data::{LOOP, START, TEMPO};

/// Ticks to a beat, as the position counter counts them.
const TICKS: f64 = 480.0;
/// Frames to a second, for the timecode.
const FPS: f64 = 30.0;
pub const TEMPO_RANGE: (f64, f64) = (40.0, 240.0);

/// The fake transport the levels are simulated from. `Copy`; its methods are the only code that
/// writes it, apart from the engine moving the playhead.
#[derive(Copy, Clone)]
pub struct Transport {
    pub playing: RwSignal<bool, LocalStorage>,
    pub recording: RwSignal<bool, LocalStorage>,
    pub looping: RwSignal<bool, LocalStorage>,
    /// Beats per minute, to two decimals.
    pub tempo: RwSignal<f64, LocalStorage>,
    /// The playhead, in beats from the start of the song.
    pub beats: RwSignal<f64, LocalStorage>,
    /// The processor load, in percent.
    pub cpu: RwSignal<f64, LocalStorage>,
}

impl Transport {
    pub fn new() -> Self {
        Self {
            playing: RwSignal::new_local(true),
            recording: RwSignal::new_local(false),
            looping: RwSignal::new_local(true),
            tempo: RwSignal::new_local(TEMPO),
            beats: RwSignal::new_local(START),
            cpu: RwSignal::new_local(0.0),
        }
    }

    pub fn toggle_play(self) {
        self.playing.update(|on| *on = !*on);
        // Stopping also takes the transport out of record, as a DAW's stop does.
        if !self.playing.get_untracked() {
            self.recording.set(false);
        }
    }

    pub fn toggle_record(self) {
        self.recording.update(|on| *on = !*on);
    }

    pub fn toggle_loop(self) {
        self.looping.update(|on| *on = !*on);
    }

    /// Back to the start of the loop, or of the song when the loop is off.
    pub fn rewind(self) {
        let to = if self.looping.get_untracked() {
            LOOP.0
        } else {
            0.0
        };
        self.beats.set(to);
    }

    pub fn set_tempo(self, bpm: f64) {
        let (min, max) = TEMPO_RANGE;
        self.tempo
            .set(((bpm * 100.0).round() / 100.0).clamp(min, max));
    }

    /// Moves the playhead on by `seconds`, round the loop when it is on.
    pub fn advance(self, seconds: f64) {
        let tempo = self.tempo.get_untracked();
        let mut beats = self.beats.get_untracked() + seconds * tempo / 60.0;
        if self.looping.get_untracked() && beats >= LOOP.1 {
            beats = LOOP.0 + (beats - LOOP.0) % (LOOP.1 - LOOP.0);
        }
        self.beats.set(beats);
    }

    /// `bars.beats.ticks`, zero-padded so the counter never changes width.
    pub fn position(self) -> String {
        let beats = self.beats.get().max(0.0);
        let bar = (beats / 4.0).floor() as u64 + 1;
        let beat = (beats % 4.0).floor() as u64 + 1;
        let ticks = (beats.fract() * TICKS).floor() as u64;
        format!("{bar:03}.{beat}.{ticks:03}")
    }

    /// `HH:MM:SS:FF` at 30 frames a second.
    pub fn timecode(self) -> String {
        let seconds = self.beats.get().max(0.0) * 60.0 / self.tempo.get();
        let frames = (seconds * FPS).floor() as u64;
        let (ff, total) = (frames % FPS as u64, frames / FPS as u64);
        format!(
            "{:02}:{:02}:{:02}:{ff:02}",
            total / 3600,
            total / 60 % 60,
            total % 60
        )
    }
}
