//! What docking does to the split tree. Every function here is a plain transformation of
//! values, so the rules — what a drop beside a stack does, how an emptied split folds away — can
//! be read and tested apart from any view.

use super::home::Beside;
use super::panel::PanelId;
use super::tree::{Node, NodeId, Stack, Zone};

/// Keeps the panels `keep` accepts. A stack left empty goes, a split left with one child is
/// replaced by that child, and a child split running the same way as its parent is merged into
/// it, so the tree never holds a split that does nothing.
pub fn prune(node: Node, keep: &impl Fn(PanelId) -> bool) -> Option<Node> {
    match node {
        Node::Stack(mut stack) => {
            stack.retain(keep);
            (!stack.tabs.is_empty()).then_some(Node::Stack(stack))
        }
        Node::Split {
            id,
            axis,
            children,
            sizes,
        } => {
            let mut kept = Vec::new();
            let mut shares = Vec::new();
            for (child, share) in children.into_iter().zip(sizes) {
                match prune(child, keep) {
                    Some(Node::Split {
                        axis: inner,
                        children,
                        sizes,
                        ..
                    }) if inner == axis => {
                        for (child, part) in children.into_iter().zip(sizes) {
                            kept.push(child);
                            shares.push(part * share);
                        }
                    }
                    Some(child) => {
                        kept.push(child);
                        shares.push(share);
                    }
                    None => {}
                }
            }
            match kept.len() {
                0 => None,
                1 => kept.pop(),
                _ => Some(Node::Split {
                    id,
                    axis,
                    children: kept,
                    sizes: normalised(&shares),
                }),
            }
        }
    }
}

/// Puts `new` beside a node, a stack or a split, on the side and with the share `at` names. A
/// split already running that way takes it as one more child, in the node's room; otherwise the
/// node becomes a split of two. `new` is left in place when there is no such node.
pub fn place_beside(
    node: Node,
    at: Beside,
    new: &mut Option<Stack>,
    mint: &mut dyn FnMut() -> NodeId,
) -> Node {
    let Some(axis) = at.zone.axis() else {
        return node;
    };
    let before = at.zone.before();
    if node.id() == at.node
        && let Some(fresh) = new.take()
    {
        let (children, sizes) = if before {
            (
                vec![Node::Stack(fresh), node],
                vec![at.share, 1.0 - at.share],
            )
        } else {
            (
                vec![node, Node::Stack(fresh)],
                vec![1.0 - at.share, at.share],
            )
        };
        return Node::Split {
            id: mint(),
            axis,
            children,
            sizes,
        };
    }
    let Node::Split {
        id,
        axis: own,
        mut children,
        mut sizes,
    } = node
    else {
        return node;
    };
    let direct = children.iter().position(|c| c.id() == at.node);
    if own == axis
        && let Some(index) = direct
        && let Some(fresh) = new.take()
    {
        let room = sizes[index];
        sizes[index] = room * (1.0 - at.share);
        let index = if before { index } else { index + 1 };
        children.insert(index, Node::Stack(fresh));
        sizes.insert(index, room * at.share);
    } else {
        children = children
            .into_iter()
            .map(|c| place_beside(c, at, new, mint))
            .collect();
    }
    Node::Split {
        id,
        axis: own,
        children,
        sizes,
    }
}

/// Puts `new` along one edge of the whole tree, taking `share` of it.
pub fn place_at_edge(
    root: Option<Node>,
    zone: Zone,
    new: Stack,
    share: f64,
    mint: &mut dyn FnMut() -> NodeId,
) -> Node {
    let Some(axis) = zone.axis() else {
        return root.unwrap_or(Node::Stack(new));
    };
    match root {
        None => Node::Stack(new),
        Some(Node::Split {
            id,
            axis: own,
            mut children,
            sizes,
        }) if own == axis => {
            let mut sizes: Vec<f64> = sizes.iter().map(|s| s * (1.0 - share)).collect();
            let at = if zone.before() { 0 } else { children.len() };
            children.insert(at, Node::Stack(new));
            sizes.insert(at, share);
            Node::Split {
                id,
                axis,
                children,
                sizes,
            }
        }
        Some(root) => {
            let (children, sizes) = if zone.before() {
                (vec![Node::Stack(new), root], vec![share, 1.0 - share])
            } else {
                (vec![root, Node::Stack(new)], vec![1.0 - share, share])
            };
            Node::Split {
                id: mint(),
                axis,
                children,
                sizes,
            }
        }
    }
}

/// Shares that add up to one, in the proportions of `shares`.
pub fn normalised(shares: &[f64]) -> Vec<f64> {
    let total: f64 = shares.iter().sum();
    if total <= f64::EPSILON {
        return vec![1.0 / shares.len() as f64; shares.len()];
    }
    shares.iter().map(|s| s / total).collect()
}
