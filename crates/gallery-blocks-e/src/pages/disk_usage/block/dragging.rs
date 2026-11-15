use zgui::prelude::*;

use super::tree::Id;
use super::usage::{Drag, Usage};

/// How far a press travels before it becomes a drag, in CSS pixels.
pub const DRAG_START: f32 = 4.0;

/// Where a window position falls inside `node`, in CSS pixels. Pointer positions are CSS
/// pixels from the window's corner; boxes are device pixels from the last frame.
pub fn local(node: NodeRef, x: f32, y: f32) -> Option<(f32, f32)> {
    let bounds = node.window_bounds()?;
    let scale = node.scale().max(0.01);
    Some((x - bounds.origin.x.0 / scale, y - bounds.origin.y.0 / scale))
}

/// Whether a window position is inside `node`.
fn inside(node: NodeRef, x: f32, y: f32) -> bool {
    let scale = node.scale().max(0.01);
    node.window_bounds().is_some_and(|b| {
        let (left, top) = (b.origin.x.0 / scale, b.origin.y.0 / scale);
        let (width, height) = (b.size.width.0 / scale, b.size.height.0 / scale);
        x >= left && x <= left + width && y >= top && y <= top + height
    })
}

impl Usage {
    /// A press on an entry, in the map or the list, that becomes a drag if the pointer moves.
    pub fn press(self, id: Id, x: f32, y: f32) {
        self.press.set_value(Some((id, x, y)));
    }

    /// The pointer moved anywhere in the block. A press that has moved far enough becomes a
    /// drag, and the block takes the pointer until the button comes up, the way a page listens
    /// on the document once a drag starts: the pointer soon leaves the entry it was pressed on.
    pub fn pointer_moved(self, ev: &mut EventCx<'_, events::PointerMove>) {
        let Some((id, x0, y0)) = self.press.get_value() else {
            return;
        };
        let (x, y) = (ev.position.x.0, ev.position.y.0);
        if self.drag.with_untracked(Option::is_none) {
            if (x - x0).abs() + (y - y0).abs() < DRAG_START {
                return;
            }
            ev.capture_pointer();
        }
        self.drag_to(id, x, y);
    }

    /// The button came up: a drag over the collector drops its entry there. The capture ends
    /// here too, also for a drag that Escape called off while the button was still down.
    pub fn pointer_released(self, ev: &mut EventCx<'_, events::PointerUp>) {
        self.press.set_value(None);
        ev.release_pointer();
        self.drop_drag();
    }

    pub fn pointer_cancelled(self, ev: &mut EventCx<'_, events::PointerCancel>) {
        self.press.set_value(None);
        self.cancel_drag();
        ev.release_pointer();
    }

    /// Moves the drag of `id` to a window position.
    fn drag_to(self, id: Id, x: f32, y: f32) {
        let (left, top) = local(self.root, x, y).unwrap_or((x, y));
        let scale = self.root.scale().max(0.01);
        let room = self
            .root
            .window_bounds()
            .map_or(f32::MAX, |b| b.size.width.0 / scale);
        self.hovered.set(None);
        self.drag.set(Some(Drag {
            id,
            x: left,
            y: top,
            over: inside(self.bin, x, y),
            room,
        }));
    }

    /// Ends a drag: over the collector, the entry goes in.
    pub fn drop_drag(self) {
        if let Some(drag) = self.drag.get_untracked() {
            self.drag.set(None);
            if drag.over {
                self.collect(drag.id);
            }
        }
    }

    pub fn cancel_drag(self) {
        self.press.set_value(None);
        self.drag.set(None);
    }

    pub fn dragging(self) -> bool {
        self.drag.with(Option::is_some)
    }

    pub fn dragging_untracked(self) -> bool {
        self.drag.with_untracked(Option::is_some)
    }
}
