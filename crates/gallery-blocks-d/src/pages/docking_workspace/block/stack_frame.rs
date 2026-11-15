use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::*;

use super::float_grip::{FloatGripProps, Grip};
use super::geometry::{Placed, slot, z_frame};
use super::tab_strip::TabStripProps;
use super::tree::NodeId;
use super::workspace::Workspace;

/// The frame of one stack: its card and tab strip, placed where the layout puts the stack. The
/// panel showing in it is not a child: bodies are placed over their frames separately, so moving
/// a tab to another stack moves nothing but rectangles.
///
/// A stack that leaves the layout fades out where it was: `Presence` keeps the frame mounted
/// until its exit transition ends, and `gone` is told once it has.
#[component]
pub fn StackFrame(ws: Workspace, id: NodeId, gone: UnsyncCallback<NodeId>) -> impl IntoView {
    let dock = ws.dock;
    let present = Signal::derive_local(move || dock.placed(id).is_some());
    let surface = NodeRef::new();

    view! {
        Presence(present = present, surface = surface) {
            Frame(ws = ws, id = id, surface = surface, gone = gone)
        }
    }
}

#[component]
fn Frame(
    ws: Workspace,
    id: NodeId,
    surface: NodeRef,
    gone: UnsyncCallback<NodeId>,
) -> impl IntoView {
    let dock = ws.dock;
    let presence = use_presence();
    let leaving = move || presence.is_some_and(|p| p.state().is_leaving());
    // Where the stack is, or where it was last while it fades out.
    let placed = Memo::new(move |last: Option<&Option<Placed>>| {
        dock.placed(id).or_else(|| last.cloned().flatten())
    });
    let side = move |edge: usize| placed.with(|p| p.as_ref().map(|p| slot(p.place)[edge].clone()));
    let floating = move || placed.with(|p| p.as_ref().is_some_and(Placed::floating));
    let layer = move || placed.with(|p| p.as_ref().map(|p| p.layer));
    let on = |yes: bool| yes.then(|| "true".to_owned());
    on_cleanup_local(move || gone.run(id));

    view! {
        box(
            node_ref = surface,
            class = "dockw-slot dockw-frame",
            style:left = move || side(0),
            style:top = move || side(1),
            style:width = move || side(2),
            style:height = move || side(3),
            style:z-index = move || if leaving() { Some("0".to_owned()) } else { layer().map(|l| z_frame(l).to_string()) },
            attr:data-state = move || presence.map(|p| p.state_name().to_owned()),
            attr:data-floating = move || on(floating()),
            attr:data-maximized = move || on(layer() == Some(1)),
            attr:data-focused = move || on(dock.focused_stack(id))
        ) {
            box(class = "dockw-card") {
                TabStrip(ws = ws, id = id)
                if move || floating() {
                    FloatGrip(dock = dock, id = id, grip = Grip::Right)
                    FloatGrip(dock = dock, id = id, grip = Grip::Bottom)
                    FloatGrip(dock = dock, id = id, grip = Grip::Corner)
                } else {}
            }
        }
    }
}
