//! The mixer's controls other than the faders: knobs, the channel buttons and the routing.

use zgui::prelude::*;

use super::data::TRACKS;
use super::mixer::Mixer;
use super::param::Param;

impl Mixer {
    fn signal(self, param: Param) -> RwSignal<f64, LocalStorage> {
        match param {
            Param::Pan(at) => self.channels[at].pan,
            Param::Send(at, bus) => self.channels[at].sends[bus],
        }
    }

    pub fn value(self, param: Param) -> f64 {
        self.signal(param).get()
    }

    pub fn value_untracked(self, param: Param) -> f64 {
        self.signal(param).get_untracked()
    }

    pub fn set(self, param: Param, value: f64) {
        let value = param.clamp(value);
        let signal = self.signal(param);
        if signal.get_untracked() != value {
            signal.set(value);
        }
    }

    pub fn reset(self, param: Param) {
        self.set(param, param.default_value());
    }

    /// Moves a knob by `steps` of its step, as a key or the wheel does. From a send's bottom
    /// stop the first step up lands on −60 dB rather than nowhere.
    pub fn step(self, param: Param, steps: f64) {
        let (min, _) = param.range();
        let from = self.value_untracked(param);
        let to = if matches!(param, Param::Send(..)) && from <= min && steps > 0.0 {
            -60.0
        } else {
            from + steps * param.step()
        };
        self.set(param, to);
    }

    pub fn toggle_mute(self, channel: usize) {
        self.channels[channel].mute.update(|on| *on = !*on);
    }

    pub fn toggle_solo(self, channel: usize) {
        self.channels[channel].solo.update(|on| *on = !*on);
    }

    pub fn toggle_arm(self, channel: usize) {
        if Self::can_arm(channel) {
            self.channels[channel].arm.update(|on| *on = !*on);
        }
    }

    /// The M and S keys act on every selected strip; they all follow the first one's new state.
    pub fn toggle_selected(
        self,
        pick: fn(&super::channel::Channel) -> RwSignal<bool, LocalStorage>,
    ) {
        let selection = self.selection.get_untracked();
        if selection.is_empty() {
            return;
        }
        let Some(first) = selection.iter().find(|at| *at < TRACKS) else {
            return;
        };
        let on = !pick(&self.channels[first]).get_untracked();
        for at in selection.iter().filter(|at| *at < TRACKS) {
            pick(&self.channels[at]).set(on);
        }
    }

    pub fn clear_solos(self) {
        for ch in &self.channels[..TRACKS] {
            ch.solo.set(false);
        }
    }

    pub fn set_route(self, channel: usize, route: String) {
        self.channels[channel].route.set(route);
    }

    pub fn toggle_mono(self) {
        self.mono.update(|on| *on = !*on);
    }

    pub fn toggle_dim(self) {
        self.dim.update(|on| *on = !*on);
    }
}
