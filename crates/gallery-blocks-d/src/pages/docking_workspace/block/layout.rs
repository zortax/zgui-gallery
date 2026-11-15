//! The whole layout as one value: the docked tree, the floating stacks, the maximised stack and
//! the panels that were popped out into windows of their own.

use super::home::{Beside, Home};
use super::panel::PanelId;
use super::targets::EDGE_SHARE;
use super::tree::{Node, NodeId, Stack, Zone};
use super::tree_ops::{place_at_edge, place_beside, prune};

/// A stack floating over the docked ones, at a place in CSS pixels from the dock's corner.
#[derive(Clone, PartialEq, Debug)]
pub struct Float {
    pub stack: Stack,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The layout. It is one value in one signal: every view of the workspace is derived from it,
/// the Layout panel prints it, and a preset is simply another value of it.
#[derive(Clone, PartialEq, Debug)]
pub struct Layout {
    pub root: Option<Node>,
    /// The floating stacks, the last one on top.
    pub floats: Vec<Float>,
    pub maximized: Option<NodeId>,
    pub popped: Vec<PanelId>,
}

impl Layout {
    pub fn stack(&self, id: NodeId) -> Option<&Stack> {
        self.root
            .as_ref()
            .and_then(|root| root.stack(id))
            .or_else(|| self.floats.iter().map(|f| &f.stack).find(|s| s.id == id))
    }

    pub fn stack_mut(&mut self, id: NodeId) -> Option<&mut Stack> {
        if let Some(stack) = self.root.as_mut().and_then(|root| root.stack_mut(id)) {
            return Some(stack);
        }
        self.floats
            .iter_mut()
            .map(|f| &mut f.stack)
            .find(|s| s.id == id)
    }

    /// Every stack, docked ones first.
    pub fn stacks(&self) -> Vec<&Stack> {
        let mut out = Vec::new();
        if let Some(root) = &self.root {
            root.stacks(&mut out);
        }
        out.extend(self.floats.iter().map(|f| &f.stack));
        out
    }

    /// The stack `panel` is a tab of.
    pub fn stack_of(&self, panel: PanelId) -> Option<NodeId> {
        self.stacks()
            .into_iter()
            .find(|s| s.tabs.contains(&panel))
            .map(|s| s.id)
    }

    pub fn floating(&self, id: NodeId) -> bool {
        self.floats.iter().any(|f| f.stack.id == id)
    }

    /// Whether `panel` is somewhere in the layout: docked, floating or in a window.
    pub fn is_open(&self, panel: PanelId) -> bool {
        self.stack_of(panel).is_some() || self.popped.contains(&panel)
    }

    /// Keeps the panels `keep` accepts, folding away whatever that empties.
    pub fn retain(&mut self, keep: impl Fn(PanelId) -> bool) {
        self.root = self.root.take().and_then(|root| prune(root, &keep));
        for float in &mut self.floats {
            float.stack.retain(&keep);
        }
        self.floats.retain(|f| !f.stack.tabs.is_empty());
        if let Some(id) = self.maximized
            && self.root.as_ref().and_then(|r| r.stack(id)).is_none()
        {
            self.maximized = None;
        }
    }

    /// Folds away any split a change left with one child or with a child running its own way.
    pub fn normalise(&mut self) {
        self.retain(|_| true);
    }

    /// Where every docked panel is, for putting it back there later.
    pub fn homes(&self) -> Vec<(PanelId, Home)> {
        let mut out = Vec::new();
        if let Some(root) = &self.root {
            root.homes(None, &mut out);
        }
        out
    }

    /// Whether two layouts place the same panels alike. Which tab a stack shows is not part of
    /// it: switching tabs does not modify a layout.
    pub fn same_arrangement(&self, other: &Self) -> bool {
        let roots = match (&self.root, &other.root) {
            (Some(a), Some(b)) => a.same_shape(b),
            (a, b) => a.is_none() && b.is_none(),
        };
        let floats = |l: &Self| -> Vec<_> {
            l.floats
                .iter()
                .map(|f| (f.stack.id, f.stack.tabs.clone(), f.x, f.y, f.w, f.h))
                .collect()
        };
        roots
            && floats(self) == floats(other)
            && self.maximized == other.maximized
            && self.popped == other.popped
    }

    /// Takes `panel` out of wherever it is docked or floating.
    pub fn take(&mut self, panel: PanelId) {
        self.retain(|p| p != panel);
    }

    /// Adds `panel` to the tabs of stack `id` at `index`, and shows it.
    pub fn add_to(&mut self, id: NodeId, panel: PanelId, index: Option<usize>) -> bool {
        match self.stack_mut(id) {
            Some(stack) => {
                stack.insert(panel, index);
                true
            }
            None => false,
        }
    }

    /// Puts the new stack `fresh` beside a docked node, or along the right edge when that node
    /// has gone.
    pub fn split(&mut self, at: Beside, fresh: Stack, mint: &mut dyn FnMut() -> NodeId) {
        let mut fresh = Some(fresh);
        if let Some(root) = self.root.take() {
            self.root = Some(place_beside(root, at, &mut fresh, mint));
        }
        match fresh {
            Some(fresh) => self.edge(Zone::Right, fresh, mint),
            None => self.maximized = None,
        }
    }

    /// Puts the new stack `fresh` along an edge of the whole dock.
    pub fn edge(&mut self, zone: Zone, fresh: Stack, mint: &mut dyn FnMut() -> NodeId) {
        self.root = Some(place_at_edge(
            self.root.take(),
            zone,
            fresh,
            f64::from(EDGE_SHARE),
            mint,
        ));
        self.maximized = None;
    }

    /// Brings the floating stack `id` to the top.
    pub fn raise(&mut self, id: NodeId) {
        if let Some(at) = self.floats.iter().position(|f| f.stack.id == id)
            && at + 1 != self.floats.len()
        {
            let float = self.floats.remove(at);
            self.floats.push(float);
        }
    }
}
