//! The fake voice engine: a `request_frame` loop that ages the voices, renders a frame of
//! output for the scope, and moves the meters and the envelope and LFO dots. It runs only
//! while something sounds or a meter is still falling, and stops asking for frames after.

use zgui::prelude::*;
use zgui::vocab::Timestamp;

use super::data::POLYPHONY;
use super::dsp;
use super::format::lfo_hertz;
use super::param::Param;
use super::render;
use super::synth::{FLOOR, Synth};
use super::voice::Voice;

/// How fast the meters fall back, in dB a second, and how long a peak holds.
const FALL: f64 = 24.0;
const HOLD: f64 = 1.5;

#[derive(Clone)]
pub struct Engine {
    voices: Vec<Voice>,
    /// Seconds the engine has run, which drifts the unison voices against each other.
    clock: f64,
    lfo_phase: f64,
    meters: [f64; 2],
    peak: f64,
    peak_age: f64,
    /// The reverb's tail, as a level that rings on after the voices.
    tail: f64,
}

impl Default for Engine {
    fn default() -> Self {
        Self {
            voices: Vec::new(),
            clock: 0.0,
            lfo_phase: 0.0,
            meters: [FLOOR; 2],
            peak: FLOOR,
            peak_age: 0.0,
            tail: 0.0,
        }
    }
}

impl Engine {
    /// Starts a note, taking the oldest voice when every voice is busy.
    pub fn start(&mut self, note: u8, velocity: f64) {
        self.voices.retain(|voice| voice.note != note);
        if self.voices.len() >= POLYPHONY {
            let oldest = self
                .voices
                .iter()
                .position(|v| v.released_at.is_some())
                .unwrap_or(0);
            self.voices.remove(oldest);
        }
        if self.voices.is_empty() && self.meters[0] <= FLOOR {
            // A free-running LFO would be anywhere; a retriggered one starts each phrase.
            self.lfo_phase = 0.0;
        }
        self.voices.push(Voice {
            note,
            velocity: velocity.clamp(0.0, 1.0),
            age: 0.0,
            released_at: None,
        });
    }

    pub fn release(&mut self, note: u8) {
        for voice in self
            .voices
            .iter_mut()
            .filter(|v| v.note == note && v.released_at.is_none())
        {
            voice.released_at = Some(voice.age);
        }
    }
}

impl Synth {
    /// Starts the engine if it is not running.
    pub fn wake(self) {
        if self.frame.with_value(Option::is_none) {
            self.next_frame(None);
        }
    }

    fn next_frame(self, last: Option<Timestamp>) {
        let Some(timers) = self.timers.with_value(Clone::clone) else {
            return;
        };
        let frame = timers.request_frame(move |now| {
            // A slow frame is one larger step, not a slower envelope.
            let dt = last.map_or(0.0, |last| {
                now.saturating_since(last).as_secs_f64().min(0.05)
            });
            if self.simulate(dt) {
                self.next_frame(Some(now));
            } else {
                self.frame.set_value(None);
            }
        });
        self.frame.set_value(Some(frame));
    }

    /// One frame. Returns whether anything is still moving.
    fn simulate(self, dt: f64) -> bool {
        let patch = self.sound.capture();
        let envs = render::envelopes(&patch);
        let mut engine = self.engine.with_value(Clone::clone);
        engine.clock += dt;
        for voice in &mut engine.voices {
            voice.age += dt;
        }
        engine.voices.retain(|voice| voice.level(envs[0]).is_some());
        engine.lfo_phase += lfo_hertz(patch.value(Param::LfoRate), patch.sync) * dt;
        // The preview shows two cycles, so the LFO repeats every two, and its dot stays on them.
        let lfo = dsp::lfo(patch.lfo, engine.lfo_phase.rem_euclid(2.0));
        let frame = render::render(&patch, &engine.voices, engine.clock, lfo);

        // Each figure is written only when it moved, so a dot resting on the sustain, a cutoff
        // nothing modulates and a silent scope wake nothing.
        let live = self.live;
        let newest = engine.voices.last().copied();
        for env in 0..2 {
            put(
                live.env_head[env],
                newest.and_then(|voice| voice.head(envs[env])),
            );
        }
        let sounding = !engine.voices.is_empty();
        let depth = dsp::lfo_depth(patch.value(Param::LfoAmount));
        let lfo_at = (
            (engine.lfo_phase / 2.0).rem_euclid(1.0),
            0.5 + lfo * depth / 2.0,
        );
        put(live.lfo_head, sounding.then_some(lfo_at));
        put(
            live.cutoff,
            sounding.then(|| dsp::frequency_x(frame.cutoff)),
        );
        put(live.voices, engine.voices.len());
        put(
            live.scope,
            if sounding { frame.samples } else { Vec::new() },
        );

        // The reverb rings on after the voices stop, as long as its size says.
        let reverb = if patch.fx_on[2] {
            patch.value(Param::Fx(2, 1)) / 100.0
        } else {
            0.0
        };
        let level = frame.rms[0].max(frame.rms[1]);
        let ring = 0.3 + patch.value(Param::Fx(2, 0)) / 100.0 * 2.5;
        engine.tail = (engine.tail * (-dt / ring).exp()).max(level * reverb);
        let mut busy = sounding || engine.tail > 1e-3;
        for side in 0..2 {
            let db = 20.0
                * (frame.rms[side] * std::f64::consts::SQRT_2 + engine.tail)
                    .max(1e-6)
                    .log10();
            let shown = &mut engine.meters[side];
            *shown = if db >= *shown {
                db
            } else {
                (*shown - FALL * dt).max(db)
            }
            .max(FLOOR);
            busy |= *shown > FLOOR;
            put_db(live.level[side], *shown);
        }
        let loudest = engine.meters[0].max(engine.meters[1]);
        engine.peak_age += dt;
        if loudest >= engine.peak {
            engine.peak = loudest;
            engine.peak_age = 0.0;
        } else if engine.peak_age > HOLD {
            engine.peak = (engine.peak - FALL * dt).max(loudest);
        }
        busy |= engine.peak > FLOOR;
        put_db(live.peak, engine.peak);
        self.engine.set_value(engine);
        busy
    }
}

/// Writes a signal only when the value differs, so its readers wake only for a change.
fn put<T: PartialEq + 'static>(signal: RwSignal<T, LocalStorage>, value: T) {
    if signal.with_untracked(|old| *old != value) {
        signal.set(value);
    }
}

/// Writes a level only when it moved by more than its readout shows.
fn put_db(signal: RwSignal<f64, LocalStorage>, db: f64) {
    if (signal.get_untracked() - db).abs() > 0.05 {
        signal.set(db);
    }
}
