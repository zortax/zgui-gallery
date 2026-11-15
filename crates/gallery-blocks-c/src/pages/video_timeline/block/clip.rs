//! What the timeline holds: clips on tracks, and the settings of each track.

use super::data::MEDIA;
use super::media::{Kind, Media};

/// The four tracks, top to bottom. Video tracks stack upward, so V2 is drawn over V1.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Track {
    V2,
    V1,
    A1,
    A2,
}

impl Track {
    pub const ALL: [Track; 4] = [Track::V2, Track::V1, Track::A1, Track::A2];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn is_video(self) -> bool {
        matches!(self, Track::V1 | Track::V2)
    }

    pub fn code(self) -> &'static str {
        match self {
            Track::V2 => "V2",
            Track::V1 => "V1",
            Track::A1 => "A1",
            Track::A2 => "A2",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Track::V2 => "Titles",
            Track::V1 => "Picture",
            Track::A1 => "Dialogue",
            Track::A2 => "Music",
        }
    }

    /// The audio track a video track's sound goes to: V1 to A1, V2 to A2.
    pub fn sound(self) -> Track {
        match self {
            Track::V2 | Track::A2 => Track::A2,
            Track::V1 | Track::A1 => Track::A1,
        }
    }

    /// Whether a clip of `kind` can sit on this track.
    pub fn takes(self, kind: Kind) -> bool {
        match kind {
            Kind::Audio => !self.is_video(),
            Kind::Video | Kind::Title => self.is_video(),
        }
    }
}

/// A track's switches. Video tracks show or hide; audio tracks mute and solo. Every track locks.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub struct Lane {
    pub locked: bool,
    pub hidden: bool,
    pub muted: bool,
    pub solo: bool,
}

/// A clip's effects, as the inspector edits them. Position is in pixels of the 1920 × 1080
/// frame, zoom and opacity in percent, rotation in degrees, speed in percent, volume in dB and
/// pan from −100 (left) to 100.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Fx {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
    pub rotation: f64,
    pub opacity: f64,
    pub speed: f64,
    pub volume: f64,
    pub pan: f64,
}

impl Default for Fx {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            zoom: 100.0,
            rotation: 0.0,
            opacity: 100.0,
            speed: 100.0,
            volume: 0.0,
            pan: 0.0,
        }
    }
}

/// One clip on the timeline: a stretch of a source placed at `start` for `len` frames, reading
/// the source from `src_in` at the clip's speed. A video clip recorded with sound and its sound
/// clip are linked: each names the other.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Clip {
    pub id: u32,
    pub media: usize,
    pub track: Track,
    pub start: i64,
    pub len: i64,
    pub src_in: i64,
    pub link: Option<u32>,
    pub fx: Fx,
}

impl Clip {
    pub fn end(&self) -> i64 {
        self.start + self.len
    }

    pub fn media(&self) -> &'static Media {
        &MEDIA[self.media]
    }

    pub fn covers(&self, frame: i64) -> bool {
        (self.start..self.end()).contains(&frame)
    }

    /// The source frame shown at timeline frame `frame`.
    pub fn source_at(&self, frame: i64) -> i64 {
        self.src_in + self.source_len(frame - self.start)
    }

    /// How many source frames `frames` of the clip read at its speed.
    pub fn source_len(&self, frames: i64) -> i64 {
        (frames as f64 * self.fx.speed / 100.0).round() as i64
    }

    /// The longest the clip may be from its in point before the source runs out.
    pub fn max_len(&self) -> i64 {
        let left = (self.media().frames - self.src_in) as f64;
        (left * 100.0 / self.fx.speed).floor() as i64
    }
}
