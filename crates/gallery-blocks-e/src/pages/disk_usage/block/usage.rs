use std::rc::Rc;
use std::sync::Arc;

use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::view::FrameHandle;
use zgui::view::time::IntervalHandle;

use super::data::VOLUMES;
use super::filter::Filter;
use super::frame::Frame;
use super::kind::Kind;
use super::squarify::{Cell, layout};
use super::sunburst::{self, Rings, Segment};
use super::tree::{Id, Sizes, Tree};

pub use super::modes::{Drag, Phase, View, Zoom};

/// The app's state. Every field is a signal or a stored handle, so `Usage` is `Copy` and goes
/// into every listener; its methods (here and in `scanning`, `navigation`, `collecting`,
/// `dragging` and `motion`) are the only code that changes it.
#[derive(Copy, Clone)]
pub struct Usage {
    pub phase: RwSignal<Phase, LocalStorage>,
    pub volume: RwSignal<usize, LocalStorage>,
    trees: StoredValue<Vec<Rc<Tree>>, LocalStorage>,
    /// How many nodes of the volume the scan has reached, in scanning order.
    pub scanned: RwSignal<usize, LocalStorage>,
    /// How many scan steps have run, which times the scan.
    pub ticks: RwSignal<u32, LocalStorage>,
    /// What was deleted on each volume, folders standing for everything inside them.
    pub deleted: RwSignal<Vec<Vec<Id>>, LocalStorage>,
    /// The sizes the scan has counted so far, without what was deleted.
    pub sizes: Memo<Sizes>,
    /// Every volume's size once fully scanned, without what was deleted.
    pub totals: Memo<Vec<u64>>,
    /// The folder the map shows, and the folders it showed before, for Back.
    pub folder: RwSignal<Id, LocalStorage>,
    pub history: RwSignal<Vec<Id>, LocalStorage>,
    pub hovered: RwSignal<Option<Id>, LocalStorage>,
    /// The type filter's chips that are on, by key.
    pub filter: RwSignal<Vec<String>, LocalStorage>,
    pub collected: RwSignal<Vec<Id>, LocalStorage>,
    pub drag: RwSignal<Option<Drag>, LocalStorage>,
    /// A press on an entry that may become a drag: which entry, and where it started.
    pub(super) press: StoredValue<Option<(Id, f32, f32)>, LocalStorage>,
    pub confirming: RwSignal<bool, LocalStorage>,
    /// How many entries, and bytes, the delete dialog asks about. Kept apart from the
    /// collector, so the dialog's text holds while it closes.
    pub asked: RwSignal<(usize, u64), LocalStorage>,
    pub view: RwSignal<View, LocalStorage>,
    /// Where the map starts a zoom from; `None` once it is on its way to rest.
    pub zoom: RwSignal<Option<Zoom>, LocalStorage>,
    /// The map of the folder at the stage's size, and what is drawn on the way to it.
    pub layout: Memo<Arc<Vec<Cell>>>,
    pub frame: RwSignal<Rc<Frame>, LocalStorage>,
    /// The sunburst's segments for the folder shown. Read only while the sunburst shows.
    pub segments: Memo<Arc<Vec<Segment>>>,
    pub stage_size: Memo<(f64, f64)>,
    pub root: NodeRef,
    pub stage: NodeRef,
    pub bin: NodeRef,
    pub(super) scan_clock: StoredValue<Option<IntervalHandle>, LocalStorage>,
    pub(super) motion: StoredValue<Option<FrameHandle>, LocalStorage>,
    pub(super) zoom_frame: StoredValue<Option<FrameHandle>, LocalStorage>,
    /// Set when the next layout is shown at once rather than eased into: a new folder or a
    /// new size.
    pub(super) snap: StoredValue<bool, LocalStorage>,
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
}

impl Usage {
    pub fn new() -> Self {
        let trees: Vec<Rc<Tree>> = VOLUMES.iter().map(|v| Rc::new((v.build)())).collect();
        let deleted = RwSignal::new_local(vec![Vec::new(); VOLUMES.len()]);
        let volume = RwSignal::new_local(0);
        let scanned = RwSignal::new_local(0);
        let trees = StoredValue::new_local(trees);
        let sizes = Memo::new(move |_| {
            let tree = trees.with_value(|t| t[volume.get()].clone());
            deleted.with(|d| Sizes::count(&tree, scanned.get(), &d[volume.get()]))
        });
        let totals = Memo::new(move |_| {
            trees.with_value(|trees| {
                deleted.with(|d| {
                    trees
                        .iter()
                        .zip(d)
                        .map(|(tree, gone)| Sizes::count(tree, tree.len(), gone).bytes(0))
                        .collect()
                })
            })
        });
        let stage = NodeRef::new();
        let measured = stage.observe_content_size();
        let stage_size = Memo::new(move |_| {
            let size = measured.get();
            let scale = f64::from(stage.scale().max(0.01));
            (
                (f64::from(size.width.0) / scale).floor(),
                (f64::from(size.height.0) / scale).floor(),
            )
        });
        let folder = RwSignal::new_local(0);
        let layout = Memo::new(move |_| {
            let tree = trees.with_value(|t| t[volume.get()].clone());
            let (w, h) = stage_size.get();
            Arc::new(sizes.with(|s| layout(&tree, s, folder.get(), w, h)))
        });
        let segments = Memo::new(move |_| {
            let tree = trees.with_value(|t| t[volume.get()].clone());
            Arc::new(sizes.with(|s| sunburst::segments(&tree, s, folder.get())))
        });
        let usage = Self {
            phase: RwSignal::new_local(Phase::Choose),
            volume,
            trees,
            scanned,
            ticks: RwSignal::new_local(0),
            deleted,
            sizes,
            totals,
            folder,
            history: RwSignal::new_local(Vec::new()),
            hovered: RwSignal::new_local(None),
            filter: RwSignal::new_local(Vec::new()),
            collected: RwSignal::new_local(Vec::new()),
            drag: RwSignal::new_local(None),
            press: StoredValue::new_local(None),
            confirming: RwSignal::new_local(false),
            asked: RwSignal::new_local((0, 0)),
            view: RwSignal::new_local(View::Treemap),
            zoom: RwSignal::new_local(None),
            layout,
            frame: RwSignal::new_local(Rc::new(Frame::default())),
            segments,
            stage_size,
            root: NodeRef::new(),
            stage,
            bin: NodeRef::new(),
            scan_clock: StoredValue::new_local(None),
            motion: StoredValue::new_local(None),
            zoom_frame: StoredValue::new_local(None),
            snap: StoredValue::new_local(true),
            timers: StoredValue::new_local(Timers::current()),
        };

        // Each new layout is drawn: at once after a jump, eased into after a change of sizes.
        let follow = RenderEffect::new(move |_| {
            let target = usage.layout.get();
            usage.show(target);
        });
        on_cleanup_local(move || drop(follow));
        usage
    }

    /// The tree of the volume chosen. Tracks the choice.
    pub fn tree(self) -> Rc<Tree> {
        let volume = self.volume.get();
        self.trees.with_value(|t| t[volume].clone())
    }

    pub fn tree_untracked(self) -> Rc<Tree> {
        let volume = self.volume.get_untracked();
        self.trees.with_value(|t| t[volume].clone())
    }

    /// What an entry is called; the root goes by its volume's name. Tracks the volume.
    pub fn name(self, id: Id) -> String {
        if id == 0 {
            VOLUMES[self.volume.get()].name.to_owned()
        } else {
            self.tree().node(id).name.clone()
        }
    }

    /// Where the sunburst's rings are on the stage.
    pub fn rings(self) -> Rings {
        let (w, h) = self.stage_size.get();
        Rings::fit(w, h)
    }

    pub fn rings_untracked(self) -> Rings {
        let (w, h) = self.stage_size.get_untracked();
        Rings::fit(w, h)
    }

    /// Where a volume's scan starts.
    pub fn mount(self, volume: usize) -> &'static str {
        self.trees.with_value(|t| t[volume].mount)
    }

    /// The type filter's chips that are on.
    pub fn filters(self) -> Vec<Filter> {
        self.filter
            .with(|keys| keys.iter().filter_map(|k| Filter::from_key(k)).collect())
    }

    /// Whether the filter leaves out entries of this kind. False while no chip is on.
    pub fn dims(filters: &[Filter], kind: Kind) -> bool {
        !filters.is_empty() && !filters.iter().any(|f| f.matches(kind))
    }

    /// How much of the volume the scan has counted, from 0 to 1.
    pub fn progress(self) -> f64 {
        let total = self.totals.with(|t| t[self.volume.get()]);
        let counted = self.sizes.with(|s| s.bytes(0));
        if total == 0 {
            1.0
        } else {
            (counted as f64 / total as f64).min(1.0)
        }
    }
}
