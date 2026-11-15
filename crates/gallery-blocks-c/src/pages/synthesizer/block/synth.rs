use zgui::prelude::*;
use zgui::view::FrameHandle;

use super::engine::Engine;
use super::library::Library;
use super::sound::Sound;

/// Everything the plug-in window knows. Every field is a signal, a group of signals or a stored
/// handle, so `Synth` is `Copy` and goes to every component as one prop; its methods (here and
/// in `library.rs`, `notes.rs` and `engine.rs`) are the only code that changes anything.
#[derive(Copy, Clone)]
pub struct Synth {
    pub sound: Sound,
    pub library: Library,
    pub keys: Keys,
    pub live: Live,
    /// The voices and the meters' memory, which nothing on screen reads directly.
    pub(super) engine: StoredValue<Engine, LocalStorage>,
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
    /// The pending frame. Dropping it stops the engine.
    pub(super) frame: StoredValue<Option<FrameHandle>, LocalStorage>,
}

/// The notes being played, and where the computer keyboard sits.
#[derive(Copy, Clone)]
pub struct Keys {
    /// One bit per MIDI note held by the pointer or a key, which the keyboard lights.
    pub held: RwSignal<u128, LocalStorage>,
    /// The octave of the computer keyboard's A key, which plays a C.
    pub octave: RwSignal<i32, LocalStorage>,
    /// Which letter holds which note, so a key lets go of the note it started even after the
    /// octave moved.
    pub(super) typed: StoredValue<Vec<(char, u8)>, LocalStorage>,
    /// The note under a pressed pointer.
    pub(super) pointer: StoredValue<Option<u8>, LocalStorage>,
}

/// What the engine reports each frame.
#[derive(Copy, Clone)]
pub struct Live {
    /// The output's left and right level, in dBFS, with the meters' fall-back applied.
    pub level: [RwSignal<f64, LocalStorage>; 2],
    /// The highest level of the last moment and a half.
    pub peak: RwSignal<f64, LocalStorage>,
    /// How many notes are sounding, released ones included.
    pub voices: RwSignal<usize, LocalStorage>,
    /// The output's last few milliseconds, for the scope. Empty while the synth is silent.
    pub scope: RwSignal<Vec<f32>, LocalStorage>,
    /// Where the newest note is along the amp and filter envelopes.
    pub env_head: [RwSignal<Option<(f64, f64)>, LocalStorage>; 2],
    /// Where the LFO is along its preview, while it runs.
    pub lfo_head: RwSignal<Option<(f64, f64)>, LocalStorage>,
    /// Where the modulated cutoff is across the filter's plot, while a note sounds.
    pub cutoff: RwSignal<Option<f64>, LocalStorage>,
}

pub const FLOOR: f64 = -60.0;

impl Synth {
    pub fn new() -> Self {
        let library = Library::new();
        let patch = library.loaded.get_untracked();
        Self {
            sound: Sound::new(&patch),
            library,
            keys: Keys {
                held: RwSignal::new_local(0),
                octave: RwSignal::new_local(3),
                typed: StoredValue::new_local(Vec::new()),
                pointer: StoredValue::new_local(None),
            },
            live: Live {
                level: [RwSignal::new_local(FLOOR), RwSignal::new_local(FLOOR)],
                peak: RwSignal::new_local(FLOOR),
                voices: RwSignal::new_local(0),
                scope: RwSignal::new_local(Vec::new()),
                env_head: [RwSignal::new_local(None), RwSignal::new_local(None)],
                lfo_head: RwSignal::new_local(None),
                cutoff: RwSignal::new_local(None),
            },
            engine: StoredValue::new_local(Engine::default()),
            // Listeners have no window scope, so the timers are taken while the body runs.
            timers: StoredValue::new_local(Timers::current()),
            frame: StoredValue::new_local(None),
        }
    }
}
