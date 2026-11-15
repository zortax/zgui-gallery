use zgui::prelude::*;

use super::camera::Camera;
use super::data;
use super::geometry::Rect;
use super::history::Step;
use super::shape::{Kind, Rgb, Shape};
use super::snap::Line;
use super::tool::Tool;

/// What the pointer is doing on the canvas, for the cursor and for what hides while it lasts.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Drag {
    Pan,
    Move,
    Resize,
    Rotate,
    Marquee,
    Draw,
}

/// Everything the editor knows. Every field is a signal handle, so `Studio` is `Copy`. Its
/// methods, spread over `selection.rs`, `editing.rs`, `commands.rs`, `create.rs`, `arrange.rs`,
/// `history.rs` and `view.rs`, are the only code that changes the document, the selection or
/// the view; `query.rs` reads them.
#[derive(Copy, Clone)]
pub struct Studio {
    /// The document, bottom of the stack first.
    pub shapes: RwSignal<Vec<Shape>, LocalStorage>,
    /// Selected ids, in the order they were picked.
    pub selection: RwSignal<Vec<u32>, LocalStorage>,
    pub tool: RwSignal<Tool, LocalStorage>,
    pub camera: RwSignal<Camera, LocalStorage>,
    /// The canvas's size in CSS pixels, as it was last laid out.
    pub viewport: Signal<(f64, f64), LocalStorage>,
    /// The shape under the pointer.
    pub hover: RwSignal<Option<u32>, LocalStorage>,
    /// The pointer, in world units, while it is over the canvas.
    pub cursor: RwSignal<Option<(f64, f64)>, LocalStorage>,
    pub drag: RwSignal<Option<Drag>, LocalStorage>,
    pub guides: RwSignal<Vec<Line>, LocalStorage>,
    /// The gaps from the selection to its neighbours while it moves.
    pub measures: RwSignal<Vec<Line>, LocalStorage>,
    /// The rubber band, in world units.
    pub marquee: RwSignal<Option<Rect>, LocalStorage>,
    /// The points placed so far with the pen.
    pub pen: RwSignal<Vec<(f64, f64)>, LocalStorage>,
    /// The text layer being typed into.
    pub editing: RwSignal<Option<u32>, LocalStorage>,
    /// The layer whose name is being edited in the layers panel.
    pub renaming: RwSignal<Option<u32>, LocalStorage>,
    /// Containers folded shut in the layers panel.
    pub collapsed: RwSignal<Vec<u32>, LocalStorage>,
    /// Space is held: a drag pans whatever tool is picked.
    pub spacebar: RwSignal<bool, LocalStorage>,
    /// The page colour; `None` is the editor's own canvas colour.
    pub page: RwSignal<Option<Rgb>, LocalStorage>,
    pub rulers: RwSignal<bool, LocalStorage>,
    pub snapping: RwSignal<bool, LocalStorage>,
    pub(super) history: RwSignal<Vec<Step>, LocalStorage>,
    pub(super) at: RwSignal<usize, LocalStorage>,
    /// The selection a change made now would be undone back to.
    pub(super) settled: StoredValue<Vec<u32>, LocalStorage>,
    pub(super) next_id: StoredValue<u32, LocalStorage>,
    /// What the current press landed on, recorded by the shape or frame label it hit before the
    /// canvas, which owns the gesture, hears it.
    pub(super) pressed: StoredValue<Option<Press>, LocalStorage>,
    pub(super) fitted: StoredValue<bool, LocalStorage>,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Press {
    pub id: u32,
    /// The press was on a frame's name above it, which picks the frame itself.
    pub label: bool,
}

impl Studio {
    pub fn new(viewport: Signal<(f64, f64), LocalStorage>) -> Self {
        let shapes = data::document();
        let next = shapes.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        // Groups start folded in the layers panel, frames open.
        let groups = shapes
            .iter()
            .filter(|s| s.kind == Kind::Group)
            .map(|s| s.id)
            .collect();
        Self {
            history: RwSignal::new_local(vec![Step::first(shapes.clone())]),
            shapes: RwSignal::new_local(shapes),
            selection: RwSignal::new_local(Vec::new()),
            tool: RwSignal::new_local(Tool::Move),
            camera: RwSignal::new_local(Camera::default()),
            viewport,
            hover: RwSignal::new_local(None),
            cursor: RwSignal::new_local(None),
            drag: RwSignal::new_local(None),
            guides: RwSignal::new_local(Vec::new()),
            measures: RwSignal::new_local(Vec::new()),
            marquee: RwSignal::new_local(None),
            pen: RwSignal::new_local(Vec::new()),
            editing: RwSignal::new_local(None),
            renaming: RwSignal::new_local(None),
            collapsed: RwSignal::new_local(groups),
            spacebar: RwSignal::new_local(false),
            page: RwSignal::new_local(None),
            rulers: RwSignal::new_local(true),
            snapping: RwSignal::new_local(true),
            at: RwSignal::new_local(0),
            settled: StoredValue::new_local(Vec::new()),
            next_id: StoredValue::new_local(next),
            pressed: StoredValue::new_local(None),
            fitted: StoredValue::new_local(false),
        }
    }
}
