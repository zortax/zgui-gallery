//! The dock's measurements and items. The dock has one fixed width: magnifying an icon scales
//! it with a transform, so the bar never grows and nothing beside it moves.

use super::apps::{APPS, App};

/// The width each icon owns in the bar.
pub const SLOT: f32 = 56.0;
/// The bar's padding on either side.
pub const PAD: f32 = 8.0;
/// The room the line between the applications and Trash takes.
pub const DIVIDER: f32 = 17.0;
pub const HEIGHT: f32 = 64.0;
/// How far the bar sits above the bottom of the screen.
pub const BOTTOM: f32 = 8.0;
/// What maximized and tiled windows leave free for the dock.
pub const ROOM: f32 = HEIGHT + BOTTOM + 12.0;
/// How large the icon under the pointer gets, and how far the effect reaches.
pub const MAGNIFY: f32 = 0.4;
pub const REACH: f32 = 72.0;

/// What sits in the dock.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum DockItem {
    Open(App),
    Trash,
    Overview,
}

/// Every item, left to right: the applications, a divider, Trash and the overview.
pub fn items() -> Vec<DockItem> {
    let mut items: Vec<DockItem> = APPS.iter().map(|&app| DockItem::Open(app)).collect();
    items.push(DockItem::Trash);
    items.push(DockItem::Overview);
    items
}

/// How many items there are.
pub const COUNT: usize = APPS.len() + 2;

/// The bar's width.
pub const WIDTH: f32 = 2.0 * PAD + COUNT as f32 * SLOT + DIVIDER;

/// The centre of item `index`, from the bar's left edge.
pub fn centre(index: usize) -> f32 {
    let divider = if index >= APPS.len() { DIVIDER } else { 0.0 };
    PAD + divider + index as f32 * SLOT + SLOT / 2.0
}

/// How much an icon `distance` pixels from the pointer is magnified: one at a distance, up to
/// `1 + MAGNIFY` right under it, falling off smoothly so its neighbours grow a little too.
pub fn magnification(distance: f32) -> f32 {
    let t = distance / REACH;
    1.0 + MAGNIFY * (-t * t).exp()
}
