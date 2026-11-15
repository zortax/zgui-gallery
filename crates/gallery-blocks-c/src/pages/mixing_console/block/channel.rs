use zgui::prelude::*;

use super::data::Track;
use super::plugin::Insert;
use super::taper::MIN_DB;

/// One channel's settings. Every field is a signal handle, so `Channel` is `Copy`; only the
/// [`Mixer`](super::mixer::Mixer)'s methods write them.
#[derive(Copy, Clone)]
pub struct Channel {
    /// The fader, in dB.
    pub gain: RwSignal<f64, LocalStorage>,
    pub pan: RwSignal<f64, LocalStorage>,
    pub sends: [RwSignal<f64, LocalStorage>; 2],
    pub mute: RwSignal<bool, LocalStorage>,
    pub solo: RwSignal<bool, LocalStorage>,
    pub arm: RwSignal<bool, LocalStorage>,
    /// The input, or for the master the output.
    pub route: RwSignal<String, LocalStorage>,
    pub inserts: RwSignal<Vec<Insert>, LocalStorage>,
    pub meter: Meter,
}

/// What a channel's meter shows. The engine writes it on every frame.
#[derive(Copy, Clone)]
pub struct Meter {
    /// The level each side shows, in dB, after the meter's fall-back.
    pub level: [RwSignal<f64, LocalStorage>; 2],
    /// The peak each side holds for a moment before it falls.
    pub hold: [RwSignal<f64, LocalStorage>; 2],
    /// The highest peak since the meter was last reset.
    pub max: RwSignal<f64, LocalStorage>,
    /// Whether the channel has gone over 0 dBFS since the meter was last reset.
    pub clip: RwSignal<bool, LocalStorage>,
}

impl Channel {
    pub fn new(track: &Track, next_id: &mut u32) -> Self {
        let inserts = track
            .inserts
            .iter()
            .map(|&(plugin, bypassed)| {
                *next_id += 1;
                Insert {
                    id: *next_id,
                    plugin,
                    bypassed,
                }
            })
            .collect();
        Self {
            gain: RwSignal::new_local(track.gain),
            pan: RwSignal::new_local(track.pan),
            sends: track.sends.map(RwSignal::new_local),
            mute: RwSignal::new_local(false),
            solo: RwSignal::new_local(false),
            arm: RwSignal::new_local(false),
            route: RwSignal::new_local(track.input.to_owned()),
            inserts: RwSignal::new_local(inserts),
            meter: Meter::new(),
        }
    }

    /// Whether a plug-in of this kind is in the chain and switched on.
    pub fn runs(self, plugin: super::plugin::Plugin) -> bool {
        self.inserts.with_untracked(|inserts| {
            inserts
                .iter()
                .any(|insert| insert.plugin == plugin && !insert.bypassed)
        })
    }
}

impl Meter {
    fn new() -> Self {
        let floor = || RwSignal::new_local(MIN_DB);
        Self {
            level: [floor(), floor()],
            hold: [floor(), floor()],
            max: floor(),
            clip: RwSignal::new_local(false),
        }
    }

    /// Forgets the highest peak and the clip, as a click on either does.
    pub fn reset(self) {
        self.max.set(MIN_DB);
        self.clip.set(false);
    }
}
