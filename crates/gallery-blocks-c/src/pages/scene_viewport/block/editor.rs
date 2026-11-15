use zgui::prelude::*;
use zgui::view::FrameHandle;

use super::camera::Camera;
use super::data;
use super::history::Step;
use super::model::{Object, Pick, Shading, World};
use super::motion::{Flight, Meter};
use super::outline::Row;

/// What a press on the viewport is doing while the button is held.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Drag {
    Orbit,
    Pan,
}

/// Everything the editor knows. Every field is a signal or stored-value handle, so `Editor` is
/// `Copy`; its methods, in `editing.rs`, `history.rs`, `navigate.rs` and `motion.rs`, are the
/// only code that changes the scene, the selection or the view.
#[derive(Copy, Clone)]
pub struct Editor {
    /// The objects, one per shader slot, in the order the outliner lists them.
    pub objects: RwSignal<Vec<Object>, LocalStorage>,
    pub world: RwSignal<World, LocalStorage>,
    pub pick: RwSignal<Pick, LocalStorage>,
    /// The outliner row the keys are on. It follows `pick`, and also lands on the two folders.
    pub cursor: RwSignal<Row, LocalStorage>,
    /// Outliner folders that are closed.
    pub folded: RwSignal<Vec<Row>, LocalStorage>,
    pub renaming: RwSignal<Option<u32>, LocalStorage>,
    pub camera: RwSignal<Camera, LocalStorage>,
    pub shading: RwSignal<Shading, LocalStorage>,
    pub overlays: RwSignal<bool, LocalStorage>,
    pub drag: RwSignal<Option<Drag>, LocalStorage>,
    /// Frames per second while the viewport is redrawing; `None` while it is idle.
    pub fps: RwSignal<Option<f64>, LocalStorage>,
    /// The viewport's size in CSS pixels, as it was last laid out.
    pub viewport: Signal<(f64, f64), LocalStorage>,
    pub(super) history: RwSignal<Vec<Step>, LocalStorage>,
    pub(super) at: RwSignal<usize, LocalStorage>,
    /// The selection a change made now would be undone back to.
    pub(super) settled: StoredValue<Pick, LocalStorage>,
    pub(super) next_id: StoredValue<u32, LocalStorage>,
    /// Listeners run without a window scope, so the timers are taken while the body runs.
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
    /// The pending frame callback; dropping it stops the loop.
    pub(super) frame: StoredValue<Option<FrameHandle>, LocalStorage>,
    pub(super) flight: StoredValue<Option<Flight>, LocalStorage>,
    pub(super) meter: StoredValue<Meter, LocalStorage>,
}

impl Editor {
    /// Call from a component body: it takes the window's timers from there.
    pub fn new(viewport: Signal<(f64, f64), LocalStorage>) -> Self {
        let objects = data::objects();
        let world = data::WORLD;
        let next = objects.iter().map(|o| o.id).max().unwrap_or(0) + 1;
        let first = objects.get(1).map_or(Pick::Nothing, |o| Pick::Object(o.id));
        Self {
            history: RwSignal::new_local(vec![Step::first(objects.clone(), world, first)]),
            objects: RwSignal::new_local(objects),
            world: RwSignal::new_local(world),
            pick: RwSignal::new_local(first),
            cursor: RwSignal::new_local(Row::of(first)),
            folded: RwSignal::new_local(Vec::new()),
            renaming: RwSignal::new_local(None),
            camera: RwSignal::new_local(data::CAMERA),
            shading: RwSignal::new_local(Shading::Material),
            overlays: RwSignal::new_local(true),
            drag: RwSignal::new_local(None),
            fps: RwSignal::new_local(None),
            viewport,
            at: RwSignal::new_local(0),
            settled: StoredValue::new_local(first),
            next_id: StoredValue::new_local(next),
            timers: StoredValue::new_local(Timers::current()),
            frame: StoredValue::new_local(None),
            flight: StoredValue::new_local(None),
            meter: StoredValue::new_local(Meter::default()),
        }
    }

    /// Sets a signal only when the value differs, so readers of an unchanged value stay asleep.
    pub fn put<T: PartialEq + 'static>(signal: RwSignal<T, LocalStorage>, value: T) {
        if signal.with_untracked(|v| *v != value) {
            signal.set(value);
        }
    }

    pub fn object(self, id: u32) -> Option<Object> {
        self.objects
            .with(|all| all.iter().find(|o| o.id == id).cloned())
    }

    pub fn object_untracked(self, id: u32) -> Option<Object> {
        self.objects
            .with_untracked(|all| all.iter().find(|o| o.id == id).cloned())
    }

    /// The selected object, tracked.
    pub fn selected(self) -> Option<Object> {
        match self.pick.get() {
            Pick::Object(id) => self.object(id),
            _ => None,
        }
    }

    pub fn selected_id(self) -> Option<u32> {
        match self.pick.get() {
            Pick::Object(id) => Some(id),
            _ => None,
        }
    }

    /// The shader slot of the selected object.
    pub fn selected_slot(self) -> Option<usize> {
        let id = self.selected_id()?;
        self.objects.with(|all| all.iter().position(|o| o.id == id))
    }

    pub fn full(self) -> bool {
        self.objects.with(|all| all.len() >= data::SLOTS)
    }
}
