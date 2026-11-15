//! Frames as SMPTE timecode. Positions on the timeline are whole frames at the project's rate;
//! every place one is shown uses this one zero-padded format, so a readout never changes width.

use super::data::{FPS, TC_START};

/// `HH:MM:SS:FF` for a frame count, with no offset.
pub fn span(frames: i64) -> String {
    let sign = if frames < 0 { "-" } else { "" };
    let frames = frames.abs();
    let (ff, seconds) = (frames % FPS, frames / FPS);
    format!(
        "{sign}{:02}:{:02}:{:02}:{ff:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// The record timecode of a timeline frame: the timeline starts at one hour, as in a broadcast
/// master.
pub fn record(frame: i64) -> String {
    span(TC_START + frame)
}

/// A change in length, always signed so the readout keeps its width: `+00:00:01:04`.
pub fn delta(frames: i64) -> String {
    if frames < 0 {
        span(frames)
    } else {
        format!("+{}", span(frames))
    }
}

/// A ruler label: minutes, seconds and, where the ticks are closer than a second, frames.
pub fn ruler(frame: i64, with_frames: bool) -> String {
    let full = record(frame);
    if with_frames {
        full
    } else {
        full[..8].to_owned()
    }
}
