use zgui::prelude::*;
use zgui::view::FrameHandle;

use super::capture::capture;
use super::data::{FUNCS, FuncId};
use super::geometry::Window;
use super::stats::{self, Frames, FuncStats, Sort, SortKey};

/// The frames the timeline shows when the capture opens.
const OPENING: (usize, usize) = (57, 64);

/// Where the pointer is over the timeline, and the span under it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hover {
    pub span: u32,
    pub x: f64,
    pub y: f64,
}

/// How the capture is being looked at. Every field is a signal, a memo or a node handle, so the
/// session is `Copy` and every pane gets the same one; its methods (here, in `navigate.rs` and in
/// `picking.rs`) are the only code that changes it.
#[derive(Clone, Copy)]
pub struct Session {
    /// The part of the capture the timeline shows.
    pub view: RwSignal<Window, LocalStorage>,
    /// The frames picked in the strip, which the statistics and the flame graph cover.
    pub frames: RwSignal<Option<Frames>, LocalStorage>,
    /// The frames under a drag in the strip that has not been let go yet.
    pub picking: RwSignal<Option<Frames>, LocalStorage>,
    pub strip_hover: RwSignal<Option<usize>, LocalStorage>,
    pub hover: RwSignal<Option<Hover>, LocalStorage>,
    pub selected: RwSignal<Option<u32>, LocalStorage>,
    /// The function whose spans are outlined everywhere.
    pub focus: RwSignal<Option<FuncId>, LocalStorage>,
    pub query: RwSignal<String, LocalStorage>,
    pub tab: RwSignal<String, LocalStorage>,
    pub sort: RwSignal<Sort, LocalStorage>,
    pub flame_thread: RwSignal<Vec<String>, LocalStorage>,
    /// Per function, whether it matches the find field; `None` while the field is empty.
    pub matches: Memo<Option<Vec<bool>>>,
    pub match_count: Memo<usize>,
    /// The frames the bottom panel covers: the picked ones, or all of them.
    pub scope: Memo<Frames>,
    pub stats: Memo<Vec<FuncStats>>,
    pub order: Memo<Vec<FuncId>>,
    /// The width of the tracks, in CSS pixels.
    pub width: Memo<f64>,
    pub tracks: NodeRef,
    pub find_field: NodeRef,
    pub(super) glide: StoredValue<Option<FrameHandle>, LocalStorage>,
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
}

impl Session {
    pub fn new() -> Self {
        let capture = capture();
        let frames = RwSignal::new_local(None::<Frames>);
        let query = RwSignal::new_local(String::new());
        let sort = RwSignal::new_local(Sort {
            key: SortKey::SelfTime,
            descending: true,
        });
        let matches = Memo::new(move |_| {
            let query = query.get().trim().to_lowercase();
            (!query.is_empty()).then(|| {
                FUNCS
                    .iter()
                    .map(|f| f.name.contains(&query) || f.source.contains(&query))
                    .collect::<Vec<_>>()
            })
        });
        let match_count = Memo::new(move |_| {
            matches.with(|matches| {
                matches.as_ref().map_or(0, |hit| {
                    capture
                        .spans
                        .iter()
                        .filter(|s| hit[usize::from(s.func)])
                        .count()
                })
            })
        });
        let scope = Memo::new(move |_| frames.get().unwrap_or((0, capture.frames.len() - 1)));
        let stats = Memo::new(move |_| stats::function_stats(capture, scope.get()));
        let order = Memo::new(move |_| stats.with(|rows| stats::order(rows, sort.get())));
        let tracks = NodeRef::new();
        let size = tracks.observe_content_size();
        let width = Memo::new(move |_| f64::from(size.get().width.0 / tracks.scale().max(0.01)));
        let session = Self {
            view: RwSignal::new_local(Window {
                start: 0.0,
                end: capture.duration,
            }),
            frames,
            picking: RwSignal::new_local(None),
            strip_hover: RwSignal::new_local(None),
            hover: RwSignal::new_local(None),
            selected: RwSignal::new_local(None),
            focus: RwSignal::new_local(None),
            query,
            tab: RwSignal::new_local("stats".to_owned()),
            sort,
            flame_thread: RwSignal::new_local(vec!["0".to_owned()]),
            matches,
            match_count,
            scope,
            stats,
            order,
            width,
            tracks,
            find_field: NodeRef::new(),
            glide: StoredValue::new_local(None),
            timers: StoredValue::new_local(Timers::current()),
        };
        // The capture opens on the first slow frames, with a few ordinary ones around them.
        let (first, last) = OPENING;
        session.view.set(Window {
            start: capture.frames[first].start,
            end: capture.frames[last].end,
        });
        session
    }

    /// Whether a function is dimmed by the find field.
    pub fn dimmed(self, func: FuncId) -> bool {
        self.matches
            .with(|m| m.as_ref().is_some_and(|hit| !hit[usize::from(func)]))
    }
}
