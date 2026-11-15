//! The session on the desk: its tracks, where they come from, how they are set when it opens,
//! and the plug-ins the rack offers.

use super::plugin::Plugin;

/// The session's name and format, as the status line shows them.
pub const SESSION: &str = "Midnight Drive";
pub const FORMAT: &str = "48 kHz · 24-bit · Buffer 256 · 5.3 ms";

/// How many tracks the desk has; the master is the channel after them.
pub const TRACKS: usize = 9;
/// The master bus, as a channel index.
pub const MASTER: usize = TRACKS;
/// Every channel, the master included.
pub const CHANNELS: usize = TRACKS + 1;
/// The FX return, which the sends feed. It has no sends of its own and cannot record.
pub const FX_RETURN: usize = 8;

/// How the channel's sound is generated: which drum, part or voice it plays.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Part {
    Kick,
    Snare,
    Hats,
    Bass,
    Keys,
    Pad,
    Lead,
    Backing,
    Return,
    Master,
}

/// One channel as the session opens it.
pub struct Track {
    pub name: &'static str,
    /// The colour of the track in the arrangement. It is content, so it is a literal.
    pub color: &'static str,
    pub part: Part,
    /// Whether the source is stereo; a mono source is placed with the pan law.
    pub stereo: bool,
    pub input: &'static str,
    pub gain: f64,
    pub pan: f64,
    /// The two sends, in dB: the plate reverb and the tempo delay, both on the FX return.
    pub sends: [f64; 2],
    pub inserts: &'static [(Plugin, bool)],
}

const OFF: f64 = super::taper::MIN_DB;

/// The tracks, then the master.
pub const CHANNEL_DEFS: [Track; CHANNELS] = [
    Track {
        name: "Kick",
        color: "#e5484d",
        part: Part::Kick,
        stereo: false,
        input: "In 1",
        gain: -3.5,
        pan: 0.0,
        sends: [OFF, OFF],
        inserts: &[
            (Plugin::Gate, false),
            (Plugin::Eq, false),
            (Plugin::Compressor, false),
        ],
    },
    Track {
        name: "Snare",
        color: "#f76b15",
        part: Part::Snare,
        stereo: false,
        input: "In 2",
        gain: 1.5,
        pan: 4.0,
        sends: [-14.0, OFF],
        inserts: &[(Plugin::Eq, false), (Plugin::Saturator, false)],
    },
    Track {
        name: "Hats",
        color: "#ffc53d",
        part: Part::Hats,
        stereo: false,
        input: "In 3",
        gain: -9.0,
        pan: -22.0,
        sends: [-24.0, OFF],
        inserts: &[(Plugin::Eq, false)],
    },
    Track {
        name: "Bass",
        color: "#46a758",
        part: Part::Bass,
        stereo: false,
        input: "In 4",
        gain: -4.0,
        pan: 0.0,
        sends: [OFF, OFF],
        inserts: &[
            (Plugin::Compressor, false),
            (Plugin::Saturator, true),
            (Plugin::Eq, false),
        ],
    },
    Track {
        name: "Keys",
        color: "#12a594",
        part: Part::Keys,
        stereo: true,
        input: "In 5/6",
        gain: -8.5,
        pan: 14.0,
        sends: [-12.0, -20.0],
        inserts: &[(Plugin::Eq, false), (Plugin::Chorus, false)],
    },
    Track {
        name: "Pad",
        color: "#3e63dd",
        part: Part::Pad,
        stereo: true,
        input: "Bus 3/4",
        gain: -13.0,
        pan: -8.0,
        sends: [-8.0, OFF],
        inserts: &[(Plugin::Eq, false), (Plugin::Chorus, true)],
    },
    Track {
        name: "Lead Vox",
        color: "#8e4ec6",
        part: Part::Lead,
        stereo: false,
        input: "In 7",
        gain: -2.0,
        pan: 0.0,
        sends: [-10.0, -16.0],
        inserts: &[
            (Plugin::Eq, false),
            (Plugin::Compressor, false),
            (Plugin::Saturator, false),
            (Plugin::Delay, true),
        ],
    },
    Track {
        name: "BV",
        color: "#d6409f",
        part: Part::Backing,
        stereo: true,
        input: "In 7/8",
        gain: -10.0,
        pan: 0.0,
        sends: [-6.0, -18.0],
        inserts: &[(Plugin::Eq, false), (Plugin::Compressor, false)],
    },
    Track {
        name: "FX Return",
        color: "#8b8d98",
        part: Part::Return,
        stereo: true,
        input: "Bus 1/2",
        gain: -6.0,
        pan: 0.0,
        sends: [OFF, OFF],
        inserts: &[
            (Plugin::Reverb, false),
            (Plugin::Delay, false),
            (Plugin::Eq, false),
        ],
    },
    Track {
        name: "Master",
        color: "#c2c4cc",
        part: Part::Master,
        stereo: true,
        input: "Out 1/2",
        gain: 0.0,
        pan: 0.0,
        sends: [OFF, OFF],
        inserts: &[
            (Plugin::Eq, false),
            (Plugin::Compressor, false),
            (Plugin::Limiter, false),
        ],
    },
];

/// What a track can record from: the interface's inputs, its pairs and the internal buses.
pub const INPUTS: [&str; 15] = [
    "No input", "In 1", "In 2", "In 3", "In 4", "In 5", "In 6", "In 7", "In 8", "In 1/2", "In 3/4",
    "In 5/6", "In 7/8", "Bus 1/2", "Bus 3/4",
];

/// Where the master can go.
pub const OUTPUTS: [&str; 4] = ["Out 1/2", "Out 3/4", "Phones", "Bounce"];

/// The names of the two sends, as the strips label them.
pub const SENDS: [(&str, &str); 2] = [("A", "Plate reverb"), ("B", "Tempo delay")];

/// How many inserts a channel holds.
pub const SLOTS: usize = 4;

/// The loop the session opens with, in beats: bars 17 to 25.
pub const LOOP: (f64, f64) = (64.0, 96.0);
/// Where the playhead starts, in beats: the downbeat of bar 17.
pub const START: f64 = 64.0;
pub const TEMPO: f64 = 124.0;
