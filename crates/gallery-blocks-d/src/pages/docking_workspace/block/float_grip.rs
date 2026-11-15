use zgui::prelude::*;
use zgui::{component, view};

use super::dock::Dock;
use super::geometry::{Place, Px};
use super::tree::NodeId;

/// Which part of a floating stack a grip moves.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Grip {
    /// The empty part of the tab strip: the whole stack.
    Move,
    Right,
    Bottom,
    Corner,
}

impl Grip {
    const fn class(self) -> &'static str {
        match self {
            Self::Move => "dockw-grip dockw-grip--move",
            Self::Right => "dockw-grip dockw-grip--right",
            Self::Bottom => "dockw-grip dockw-grip--bottom",
            Self::Corner => "dockw-grip dockw-grip--corner",
        }
    }

    /// The rectangle `from` becomes when the pointer has moved by `dx`, `dy`.
    fn apply(self, from: Px, dx: f32, dy: f32) -> Px {
        match self {
            Self::Move => Px {
                x: from.x + dx,
                y: from.y + dy,
                ..from
            },
            Self::Right => Px {
                w: from.w + dx,
                ..from
            },
            Self::Bottom => Px {
                h: from.h + dy,
                ..from
            },
            Self::Corner => Px {
                w: from.w + dx,
                h: from.h + dy,
                ..from
            },
        }
    }
}

/// A handle that moves or resizes a floating stack, for the pointer; the keyboard docks a
/// floating panel back from its menu instead.
///
/// The press captures the pointer, so the drag goes on when the pointer leaves the handle, and
/// the capture is let go on release. Double clicking the strip docks the stack's panel back.
#[component]
pub fn FloatGrip(dock: Dock, id: NodeId, grip: Grip) -> impl IntoView {
    let start = StoredValue::new_local(None::<(f32, f32, Px)>);

    view! {
        box(
            class = grip.class(),
            a11y:hidden = true,
            on:pointer_down = move |ev| {
                if ev.button != Some(PointerButton::Primary) {
                    return;
                }
                let Some(Place::Floating(rect)) = dock.placed(id).map(|p| p.place) else { return };
                ev.stop_propagation();
                ev.capture_pointer();
                start.set_value(Some((ev.position.x.0, ev.position.y.0, rect)));
                dock.gesture.set(true);
                if let Some(panel) = dock.placed(id).map(|p| p.active) {
                    dock.focus(panel);
                }
            },
            on:pointer_move = move |ev| {
                if let Some((x, y, from)) = start.get_value() {
                    let to = grip.apply(from, ev.position.x.0 - x, ev.position.y.0 - y);
                    dock.place_float(id, to);
                }
            },
            on:pointer_up = move |ev| {
                if start.get_value().is_some() {
                    start.set_value(None);
                    ev.release_pointer();
                    dock.gesture.set(false);
                }
            },
            on:pointer_cancel = move |ev| {
                start.set_value(None);
                ev.release_pointer();
                dock.gesture.set(false);
            },
            on:double_click = move |_| {
                if grip == Grip::Move
                    && let Some(panel) = dock.placed(id).map(|p| p.active)
                {
                    dock.dock_back(panel);
                }
            }
        ) {}
    }
}
