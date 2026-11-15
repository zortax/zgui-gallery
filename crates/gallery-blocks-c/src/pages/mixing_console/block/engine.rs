//! The meters' engine: a `request_frame` loop that moves the playhead, simulates every channel
//! from its part's envelope and its settings, sums the master through its limiter, and writes
//! the levels the meters draw.

use zgui::prelude::*;
use zgui::vocab::Timestamp;

use super::channel::Meter;
use super::data::{CHANNELS, FX_RETURN, MASTER, TRACKS};
use super::mixer::Mixer;
use super::patterns;
use super::plugin::Plugin;
use super::taper::{MIN_DB, amplitude, decibels};

/// How fast a meter falls back, in dB a second. It rises at once.
const FALL: f64 = 26.0;
/// How long a peak is held before it falls, in seconds, and how fast it falls then.
const HOLD: f64 = 1.6;
const HOLD_FALL: f64 = 14.0;
/// The limiter's ceiling, in dBFS, and how fast it lets go, in dB a second.
const CEILING: f64 = -0.3;
const RELEASE: f64 = 7.0;
/// Tracks add partly in phase, so the bus is this much louder than their summed power alone.
const SUM: f64 = 1.7;
/// How often the slow readouts (processor load and loudness) change, in seconds.
const SLOW: f64 = 0.4;

/// The simulation's state between frames. Nothing on screen reads it; the frame writes what
/// the meters show into the mixer's signals.
#[derive(Clone, Copy)]
pub struct Engine {
    meters: [Ballistics; CHANNELS],
    seed: u64,
    /// The reverb and delay tails on the FX return, as an amplitude.
    tail: f64,
    reduction: f64,
    /// The master's mean power, for the loudness readout.
    power: f64,
    cpu: f64,
    /// Time since the slow readouts last changed.
    since_slow: f64,
}

/// One meter's fall-back and peak hold, per side.
#[derive(Clone, Copy)]
struct Ballistics {
    shown: [f64; 2],
    hold: [f64; 2],
    held_for: [f64; 2],
}

impl Default for Engine {
    fn default() -> Self {
        Self {
            meters: [Ballistics {
                shown: [MIN_DB; 2],
                hold: [MIN_DB; 2],
                held_for: [0.0; 2],
            }; CHANNELS],
            seed: 0x2545_f491_4f6c_dd1d,
            tail: 0.0,
            reduction: 0.0,
            power: 0.0,
            cpu: 12.0,
            since_slow: SLOW,
        }
    }
}

impl Mixer {
    /// Starts the meters if they are not running. They stop by themselves once the transport
    /// is stopped and every meter has fallen to the floor.
    pub fn wake(self) {
        if self.frame.with_value(Option::is_none) {
            self.next_frame(None);
        }
    }

    pub fn toggle_play(self) {
        self.transport.toggle_play();
        self.wake();
    }

    /// Asks for the next frame, steps the simulation by the time that really passed, and asks
    /// again while anything is still moving.
    fn next_frame(self, last: Option<Timestamp>) {
        let Some(timers) = self.timers.with_value(Clone::clone) else {
            return;
        };
        let frame = timers.request_frame(move |now| {
            // A slow frame is one larger step, not slower meters.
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

    /// One frame of the simulation. Returns whether anything is still moving.
    fn simulate(self, dt: f64) -> bool {
        let transport = self.transport;
        let playing = transport.playing.get_untracked();
        if playing {
            transport.advance(dt);
        }
        let beats = transport.beats.get_untracked();
        let mut engine = self.engine.get_value();
        let mut random = Random(engine.seed);
        let mut busy = playing;
        let mut bus = [0.0f64; 2];
        let mut sends = 0.0;

        for at in 0..TRACKS {
            let track = self.track(at);
            let ch = self.channels[at];
            let source = if at == FX_RETURN {
                // The tails rise quickly and ring on after the sends go quiet.
                let rate = if sends > engine.tail { 14.0 } else { 2.0 };
                engine.tail += (sends - engine.tail) * (rate * dt).min(1.0);
                engine.tail * 1.5
            } else if playing {
                patterns::envelope(track.part, beats) * (1.0 + 0.2 * (random.next() - 0.5))
            } else {
                0.0
            };
            let heard = if self.audible(at) { 1.0 } else { 0.0 };
            let post = source * amplitude(ch.gain.get_untracked()) * heard;
            if Self::can_send(at) {
                sends += ch
                    .sends
                    .iter()
                    .map(|send| post * amplitude(send.get_untracked()))
                    .sum::<f64>();
            }
            let (left, right) = pan_law(ch.pan.get_untracked());
            // A stereo source's sides differ a little; a mono one is the same signal placed.
            let spread = |random: &mut Random| {
                if track.stereo {
                    1.0 + 0.16 * (random.next() - 0.5)
                } else {
                    1.0
                }
            };
            let sides = [
                post * left * spread(&mut random),
                post * right * spread(&mut random),
            ];
            for side in 0..2 {
                bus[side] += sides[side] * sides[side];
            }
            busy |= engine.meters[at].update(ch.meter, sides, dt);
        }

        busy |= self.master(&mut engine, bus.map(|power| power.sqrt() * SUM), dt);
        self.slow_readouts(&mut engine, playing, dt);
        engine.seed = random.0;
        self.engine.set_value(engine);
        busy
    }

    /// The master: its fader, mono and dim, then the limiter, then the meter.
    fn master(self, engine: &mut Engine, bus: [f64; 2], dt: f64) -> bool {
        let ch = self.channels[MASTER];
        let mut gain = amplitude(ch.gain.get_untracked());
        if self.dim.get_untracked() {
            gain *= amplitude(-20.0);
        }
        if ch.mute.get_untracked() {
            gain = 0.0;
        }
        let mut sides = bus.map(|side| side * gain);
        if self.mono.get_untracked() {
            let mid = (sides[0] + sides[1]) / 2.0;
            sides = [mid, mid];
        }
        let over = (decibels(sides[0].max(sides[1])) - CEILING).max(0.0);
        let target = if ch.runs(Plugin::Limiter) { over } else { 0.0 };
        engine.reduction = if target >= engine.reduction {
            target
        } else {
            (engine.reduction - RELEASE * dt).max(target)
        };
        let sides = sides.map(|side| side * amplitude(-engine.reduction));
        let power = (sides[0] * sides[0] + sides[1] * sides[1]) / 2.0;
        engine.power += (power - engine.power) * (dt / 1.5).min(1.0);
        let shown = (engine.reduction * 10.0).round() / 10.0;
        if self.reduction.get_untracked() != shown {
            self.reduction.set(shown);
        }
        engine.meters[MASTER].update(ch.meter, sides, dt) || engine.reduction > 0.0
    }

    /// The processor load and the loudness change a few times a second, so they can be read.
    fn slow_readouts(self, engine: &mut Engine, playing: bool, dt: f64) {
        let load = self.active_load();
        let target = if playing {
            7.5 + load
        } else {
            3.0 + load * 0.2
        };
        let mut random = Random(engine.seed ^ 0x9e37_79b9);
        engine.cpu += (target + 3.0 * (random.next() - 0.5) - engine.cpu) * (dt * 3.0).min(1.0);
        engine.since_slow += dt;
        if engine.since_slow < SLOW {
            return;
        }
        engine.since_slow = 0.0;
        self.transport.cpu.set(engine.cpu.round().clamp(0.0, 99.0));
        let lufs = (10.0 * engine.power.max(1e-9).log10() - 3.0).max(-60.0);
        self.loudness.set((lufs * 10.0).round() / 10.0);
    }
}

impl Ballistics {
    /// Moves the meter towards `sides` (linear amplitudes) and writes what changed. Returns
    /// whether it is still above the floor.
    fn update(&mut self, meter: Meter, sides: [f64; 2], dt: f64) -> bool {
        let mut peak = MIN_DB;
        for side in 0..2 {
            let db = decibels(sides[side]);
            peak = peak.max(db);
            let shown = &mut self.shown[side];
            *shown = if db >= *shown {
                db
            } else {
                (*shown - FALL * dt).max(db)
            };
            if *shown >= self.hold[side] {
                self.hold[side] = *shown;
                self.held_for[side] = 0.0;
            } else {
                self.held_for[side] += dt;
                if self.held_for[side] > HOLD {
                    self.hold[side] = (self.hold[side] - HOLD_FALL * dt).max(*shown);
                }
            }
            write(meter.level[side], self.shown[side]);
            write(meter.hold[side], self.hold[side]);
        }
        if peak > meter.max.get_untracked() + 0.05 {
            meter.max.set((peak * 10.0).round() / 10.0);
        }
        if peak > 0.0 && !meter.clip.get_untracked() {
            meter.clip.set(true);
        }
        self.shown.iter().chain(&self.hold).any(|db| *db > MIN_DB)
    }
}

/// Writes a level only when it moved enough to show.
fn write(signal: RwSignal<f64, LocalStorage>, db: f64) {
    if (signal.get_untracked() - db).abs() > 0.02 {
        signal.set(db);
    }
}

/// Constant-power panning, normalised so the centre is unity on both sides.
fn pan_law(pan: f64) -> (f64, f64) {
    let angle = (pan / 50.0 + 1.0) * std::f64::consts::FRAC_PI_4;
    (
        angle.cos() * std::f64::consts::SQRT_2,
        angle.sin() * std::f64::consts::SQRT_2,
    )
}

/// A small linear congruential generator: deterministic, and enough for meter jitter.
struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }
}
