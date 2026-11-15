use super::dock::Dock;
use super::studio::Studio;

/// The docking state and the content state together: what a panel needs to be drawn anywhere,
/// in the dock or in a window of its own.
#[derive(Copy, Clone)]
pub struct Workspace {
    pub dock: Dock,
    pub studio: Studio,
}
