//! The project: its sources and the first cut of its timeline.

use super::clip::{Clip, Fx, Track};
use super::media::{Kind, Look, Media, Sound};

/// Frames a second.
pub const FPS: i64 = 24;
/// The timeline's first frame is 01:00:00:00.
pub const TC_START: i64 = 3600 * FPS;
pub const PROJECT: &str = "Harbour Lights";
pub const TIMELINE: &str = "Assembly v3";
pub const FORMAT: &str = "1920 × 1080 · 24p · Rec.709";

const fn tc(h: i64, m: i64, s: i64, f: i64) -> i64 {
    ((h * 60 + m) * 60 + s) * FPS + f
}

pub static MEDIA: [Media; 12] = [
    Media {
        name: "Drone_0412 Coastline",
        kind: Kind::Video,
        frames: tc(0, 0, 24, 0),
        take: (48, 168),
        sound: None,
        look: Look::Horizon,
        colours: [0x6fa8dc, 0xf3d9a4, 0x1d4e6b],
        tc: tc(14, 22, 6, 0),
        lines: ["", ""],
    },
    Media {
        name: "A001_C003 Harbour Wide",
        kind: Kind::Video,
        frames: tc(0, 0, 18, 0),
        take: (24, 144),
        sound: Some(Sound::Ambience),
        look: Look::Horizon,
        colours: [0x9fb8cf, 0xe8e0d0, 0x3a5a6e],
        tc: tc(7, 41, 12, 8),
        lines: ["", ""],
    },
    Media {
        name: "A002_C001 Lighthouse Dusk",
        kind: Kind::Video,
        frames: tc(0, 0, 21, 0),
        take: (72, 216),
        sound: Some(Sound::Ambience),
        look: Look::Horizon,
        colours: [0x2c2f5b, 0xf28c4b, 0x1b2333],
        tc: tc(19, 2, 40, 16),
        lines: ["", ""],
    },
    Media {
        name: "A002_C004 Gulls Slowmo",
        kind: Kind::Video,
        frames: tc(0, 0, 12, 0),
        take: (48, 96),
        sound: None,
        look: Look::Rings,
        colours: [0x8fb3c9, 0xf5f5f0, 0x4b6b80],
        tc: tc(19, 11, 3, 2),
        lines: ["", ""],
    },
    Media {
        name: "B001_C002 Fisherman Interview",
        kind: Kind::Video,
        frames: tc(0, 2, 14, 0),
        take: (1440, 288),
        sound: Some(Sound::Speech),
        look: Look::Bars,
        colours: [0xc8a27a, 0x5a3e2b, 0x2d2420],
        tc: tc(10, 5, 0, 0),
        lines: ["", ""],
    },
    Media {
        name: "B001_C005 Net Mending",
        kind: Kind::Video,
        frames: tc(0, 0, 31, 0),
        take: (120, 168),
        sound: Some(Sound::Ambience),
        look: Look::Rings,
        colours: [0x7a5c3e, 0xd9b26f, 0x3f5c4a],
        tc: tc(10, 31, 44, 12),
        lines: ["", ""],
    },
    Media {
        name: "Drone_0415 Breakwater",
        kind: Kind::Video,
        frames: tc(0, 0, 16, 0),
        take: (96, 192),
        sound: None,
        look: Look::Horizon,
        colours: [0x86b7c9, 0xd7ecef, 0x245b63],
        tc: tc(14, 40, 51, 0),
        lines: ["", ""],
    },
    Media {
        name: "Tide Theme (Score).wav",
        kind: Kind::Audio,
        frames: tc(0, 2, 40, 0),
        take: (0, 1008),
        sound: Some(Sound::Music),
        look: Look::Wave,
        colours: [0x2f9e6e, 0x1d6b4a, 0x0f3326],
        tc: 0,
        lines: ["", ""],
    },
    Media {
        name: "Harbour Ambience.wav",
        kind: Kind::Audio,
        frames: tc(0, 1, 12, 0),
        take: (240, 288),
        sound: Some(Sound::Ambience),
        look: Look::Wave,
        colours: [0x3a9e8c, 0x22685c, 0x10302b],
        tc: 0,
        lines: ["", ""],
    },
    Media {
        name: "VO_Take3.wav",
        kind: Kind::Audio,
        frames: tc(0, 0, 38, 0),
        take: (96, 96),
        sound: Some(Sound::Speech),
        look: Look::Wave,
        colours: [0x6f9e2f, 0x46681d, 0x22330f],
        tc: 0,
        lines: ["", ""],
    },
    Media {
        name: "Title · Harbour Lights",
        kind: Kind::Title,
        frames: tc(0, 10, 0, 0),
        take: (600, 120),
        sound: None,
        look: Look::Title,
        colours: [0x8e5bd6, 0x5b3a96, 0x24183d],
        tc: 0,
        lines: ["HARBOUR LIGHTS", "A FILM BY INES MARTEN"],
    },
    Media {
        name: "Lower Third · Tomas Berg",
        kind: Kind::Title,
        frames: tc(0, 10, 0, 0),
        take: (600, 120),
        sound: None,
        look: Look::Strap,
        colours: [0xb05bd6, 0x743a96, 0x2e183d],
        tc: 0,
        lines: ["TOMAS BERG", "FISHERMAN SINCE 1983"],
    },
];

/// The cut as the editor left it: picture on V1 with titles and a cutaway on V2, the
/// interview's and the shots' own sound on A1, and the score and room tone on A2.
pub fn first_cut() -> Vec<Clip> {
    let clip = |id, media: usize, track, start, len, src_in, link| Clip {
        id,
        media,
        track,
        start,
        len,
        src_in,
        link,
        fx: Fx::default(),
    };
    let quiet = |mut c: Clip, volume| {
        c.fx.volume = volume;
        c
    };
    vec![
        clip(1, 0, Track::V1, 0, 168, 48, None),
        clip(2, 1, Track::V1, 168, 144, 24, Some(20)),
        clip(3, 4, Track::V1, 312, 288, 1440, Some(21)),
        clip(4, 3, Track::V1, 600, 96, 48, None),
        clip(5, 5, Track::V1, 696, 168, 120, Some(22)),
        clip(6, 2, Track::V1, 864, 216, 72, Some(23)),
        clip(7, 6, Track::V1, 1080, 192, 96, None),
        clip(8, 10, Track::V2, 24, 120, 600, None),
        clip(9, 11, Track::V2, 336, 120, 600, None),
        clip(10, 3, Track::V2, 492, 60, 160, None),
        quiet(clip(20, 1, Track::A1, 168, 144, 24, Some(2)), -8.0),
        clip(21, 4, Track::A1, 312, 288, 1440, Some(3)),
        clip(24, 9, Track::A1, 600, 96, 96, None),
        quiet(clip(22, 5, Track::A1, 696, 168, 120, Some(5)), -10.0),
        quiet(clip(23, 2, Track::A1, 864, 216, 72, Some(6)), -6.0),
        quiet(clip(30, 7, Track::A2, 0, 1008, 0, None), -9.0),
        quiet(clip(31, 8, Track::A2, 1008, 264, 240, None), -4.0),
    ]
}
