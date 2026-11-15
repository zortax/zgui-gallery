use std::collections::HashSet;
use std::time::Duration;

use zgui::prelude::*;
use zgui::view::time::{IntervalHandle, Timers};
use zgui_editor::{Document, EditorHandle};

use super::data::{FILES_OPEN, LOG_SEED, LOG_STREAM, Level, SCRIPT, SceneNode, scene};
use super::panel::PanelId;

/// One console line.
#[derive(Clone, PartialEq, Debug)]
pub struct LogLine {
    pub id: u32,
    pub time: String,
    pub level: Level,
    pub source: &'static str,
    pub text: String,
}

/// The game's runtime numbers, as the Inspector shows them.
#[derive(Clone, PartialEq, Debug)]
pub struct Stats {
    pub fps: f64,
    pub cpu_ms: f64,
    pub gpu_ms: f64,
    pub draws: u32,
    pub entities: u32,
    pub memory_mb: f64,
    /// The last frame times, oldest first, for the sparkline.
    pub history: Vec<f64>,
}

/// What the panels show and edit: the scene and its selection, the project tree, the console,
/// the runtime numbers, the timeline's playhead and the script. Panels that are popped out into
/// a window of their own read and write the same signals, so both stay in step.
#[derive(Copy, Clone)]
pub struct Studio {
    pub nodes: RwSignal<Vec<SceneNode>, LocalStorage>,
    pub selected: RwSignal<u32, LocalStorage>,
    pub outline_open: RwSignal<HashSet<u32>, LocalStorage>,
    pub files_open: RwSignal<HashSet<u32>, LocalStorage>,
    pub file: RwSignal<u32, LocalStorage>,
    pub log: RwSignal<Vec<LogLine>, LocalStorage>,
    pub follow: RwSignal<bool, LocalStorage>,
    pub stats: RwSignal<Stats, LocalStorage>,
    /// Whether the game runs in the preview; the numbers stand still while it does not.
    pub running: RwSignal<bool, LocalStorage>,
    pub playhead: RwSignal<f64, LocalStorage>,
    /// Whether `menu.rs` has changes that are not saved.
    pub dirty: RwSignal<bool, LocalStorage>,
    pub script: StoredValue<Document, LocalStorage>,
    pub editor: StoredValue<Option<EditorHandle>, LocalStorage>,
    tick: StoredValue<u64, LocalStorage>,
    ticker: StoredValue<Option<IntervalHandle>, LocalStorage>,
}

impl Studio {
    pub fn new() -> Self {
        let log = LOG_SEED
            .iter()
            .enumerate()
            .map(|(i, (time, level, source, text))| LogLine {
                id: i as u32,
                time: (*time).to_owned(),
                level: *level,
                source,
                text: (*text).to_owned(),
            })
            .collect();
        let studio = Self {
            nodes: RwSignal::new_local(scene()),
            selected: RwSignal::new_local(8),
            outline_open: RwSignal::new_local(HashSet::from([1, 9])),
            files_open: RwSignal::new_local(FILES_OPEN.iter().copied().collect()),
            file: RwSignal::new_local(12),
            log: RwSignal::new_local(log),
            follow: RwSignal::new_local(true),
            stats: RwSignal::new_local(Stats {
                fps: 60.0,
                cpu_ms: 4.82,
                gpu_ms: 1.91,
                draws: 42,
                entities: 128,
                memory_mb: 182.4,
                history: (0..32)
                    .map(|i| 16.4 + 0.3 * ((i as f64) * 0.9).sin())
                    .collect(),
            }),
            running: RwSignal::new_local(true),
            playhead: RwSignal::new_local(1.2),
            dirty: RwSignal::new_local(false),
            script: StoredValue::new_local(Document::new(SCRIPT)),
            editor: StoredValue::new_local(None),
            tick: StoredValue::new_local(0),
            ticker: StoredValue::new_local(None),
        };
        // The window's clock, taken while the block is built: the ticker belongs to the block,
        // not to whichever listener happens to restart it.
        let ticker = Timers::current()
            .map(|clock| clock.set_interval(Duration::from_millis(900), move || studio.tick()));
        studio.ticker.set_value(ticker);
        studio
    }

    /// The node called `id`, tracked.
    pub fn node(self, id: u32) -> Option<SceneNode> {
        self.nodes.with(|n| n.iter().find(|n| n.id == id).cloned())
    }

    pub fn edit(self, id: u32, change: impl FnOnce(&mut SceneNode)) {
        self.nodes.update(|nodes| {
            if let Some(node) = nodes.iter_mut().find(|n| n.id == id) {
                change(node);
            }
        });
    }

    pub fn say(self, level: Level, source: &'static str, text: impl Into<String>) {
        let tick = self.tick.get_value();
        let id = self
            .log
            .with_untracked(|l| l.last().map_or(0, |l| l.id + 1));
        let seconds = 8 + tick * 9 / 10;
        let time = format!(
            "14:{:02}:{:02}.{:03}",
            2 + seconds / 60,
            seconds % 60,
            (tick * 377) % 1000
        );
        self.log.update(|log| {
            log.push(LogLine {
                id,
                time,
                level,
                source,
                text: text.into(),
            });
            if log.len() > 400 {
                log.drain(..log.len() - 400);
            }
        });
    }

    /// One beat of the running game: new numbers, and now and then a console line.
    fn tick(self) {
        if !self.running.get_untracked() {
            return;
        }
        let tick = self.tick.get_value() + 1;
        self.tick.set_value(tick);
        let wave = |k: f64| ((tick as f64) * k).sin();
        self.stats.update(|s| {
            let frame = 16.3 + 0.5 * wave(1.7) + 0.25 * wave(0.37);
            s.fps = (1000.0 / frame).min(60.0);
            s.cpu_ms = 4.8 + 0.6 * wave(1.3);
            s.gpu_ms = 1.9 + 0.3 * wave(0.9);
            s.draws = (44.0 + 3.0 * wave(0.7)).round() as u32;
            s.memory_mb = 182.4 + 0.1 * (tick % 40) as f64;
            s.history.push(frame);
            if s.history.len() > 32 {
                s.history.remove(0);
            }
        });
        if tick.is_multiple_of(3) {
            let (level, source, text) = LOG_STREAM[(tick as usize / 3) % LOG_STREAM.len()];
            self.say(level, source, text);
        }
    }

    pub fn set_running(self, running: bool) {
        self.running.set(running);
        if running {
            self.say(Level::Info, "lumen", "Play mode: title_screen.scene");
        } else {
            self.say(Level::Info, "lumen", "Stopped after a clean shutdown");
        }
    }

    /// Whether the document `panel` has changes that are not saved, tracked.
    pub fn dirty_doc(self, panel: PanelId) -> bool {
        match panel {
            PanelId::Script => self.dirty.get(),
            PanelId::Scene => self.nodes.with(|n| *n != scene()),
            _ => false,
        }
    }

    pub fn save(self) {
        if self.dirty.get_untracked() {
            self.dirty.set(false);
            self.say(Level::Info, "lumen", "Saved scripts/menu.rs");
        }
    }
}
