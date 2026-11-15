use zgui::prelude::*;
use zgui::{component, view};

use super::dock::Dock;
use super::geometry::{Divider, pct};
use super::tree::{Axis, NodeId};

/// The boundary between child `index` and the next of split `split`. Dragging it trades room
/// between those two children only, so nothing else in the dock moves.
#[component]
pub fn Splitter(dock: Dock, split: NodeId, index: usize) -> impl IntoView {
    let divider = move || {
        dock.arranged.with(|a| {
            a.dividers
                .iter()
                .find(|d| d.key() == (split, index))
                .copied()
        })
    };
    let row = move || divider().is_some_and(|d| d.axis == Axis::Row);
    let place = move |pick: fn(&Divider) -> Option<f64>| divider().as_ref().and_then(pick).map(pct);
    // Where the drag started along the split, the shares and the children's minimums then, and
    // the split's length.
    let start = StoredValue::new_local(None::<(f32, (Vec<f64>, Vec<f64>), f64)>);

    let length = move |d: &Divider| {
        let (w, h) = dock.field_px();
        match d.axis {
            Axis::Row => d.area.w * f64::from(w),
            Axis::Column => d.area.h * f64::from(h),
        }
    };
    // The shares after moving the boundary by `delta` of the split. Neither child goes below its
    // minimum, which for a child that is split again is the room all of its own children need.
    let moved = move |(sizes, mins): &(Vec<f64>, Vec<f64>), delta: f64, length: f64| {
        let mut sizes = sizes.clone();
        let pair = sizes[index] + sizes[index + 1];
        let (low, high) = (
            mins[index] / length.max(1.0),
            pair - mins[index + 1] / length.max(1.0),
        );
        if low <= high {
            sizes[index] = (sizes[index] + delta).clamp(low, high);
            sizes[index + 1] = pair - sizes[index];
        }
        sizes
    };

    view! {
        control(
            class = "dockw-splitter",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Splitter},
            a11y:label = "Resize the panels",
            attr:data-axis = move || Some(if row() { "row" } else { "column" }.to_owned()),
            style:left = move || place(|d| Some(if d.axis == Axis::Row { d.area.x + d.at * d.area.w } else { d.area.x })),
            style:top = move || place(|d| Some(if d.axis == Axis::Row { d.area.y } else { d.area.y + d.at * d.area.h })),
            style:width = move || place(|d| (d.axis == Axis::Column).then_some(d.area.w)),
            style:height = move || place(|d| (d.axis == Axis::Row).then_some(d.area.h)),
            on:pointer_down = move |ev| {
                if ev.button != Some(PointerButton::Primary) {
                    return;
                }
                let (Some(d), Some(shares)) = (divider(), dock.shares(split)) else { return };
                let at = if d.axis == Axis::Row { ev.position.x.0 } else { ev.position.y.0 };
                ev.capture_pointer();
                start.set_value(Some((at, shares, length(&d))));
                dock.gesture.set(true);
            },
            on:pointer_move = move |ev| {
                let (Some((from, shares, len)), Some(d)) = (start.get_value(), divider()) else { return };
                let at = if d.axis == Axis::Row { ev.position.x.0 } else { ev.position.y.0 };
                dock.resize(split, moved(&shares, f64::from(at - from) / len.max(1.0), len));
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
            on:key_down = move |ev| {
                let back = if row() { NamedKey::ArrowLeft } else { NamedKey::ArrowUp };
                let ahead = if row() { NamedKey::ArrowRight } else { NamedKey::ArrowDown };
                let step = match &ev.key {
                    Key::Named(key) if *key == back => -0.02,
                    Key::Named(key) if *key == ahead => 0.02,
                    _ => return,
                };
                ev.prevent_default();
                ev.stop_propagation();
                if let (Some(d), Some(shares)) = (divider(), dock.shares(split)) {
                    dock.resize(split, moved(&shares, step, length(&d)));
                }
            }
        ) {
            box(class = "dockw-splitter__line")
        }
    }
}
