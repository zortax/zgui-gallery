use std::collections::HashMap;

use gallery_kit::theme::ThemeState; // gallery:hide
use zgui::geom::{Device, DevicePx, Size};
use zgui::prelude::*;

use super::drag::Drag;
use super::geometry::{Arranged, Place, Placed, arrange};
use super::home::Home;
use super::layout::Layout;
use super::panel::PanelId;
use super::presets::{FIRST_FREE_ID, Preset};
use super::targets::TitleWidths;
use super::tree::NodeId;

/// The docking state: the layout and everything about the dock that is not part of it — the
/// preset it came from, the focused panel, a tab being dragged, the windows panels were popped
/// out into. Every field is a handle, so `Dock` is `Copy`, and its methods (here, in
/// `actions.rs`, `drag.rs` and `pop_out.rs`) are the only code that changes it.
#[derive(Copy, Clone)]
pub struct Dock {
    pub layout: RwSignal<Layout, LocalStorage>,
    pub preset: RwSignal<Preset, LocalStorage>,
    pub focused: RwSignal<Option<PanelId>, LocalStorage>,
    pub drag: RwSignal<Option<Drag>, LocalStorage>,
    /// A divider or a floating stack is being moved by hand, so nothing glides meanwhile: the
    /// panels follow the pointer exactly.
    pub gesture: RwSignal<bool, LocalStorage>,
    /// The layout as rectangles, worked out once per change for every view that reads it.
    pub arranged: Memo<Arranged>,
    /// The element the stacks are placed in, and its size as the last frame laid it out.
    pub field: NodeRef,
    field_size: Signal<Option<Size<DevicePx, Device>>, LocalStorage>,
    /// Each panel's title, laid out out of sight in the tabs' font, and its size: what the tab
    /// strips are worked out from, so they fit the theme's type.
    pub rulers: [NodeRef; PanelId::ALL.len()],
    ruler_sizes: [Signal<Option<Size<DevicePx, Device>>, LocalStorage>; PanelId::ALL.len()],
    next: StoredValue<NodeId, LocalStorage>,
    /// Where each panel was last docked, so a closed, floating or popped-out panel goes back there.
    pub(super) homes: StoredValue<HashMap<PanelId, Home>, LocalStorage>,
    /// The windows panels were popped out into.
    pub(super) windows: StoredValue<Vec<(PanelId, WindowHandle)>, LocalStorage>,
    pub(super) opener: StoredValue<Option<Windows>, LocalStorage>,
    /// Each mounted tab, so the arrow keys can move the focus along a strip.
    pub tabs: StoredValue<HashMap<PanelId, NodeRef>, LocalStorage>,
    pub(super) theme: Option<ThemeState>, // gallery:hide
}

impl Dock {
    pub fn new(preset: Preset) -> Self {
        let layout = RwSignal::new_local(preset.layout());
        let field = NodeRef::new();
        let rulers = PanelId::ALL.map(|_| NodeRef::new());
        let dock = Self {
            layout,
            preset: RwSignal::new_local(preset),
            focused: RwSignal::new_local(Some(PanelId::Scene)),
            drag: RwSignal::new_local(None),
            gesture: RwSignal::new_local(false),
            arranged: Memo::new(move |_| layout.with(arrange)),
            field,
            field_size: field.observe_border_size(),
            rulers,
            ruler_sizes: rulers.map(|r| r.observe_border_size()),
            next: StoredValue::new_local(FIRST_FREE_ID),
            homes: StoredValue::new_local(HashMap::new()),
            windows: StoredValue::new_local(Vec::new()),
            opener: StoredValue::new_local(try_use_windows()),
            tabs: StoredValue::new_local(HashMap::new()),
            theme: use_local_context::<ThemeState>(), // gallery:hide
        };
        dock.remember();
        dock
    }

    /// The dock's size in CSS pixels, tracked. Before the first layout it is a guess, which only
    /// sizes the tabs until the real size arrives a frame later.
    pub fn field_px(self) -> (f32, f32) {
        let scale = self.field.scale().max(0.1);
        self.field_size.get().map_or((1100.0, 620.0), |size| {
            (size.width.0 / scale, size.height.0 / scale)
        })
    }

    /// How wide each panel's title is, tracked. Before the first layout it is a guess from the
    /// title's length.
    pub fn titles(self) -> TitleWidths {
        let scale = self.field.scale().max(0.1);
        PanelId::ALL.map(|panel| {
            self.ruler_sizes[panel as usize]
                .get()
                .map_or(7.6 * panel.title().chars().count() as f32, |size| {
                    size.width.0 / scale
                })
        })
    }

    /// A window position in CSS pixels, relative to the dock.
    pub fn local(self, x: f32, y: f32) -> (f32, f32) {
        let scale = self.field.scale().max(0.1);
        self.field.window_bounds().map_or((x, y), |b| {
            (x - b.origin.x.0 / scale, y - b.origin.y.0 / scale)
        })
    }

    /// The stack `id` as placed, tracked.
    pub fn placed(self, id: NodeId) -> Option<Placed> {
        self.arranged.with(|a| a.stack(id).cloned())
    }

    /// Where the stack `panel` is a tab of is, whether `panel` is the tab it shows, and its layer.
    pub fn panel_place(self, panel: PanelId) -> Option<(Place, bool, u32)> {
        self.arranged.with(|a| {
            a.stacks
                .iter()
                .find(|s| s.tabs.contains(&panel))
                .map(|s| (s.place, s.active == panel, s.layer))
        })
    }

    pub fn stack_of(self, panel: PanelId) -> Option<NodeId> {
        self.layout.with(|l| l.stack_of(panel))
    }

    pub fn is_open(self, panel: PanelId) -> bool {
        self.layout.with(|l| l.is_open(panel))
    }

    pub fn is_popped(self, panel: PanelId) -> bool {
        self.layout.with(|l| l.popped.contains(&panel))
    }

    /// Whether the layout differs from the preset it came from. Switching tabs does not count.
    pub fn modified(self) -> bool {
        let pristine = self.preset.get().layout();
        self.layout.with(|l| !l.same_arrangement(&pristine))
    }

    /// Whether the stack showing `panel` holds the focus.
    pub fn focused_stack(self, id: NodeId) -> bool {
        self.focused
            .get()
            .is_some_and(|panel| self.stack_of(panel) == Some(id))
    }

    pub(super) fn mint(self) -> NodeId {
        let id = self.next.get_value();
        self.next.set_value(id + 1);
        id
    }

    /// Notes where every docked panel is, before a change moves any of them.
    pub(super) fn remember(self) {
        let seen = self.layout.with_untracked(Layout::homes);
        self.homes.update_value(|homes| homes.extend(seen));
    }

    /// Changes the layout through `change`, which is handed a way to name new stacks and splits.
    pub(super) fn change(self, change: impl FnOnce(&mut Layout, &mut dyn FnMut() -> NodeId)) {
        self.remember();
        let mut mint = move || self.mint();
        self.layout.update(|l| {
            change(l, &mut mint);
            l.normalise();
        });
    }
}
