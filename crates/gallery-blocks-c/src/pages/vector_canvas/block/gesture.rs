//! What a press on the canvas becomes: a pan, a move, a rubber band or a new shape, followed
//! until the pointer comes up. The canvas owns the gesture; a shape under the press only
//! records that it was hit.

use zgui::prelude::*;

use super::camera::Camera;
use super::geometry::Rect;
use super::shape::{Kind, Shape};
use super::snap;
use super::studio::{Drag, Studio};
use super::tool::Tool;

/// How far, in screen pixels, a press travels before it is a drag rather than a click.
const SLOP: f64 = 3.0;
/// How close, in screen pixels, an edge comes before it snaps.
pub const SNAP: f64 = 5.0;

pub enum Gesture {
    Pan {
        from: (f64, f64),
        start: Camera,
    },
    Move {
        from: (f64, f64),
        base: Vec<Shape>,
        roots: Vec<u32>,
        start: Rect,
        targets: Vec<Rect>,
        neighbours: Vec<Rect>,
        frame: Option<Rect>,
        moved: bool,
        /// A click on one shape of a larger selection selects just it, if the press never
        /// became a drag.
        narrow: Option<u32>,
    },
    Marquee {
        from: (f64, f64),
        base: Vec<u32>,
        additive: bool,
        /// The frame whose empty space was pressed, selected by a click.
        frame: Option<u32>,
        moved: bool,
    },
    Draw {
        kind: Kind,
        from: (f64, f64),
        id: Option<u32>,
    },
}

impl Gesture {
    pub fn drag(&self) -> Drag {
        match self {
            Gesture::Pan { .. } => Drag::Pan,
            Gesture::Move { .. } => Drag::Move,
            Gesture::Marquee { .. } => Drag::Marquee,
            Gesture::Draw { .. } => Drag::Draw,
        }
    }
}

/// Follows the pointer at `at`, in canvas pixels. A move snaps to the shapes around it unless
/// Ctrl is held and keeps to one axis with Shift; a new shape stays square with Shift.
pub fn drag(studio: Studio, gesture: &mut Gesture, at: (f64, f64), modifiers: Modifiers) {
    let camera = studio.camera.get_untracked();
    let world = camera.to_world(at);
    let far = |from: (f64, f64)| (world.0 - from.0).hypot(world.1 - from.1) * camera.zoom > SLOP;
    match gesture {
        Gesture::Pan { from, start } => studio.camera.set(Camera {
            x: start.x + at.0 - from.0,
            y: start.y + at.1 - from.1,
            ..*start
        }),
        Gesture::Move {
            from,
            base,
            roots,
            start,
            targets,
            neighbours,
            frame,
            moved,
            ..
        } => {
            if !*moved && !far(*from) {
                return;
            }
            *moved = true;
            let (mut dx, mut dy) = (world.0 - from.0, world.1 - from.1);
            // Shift keeps the move to one axis.
            if modifiers.shift() {
                if dx.abs() > dy.abs() {
                    dy = 0.0;
                } else {
                    dx = 0.0;
                }
            }
            let rough = start.offset(dx, dy);
            let (sx, sy) = if studio.snapping.get_untracked() && !modifiers.control() {
                snap::snap_move(rough, targets, SNAP / camera.zoom)
            } else {
                (0.0, 0.0)
            };
            let placed = rough.offset(sx, sy);
            studio.guides.set(snap::guides(placed, targets));
            studio
                .measures
                .set(snap::measures(placed, neighbours, *frame));
            studio.translate_from(base, roots, dx + sx, dy + sy);
        }
        Gesture::Marquee {
            from, base, moved, ..
        } => {
            if !*moved && !far(*from) {
                return;
            }
            *moved = true;
            let band = Rect::spanning(*from, world);
            studio.marquee.set(Some(band));
            let mut picked = base.clone();
            for id in studio.marquee_hits(band) {
                if !picked.contains(&id) {
                    picked.push(id);
                }
            }
            studio.select_only(picked);
        }
        Gesture::Draw { kind, from, id } => {
            if id.is_none() && !far(*from) {
                return;
            }
            let mut to = world;
            if modifiers.shift() {
                let side = (to.0 - from.0).abs().max((to.1 - from.1).abs());
                to = (
                    from.0 + side * (to.0 - from.0).signum(),
                    from.1 + side * (to.1 - from.1).signum(),
                );
            }
            let rect = Rect::spanning(*from, to);
            match id {
                Some(id) => studio.resize_new(*id, rect),
                None => *id = Some(studio.create(*kind, rect)),
            }
        }
    }
}

/// Ends a gesture: a drag that changed the document becomes one step of undo, and a press
/// that never moved is a click.
pub fn release(studio: Studio, gesture: Gesture) {
    studio.guides.set(Vec::new());
    studio.measures.set(Vec::new());
    studio.marquee.set(None);
    match gesture {
        Gesture::Pan { .. } => {}
        Gesture::Move { moved, narrow, .. } => {
            if moved {
                studio.commit();
            } else if let Some(id) = narrow {
                studio.select_only(vec![id]);
            }
        }
        Gesture::Marquee {
            moved,
            frame,
            additive,
            ..
        } => {
            if moved {
                return;
            }
            match (frame, additive) {
                (Some(id), true) => studio.toggle_selected(id),
                (Some(id), false) => studio.select_only(vec![id]),
                (None, false) => studio.clear_selection(),
                (None, true) => {}
            }
        }
        Gesture::Draw { kind, from, id } => {
            let id = id.unwrap_or_else(|| {
                let (w, h) = match kind {
                    Kind::Frame => (390.0, 844.0),
                    Kind::Text => (160.0, 21.0),
                    _ => (100.0, 100.0),
                };
                studio.create(kind, Rect::new(from.0, from.1, w, h))
            });
            studio.tool.set(Tool::Move);
            if kind == Kind::Text {
                studio.editing.set(Some(id));
            } else {
                studio.commit();
            }
        }
    }
}
