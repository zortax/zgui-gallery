use zgui::geom::{Device as Dev, DevicePx, Size};
use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui_ui::prelude::*;

use super::active_item::ActiveItem;
use super::data::{DEVICES, initial_parts};
use super::drafts::Drafts;
use super::drag::Drag;
use super::geometry::{Span, layout};
use super::model::{Device, Part, Seg, SegKey};
use super::plan::{preview, segments};
use super::run::Run;

/// The disks and everything the person is doing to them. Every field is a handle, so the
/// struct is `Copy` and travels into every listener. Its methods (here and in `operations.rs`,
/// `drag.rs`, `drafts.rs`, `apply.rs` and `keys.rs`) are the only code that changes it.
#[derive(Copy, Clone)]
pub struct Partitioner {
    /// The partitions as they are on disk.
    pub base: RwSignal<Vec<Part>, LocalStorage>,
    /// What is queued, oldest first.
    pub ops: RwSignal<Vec<super::model::Op>, LocalStorage>,
    /// The partitions once the queue is applied.
    pub preview: Memo<Vec<Part>>,
    /// A boundary being dragged on the bar.
    pub drag: RwSignal<Option<Drag>, LocalStorage>,
    /// The preview with the drag in progress laid over it: what the bar and the table show.
    pub live: Memo<Vec<Part>>,
    /// The device shown, by index into `DEVICES`.
    pub device: RwSignal<usize, LocalStorage>,
    pub selected: RwSignal<Option<SegKey>, LocalStorage>,
    /// The shown device's bar, in disk order.
    pub segs: Memo<Vec<Seg>>,
    /// The shown device's pieces without the drag: the table's rows, which keep their places
    /// while an edge is dragged and show the drag's sizes in them.
    pub rows: Memo<Vec<Seg>>,
    /// Where each piece of the bar is drawn.
    pub geometry: Memo<Vec<(SegKey, Span)>>,
    pub root: NodeRef,
    pub bar: NodeRef,
    /// The table, which keeps the focus for the bar too, and the row it names as active.
    pub table_port: NodeRef,
    pub active_row: ActiveItem,
    pub queue_port: NodeRef,
    bar_size: Signal<Option<Size<DevicePx, Dev>>, LocalStorage>,
    pub drafts: Drafts,
    pub run: Run,
    pub(super) next_id: StoredValue<u32, LocalStorage>,
    /// The window's clock, taken while the block is built: listeners run outside its scope.
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
    pub(super) toasts: StoredValue<Option<ToastQueue>, LocalStorage>,
}

impl Partitioner {
    pub fn new() -> Self {
        let base = RwSignal::new_local(initial_parts());
        let ops = RwSignal::new_local(Vec::new());
        let drag = RwSignal::new_local(None::<Drag>);
        let device = RwSignal::new_local(0);
        let preview = Memo::new(move |_| base.with(|b| ops.with(|o| preview(b, o))));
        let live = Memo::new(move |_| {
            let mut parts = preview.get();
            if let Some(d) = drag.get()
                && let Some(part) = parts.iter_mut().find(|p| p.id == d.part)
            {
                (part.start, part.size) = (d.start, d.size);
            }
            parts
        });
        let segs = Memo::new(move |_| live.with(|parts| segments(device.get(), parts)));
        let rows = Memo::new(move |_| preview.with(|parts| segments(device.get(), parts)));
        // While a boundary is dragged, everything outside the two pieces it divides keeps the
        // place it had when the press began, so only the dragged edge moves.
        let geometry = Memo::new(move |_| {
            segs.with(|segs| match drag.get() {
                Some(d) => d.layout(segs),
                None => layout(segs),
            })
        });
        let bar = NodeRef::new();
        let next_id = initial_parts().len() as u32 + 1;

        Self {
            base,
            ops,
            preview,
            drag,
            live,
            device,
            selected: RwSignal::new_local(Some(SegKey::Part(3))),
            segs,
            rows,
            geometry,
            root: NodeRef::new(),
            bar,
            table_port: NodeRef::new(),
            active_row: ActiveItem::new(),
            queue_port: NodeRef::new(),
            bar_size: bar.observe_border_size(),
            drafts: Drafts::new(),
            run: Run::new(),
            next_id: StoredValue::new_local(next_id),
            timers: StoredValue::new_local(Timers::current()),
            toasts: StoredValue::new_local(use_toaster()),
        }
    }

    pub fn dev(self) -> &'static Device {
        &DEVICES[self.device.get()]
    }

    /// The bar's width in CSS pixels, tracked.
    pub fn bar_px(self) -> f32 {
        let scale = self.bar.scale();
        self.bar_size.get().map_or(0.0, |size| size.width.0 / scale)
    }

    /// A partition as the bar shows it, tracked.
    pub fn part(self, id: u32) -> Option<Part> {
        self.live
            .with(|parts| parts.iter().find(|p| p.id == id).cloned())
    }

    /// A piece of the shown bar, tracked.
    pub fn seg(self, key: SegKey) -> Option<Seg> {
        self.segs
            .with(|segs| segs.iter().find(|s| s.key == key).cloned())
    }

    /// A row of the table as the drag has it now: free space the drag has taken all of reads
    /// as empty until the drag ends and the row goes.
    pub fn row_seg(self, key: SegKey) -> Option<Seg> {
        self.seg(key).or_else(|| {
            self.rows
                .with(|rows| rows.iter().find(|s| s.key == key).cloned())
                .map(|s| Seg { size: 0, ..s })
        })
    }

    pub fn span(self, key: SegKey) -> Option<Span> {
        self.geometry
            .with(|g| g.iter().find(|(k, _)| *k == key).map(|(_, s)| *s))
    }

    /// The selected piece, when it is still on the shown bar.
    pub fn selected_seg(self) -> Option<Seg> {
        self.selected.get().and_then(|key| self.seg(key))
    }

    /// The selected partition, when a partition is selected.
    pub fn selected_part(self) -> Option<Part> {
        self.selected_seg().and_then(|s| s.part)
    }

    pub fn select(self, key: SegKey) {
        if self.selected.get_untracked() != Some(key) {
            self.selected.set(Some(key));
        }
    }

    /// Selects the piece of the shown bar that holds `mib`, after a change that removed the
    /// piece that was selected.
    pub fn select_at(self, mib: u64) {
        let key = self.segs.with_untracked(|segs| {
            segs.iter()
                .find(|s| s.start <= mib && mib < s.end())
                .or(segs.last())
                .map(|s| s.key)
        });
        self.selected.set(key);
    }

    /// Selects the piece before or after the selected one.
    pub fn step(self, by: isize) {
        let key = self.segs.with_untracked(|segs| {
            let at = segs
                .iter()
                .position(|s| Some(s.key) == self.selected.get_untracked());
            let next = match at {
                Some(at) => at.saturating_add_signed(by).min(segs.len() - 1),
                None => 0,
            };
            segs.get(next).map(|s| s.key)
        });
        if let Some(key) = key {
            self.select(key);
        }
    }

    pub fn show_device(self, index: usize) {
        if self.device.get_untracked() == index {
            return;
        }
        self.drag.set(None);
        self.device.set(index);
        let first = self.segs.with_untracked(|segs| {
            segs.iter()
                .find(|s| s.part.is_some())
                .or(segs.first())
                .map(|s| s.key)
        });
        self.selected.set(first);
    }

    /// How many operations are queued against a device, tracked.
    pub fn pending_on(self, device: usize) -> usize {
        self.ops
            .with(|ops| ops.iter().filter(|o| o.device == device).count())
    }

    pub(super) fn fresh_id(self) -> u32 {
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        id
    }
}
