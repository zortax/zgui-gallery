use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::vocab::NodeId;

/// The item a composite widget names as its active descendant.
///
/// The thumbnails, the outline and the annotations keep the focus while the keys walk their
/// rows, so the row the keys are on is not focused itself: the list names it in
/// `a11y:active_descendant`, and a screen reader reads it as though it had the focus. Each row
/// says whether it is the one.
#[derive(Copy, Clone)]
pub struct ActiveItem(RwSignal<Option<NodeRef>, LocalStorage>);

impl ActiveItem {
    pub fn new() -> Self {
        Self(RwSignal::new_local(None))
    }

    /// Keeps `node` named for as long as `active` says it is the one, and stops naming it when
    /// it is unmounted.
    pub fn track(self, node: NodeRef, active: impl Fn() -> bool + 'static) {
        let named = RenderEffect::new(move |_| self.mark(node, active()));
        on_cleanup_local(move || {
            drop(named);
            self.mark(node, false);
        });
    }

    fn mark(self, node: NodeRef, active: bool) {
        let named = self.0.get_untracked() == Some(node);
        if active && !named {
            self.0.set(Some(node));
        } else if !active && named {
            self.0.set(None);
        }
    }

    /// The item to name, tracked; `NodeId(0)` names none.
    pub fn id(self) -> NodeId {
        let node = self.0.get().and_then(|node| node.get());
        NodeId(node.map_or(0, |node| node.as_u64()))
    }
}
