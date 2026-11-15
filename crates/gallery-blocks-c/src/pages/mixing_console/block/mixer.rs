use zgui::prelude::*;
use zgui::view::FrameHandle;

use super::channel::Channel;
use super::data::{CHANNEL_DEFS, CHANNELS, FX_RETURN, MASTER, TRACKS, Track};
use super::engine::Engine;
use super::selection::Selection;
use super::taper::{self, MIN_DB};
use super::transport::Transport;

/// Everything the desk knows. Every field is a signal or a stored handle, so `Mixer` is `Copy`
/// and goes to every component as one prop; its methods (here and in `editing.rs`, `rack.rs`
/// and `engine.rs`) are the only code that changes anything.
#[derive(Copy, Clone)]
pub struct Mixer {
    /// The tracks, then the master.
    pub channels: [Channel; CHANNELS],
    pub transport: Transport,
    /// The master sums to mono.
    pub mono: RwSignal<bool, LocalStorage>,
    /// The master is turned down 20 dB, for talking over the mix.
    pub dim: RwSignal<bool, LocalStorage>,
    /// How much the master's limiter is taking off, in dB, as a positive number.
    pub reduction: RwSignal<f64, LocalStorage>,
    /// The master's short-term loudness, in LUFS.
    pub loudness: RwSignal<f64, LocalStorage>,
    pub selection: RwSignal<Selection, LocalStorage>,
    /// The faders a drag, a key or the wheel is moving right now.
    pub adjusting: RwSignal<Selection, LocalStorage>,
    /// Where a Shift-click range starts.
    pub(super) anchor: StoredValue<usize, LocalStorage>,
    /// Each moving fader's gain when the gesture started, so a group keeps its spacing.
    pub(super) grab: StoredValue<Vec<(usize, f64)>, LocalStorage>,
    pub(super) next_id: StoredValue<u32, LocalStorage>,
    /// The simulation's own state, which nothing on screen reads directly.
    pub(super) engine: StoredValue<Engine, LocalStorage>,
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
    /// The pending frame. Dropping it stops the meters.
    pub(super) frame: StoredValue<Option<FrameHandle>, LocalStorage>,
}

impl Mixer {
    pub fn new() -> Self {
        let mut next_id = 0;
        let channels = std::array::from_fn(|at| Channel::new(&CHANNEL_DEFS[at], &mut next_id));
        Self {
            channels,
            transport: Transport::new(),
            mono: RwSignal::new_local(false),
            dim: RwSignal::new_local(false),
            reduction: RwSignal::new_local(0.0),
            loudness: RwSignal::new_local(-60.0),
            selection: RwSignal::new_local(Selection::only(6)),
            adjusting: RwSignal::new_local(Selection::NONE),
            anchor: StoredValue::new_local(6),
            grab: StoredValue::new_local(Vec::new()),
            next_id: StoredValue::new_local(next_id),
            engine: StoredValue::new_local(Engine::default()),
            // Listeners have no window scope, so the timers are taken while the body runs.
            timers: StoredValue::new_local(Timers::current()),
            frame: StoredValue::new_local(None),
        }
    }

    pub fn track(self, channel: usize) -> &'static Track {
        &CHANNEL_DEFS[channel]
    }

    pub fn channel(self, channel: usize) -> Channel {
        self.channels[channel]
    }

    pub fn is_master(channel: usize) -> bool {
        channel == MASTER
    }

    /// Whether the channel can send: every track but the FX return, which the sends feed.
    pub fn can_send(channel: usize) -> bool {
        channel < TRACKS && channel != FX_RETURN
    }

    /// Whether the channel can record: only the tracks with an input.
    pub fn can_arm(channel: usize) -> bool {
        channel < TRACKS && channel != FX_RETURN
    }

    pub fn any_solo(self) -> bool {
        self.channels[..TRACKS].iter().any(|ch| ch.solo.get())
    }

    /// Whether the channel is heard: not muted, and soloed if anything is.
    pub fn audible(self, channel: usize) -> bool {
        let ch = self.channels[channel];
        if ch.mute.get_untracked() {
            return false;
        }
        channel == MASTER
            || ch.solo.get_untracked()
            || !self.channels[..TRACKS]
                .iter()
                .any(|ch| ch.solo.get_untracked())
    }

    /// Whether the strip is drawn dimmed, because something else is soloed.
    pub fn dimmed(self, channel: usize) -> bool {
        channel < TRACKS && self.any_solo() && !self.channels[channel].solo.get()
    }

    // ---- Selection -----------------------------------------------------------------------

    /// A plain click selects the strip alone, Ctrl toggles it in the selection, and Shift takes
    /// every strip from the last one clicked.
    pub fn select(self, channel: usize, modifiers: Modifiers) {
        let now = self.selection.get_untracked();
        let next = if modifiers.control() {
            now.toggled(channel)
        } else if modifiers.shift() {
            Selection::range(self.anchor.get_value(), channel)
        } else {
            Selection::only(channel)
        };
        if !modifiers.shift() {
            self.anchor.set_value(channel);
        }
        self.selection.set(next);
    }

    pub fn select_all(self) {
        self.selection.set(Selection::range(0, TRACKS - 1));
    }

    pub fn clear_selection(self) {
        self.selection.set(Selection::NONE);
    }

    /// The faders that move together with `channel`'s: the selection, when the strip is part
    /// of one, or the channel alone.
    pub fn group_of(self, channel: usize) -> Selection {
        let selection = self.selection.get_untracked();
        if channel != MASTER && selection.contains(channel) && selection.len() > 1 {
            selection
        } else {
            Selection::only(channel)
        }
    }

    // ---- Faders --------------------------------------------------------------------------

    /// Starts moving `channel`'s fader, with its group.
    pub fn begin_gain(self, channel: usize) {
        let group = self.group_of(channel);
        let grab = group
            .iter()
            .map(|at| (at, self.channels[at].gain.get_untracked()))
            .collect();
        self.grab.set_value(grab);
        self.adjusting.set(group);
    }

    /// Moves the grabbed fader to `db`, and every other fader of its group by as much.
    pub fn drag_gain(self, channel: usize, db: f64) {
        let grab = self.grab.with_value(Clone::clone);
        let Some(&(_, start)) = grab.iter().find(|(at, _)| *at == channel) else {
            return;
        };
        let target = taper::snap(db);
        // From the bottom stop there is no level to be relative to, so the others follow by
        // how far the fader moved instead.
        let delta = if start <= MIN_DB {
            target - MIN_DB
        } else {
            target - start
        };
        for (at, from) in grab {
            let to = if at == channel {
                target
            } else if from <= MIN_DB {
                MIN_DB
            } else {
                taper::snap(from + delta)
            };
            self.channels[at].gain.set(to);
        }
    }

    pub fn end_gain(self) {
        self.grab.set_value(Vec::new());
        self.adjusting.set(Selection::NONE);
    }

    /// Moves `channel`'s fader and its group by `delta` dB, as a key or the wheel does.
    pub fn nudge_gain(self, channel: usize, delta: f64) {
        for at in self.group_of(channel).iter() {
            let gain = self.channels[at].gain;
            let from = gain.get_untracked();
            let from = if from <= MIN_DB && delta > 0.0 {
                -60.0 - delta
            } else {
                from
            };
            gain.set(taper::snap(from + delta));
        }
    }

    /// Puts `channel`'s fader, and its group, at `db`.
    pub fn set_gain(self, channel: usize, db: f64) {
        for at in self.group_of(channel).iter() {
            self.channels[at].gain.set(taper::snap(db));
        }
    }

    /// Puts the fader and its group back at unity, as a double-click does.
    pub fn reset_gain(self, channel: usize) {
        self.set_gain(channel, 0.0);
    }

    // ---- Meters --------------------------------------------------------------------------

    pub fn reset_meter(self, channel: usize) {
        self.channels[channel].meter.reset();
    }

    /// Forgets every peak and clip on the desk.
    pub fn reset_meters(self) {
        for ch in self.channels {
            ch.meter.reset();
        }
    }

    pub fn any_clip(self) -> bool {
        self.channels.iter().any(|ch| ch.meter.clip.get())
    }
}
