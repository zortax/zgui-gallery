use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;

/// Scrolls `port` so the row at `index` is in view, with one more row beside it on the side it
/// came in from. Rows `height` CSS pixels tall are placed with transforms, which a port cannot
/// scroll to, so it is scrolled to an offset worked out from the index.
pub fn keep_row_in_view(port: NodeRef, index: usize, height: f32) {
    let view = port.scroll_position();
    let scale = port.scale().max(0.001);
    let (top, seen) = (view.offset.y.0 / scale, view.scrollport.height.0 / scale);
    let at = index as f32 * height;
    let to = if at < top {
        at - height
    } else if at + height > top + seen {
        at + 2.0 * height - seen
    } else {
        return;
    };
    let offset = Point::new(DevicePx(0.0), DevicePx(to.max(0.0) * scale));
    port.scroll_to(ScrollTarget::Offset(offset), ScrollBehavior::Smooth);
}
