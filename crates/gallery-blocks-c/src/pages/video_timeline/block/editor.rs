use zgui::prelude::*;
use zgui::view::FrameHandle;
use zgui_ui::prelude::*;

use super::clip::{Clip, Lane, Track};
use super::data;
use super::gesture::Gesture;
use super::hit::Side;
use super::kinds::{BinDrag, BinView, Marks, Proxy, Tool, TrimReadout};
use super::view::View;

/// Everything the editor knows. Every field is a signal, a memo or a stored handle, so `Editor`
/// is `Copy` and reaches every component as one prop. Its methods, here and in `editing.rs`,
/// `history.rs`, `view.rs`, `snap.rs`, `hit.rs`, `gesture.rs`, `bin_drop.rs`, `playback.rs` and
/// `cache.rs`, are the only code that changes anything.
#[derive(Copy, Clone)]
pub struct Editor {
    pub clips: RwSignal<Vec<Clip>, LocalStorage>,
    pub lanes: RwSignal<[Lane; 4], LocalStorage>,
    pub selected: RwSignal<Option<u32>, LocalStorage>,
    pub tool: RwSignal<Tool, LocalStorage>,
    pub snapping: RwSignal<bool, LocalStorage>,
    /// Selecting, moving, trimming and cutting a linked clip takes its partner along.
    pub linked: RwSignal<bool, LocalStorage>,
    pub playhead: RwSignal<i64, LocalStorage>,
    pub marks: RwSignal<Marks, LocalStorage>,
    pub view: RwSignal<View, LocalStorage>,
    /// The zoom alone, so what depends on it does not wake for a scroll.
    pub ppf: Memo<f64>,
    /// The width of the lanes, as last laid out.
    pub width: Signal<f64, LocalStorage>,
    /// The last frame of the last clip.
    pub duration: Memo<i64>,
    pub bin_view: RwSignal<BinView, LocalStorage>,
    pub proxy: RwSignal<Proxy, LocalStorage>,
    /// The clips a drag is moving or trimming, drawn raised.
    pub active: RwSignal<Vec<u32>, LocalStorage>,
    /// The frame a dragged edge has snapped to.
    pub snap: RwSignal<Option<i64>, LocalStorage>,
    /// Where the razor would cut: a frame, and which tracks it cuts through.
    pub razor: RwSignal<Option<(i64, [bool; 4])>, LocalStorage>,
    pub trim: RwSignal<Option<TrimReadout>, LocalStorage>,
    pub bin_drag: RwSignal<Option<BinDrag>, LocalStorage>,
    /// The clip end under the pointer, or being trimmed, lit as a handle.
    pub edge: RwSignal<Option<(u32, Side)>, LocalStorage>,
    /// The pointer's shape over the clips: `move`, `trim` or `razor`.
    pub cursor: RwSignal<Option<&'static str>, LocalStorage>,
    /// How fast the playhead moves, as a multiple of real time: 0 when stopped, negative
    /// backwards.
    pub rate: RwSignal<f64, LocalStorage>,
    /// Stretches of the timeline the viewer has rendered since they last changed.
    pub cached: RwSignal<Vec<(i64, i64)>, LocalStorage>,
    pub caching: RwSignal<bool, LocalStorage>,
    /// How many steps there are to undo and to redo.
    pub steps: RwSignal<(usize, usize), LocalStorage>,
    /// The editor's element, the lanes and each track's row, for turning pointer positions
    /// into frames and tracks.
    pub root: NodeRef,
    pub lanes_node: NodeRef,
    pub rows: [NodeRef; 4],
    /// What a drag in the timeline is doing, if one is under way.
    pub(super) gesture: StoredValue<Option<Gesture>, LocalStorage>,
    pub(super) undo: StoredValue<Vec<Vec<Clip>>, LocalStorage>,
    pub(super) redo: StoredValue<Vec<Vec<Clip>>, LocalStorage>,
    pub(super) next_id: StoredValue<u32, LocalStorage>,
    /// The clips as they were before a field started changing, until the change is recorded.
    pub(super) pending: StoredValue<Option<Vec<Clip>>, LocalStorage>,
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
    /// The pending frame callback. Dropping it stops playback.
    pub(super) frame: StoredValue<Option<FrameHandle>, LocalStorage>,
    /// Frames of travel not yet shown, between ticks.
    pub(super) carry: StoredValue<f64, LocalStorage>,
    pub(super) toasts: Option<ToastQueue>,
}

impl Editor {
    /// Call from a component body: it takes the timers and the toaster from context.
    pub fn new() -> Self {
        let first = data::first_cut();
        let next = first.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        let clips = RwSignal::new_local(first);
        let lanes_node = NodeRef::new();
        let measured = lanes_node.observe_content_size();
        let width = Signal::derive_local(move || {
            f64::from(measured.get().width.0) / f64::from(lanes_node.scale().max(0.01))
        });
        let view = RwSignal::new_local(View::default());
        Self {
            ppf: Memo::new(move |_| view.with(|v| v.ppf)),
            duration: Memo::new(move |_| {
                clips.with(|c| c.iter().map(Clip::end).max().unwrap_or(0))
            }),
            clips,
            lanes: RwSignal::new_local([Lane::default(); 4]),
            selected: RwSignal::new_local(Some(3)),
            tool: RwSignal::new_local(Tool::Select),
            snapping: RwSignal::new_local(true),
            linked: RwSignal::new_local(true),
            playhead: RwSignal::new_local(408),
            marks: RwSignal::new_local(Marks {
                mark_in: Some(312),
                mark_out: Some(600),
            }),
            view,
            width,
            bin_view: RwSignal::new_local(BinView::List),
            proxy: RwSignal::new_local(Proxy::Full),
            active: RwSignal::new_local(Vec::new()),
            gesture: StoredValue::new_local(None),
            snap: RwSignal::new_local(None),
            razor: RwSignal::new_local(None),
            trim: RwSignal::new_local(None),
            bin_drag: RwSignal::new_local(None),
            edge: RwSignal::new_local(None),
            cursor: RwSignal::new_local(None),
            rate: RwSignal::new_local(0.0),
            cached: RwSignal::new_local(vec![(0, 312)]),
            caching: RwSignal::new_local(true),
            steps: RwSignal::new_local((0, 0)),
            root: NodeRef::new(),
            lanes_node,
            rows: std::array::from_fn(|_| NodeRef::new()),
            undo: StoredValue::new_local(Vec::new()),
            redo: StoredValue::new_local(Vec::new()),
            next_id: StoredValue::new_local(next),
            pending: StoredValue::new_local(None),
            // Listeners have no window scope, so the timers are taken while the body runs.
            timers: StoredValue::new_local(Timers::current()),
            frame: StoredValue::new_local(None),
            carry: StoredValue::new_local(0.0),
            toasts: use_toaster(),
        }
    }

    pub fn clip(self, id: u32) -> Option<Clip> {
        self.clips.with(|c| c.iter().find(|c| c.id == id).copied())
    }

    pub fn clip_untracked(self, id: u32) -> Option<Clip> {
        self.clips
            .with_untracked(|c| c.iter().find(|c| c.id == id).copied())
    }

    /// The clip and, with linked selection on, its partner: what an edit of it changes.
    pub fn group(self, id: u32) -> Vec<u32> {
        let partner = self
            .clip_untracked(id)
            .and_then(|c| c.link)
            .filter(|_| self.linked.get_untracked());
        std::iter::once(id).chain(partner).collect()
    }

    /// Whether a clip is selected, itself or as the selected clip's partner.
    pub fn is_selected(self, id: u32) -> bool {
        let Some(selected) = self.selected.get() else {
            return false;
        };
        selected == id
            || (self.linked.get() && self.clip(selected).and_then(|c| c.link) == Some(id))
    }

    pub fn lane(self, track: Track) -> Lane {
        self.lanes.with(|l| l[track.index()])
    }

    pub fn locked(self, track: Track) -> bool {
        self.lanes.with_untracked(|l| l[track.index()].locked)
    }

    /// The tracks edits may change.
    pub fn open_tracks(self) -> Vec<Track> {
        Track::ALL
            .into_iter()
            .filter(|t| !self.locked(*t))
            .collect()
    }

    pub(super) fn fresh_id(self) -> u32 {
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        id
    }

    pub fn toast(self, title: &str, description: String) {
        if let Some(toasts) = self.toasts {
            toasts.push(Toast::new(title).description(description));
        }
    }

    /// Writes a signal only when the value differs, so its readers wake only for a change.
    pub fn put<T: PartialEq + 'static>(signal: RwSignal<T, LocalStorage>, value: T) {
        if signal.with_untracked(|old| *old != value) {
            signal.set(value);
        }
    }
}
