use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::drag_ghost::DragGhostProps;
use super::drop_overlay::DropOverlayProps;
use super::empty_dock::EmptyDockProps;
use super::geometry::Divider;
use super::panel::PanelId;
use super::panel_body::PanelBodyProps;
use super::splitter::SplitterProps;
use super::stack_frame::StackFrameProps;
use super::tree::NodeId;
use super::workspace::Workspace;

/// The dock: every stack's frame, every panel's body, the dividers, and the overlay a drag
/// draws. All of them are absolutely placed from the layout, in two flat keyed lists, so a change
/// to the tree moves elements rather than rebuilding them: a panel docked somewhere new keeps
/// its scroll position and its editor, and glides there.
#[component]
pub fn DockField(ws: Workspace) -> impl IntoView {
    let dock = ws.dock;
    let gesture = move || dock.gesture.get().then(|| "true".to_owned());
    let current = move || {
        dock.arranged
            .with(|a| a.stacks.iter().map(|s| s.id).collect::<Vec<_>>())
    };
    // A stack that leaves the layout stays listed until its frame has faded out.
    let leaving = RwSignal::new_local(Vec::<NodeId>::new());
    let seen = StoredValue::new_local(Vec::<NodeId>::new());
    let watch = RenderEffect::new(move |_| {
        let now = current();
        let gone: Vec<NodeId> =
            seen.with_value(|s| s.iter().copied().filter(|id| !now.contains(id)).collect());
        if !gone.is_empty() || leaving.with_untracked(|l| l.iter().any(|id| now.contains(id))) {
            leaving.update(|l| {
                l.retain(|id| !now.contains(id) && !gone.contains(id));
                l.extend(gone);
            });
        }
        seen.set_value(now);
    });
    on_cleanup_local(move || drop(watch));
    let faded = UnsyncCallback::new(move |id: NodeId| {
        leaving.try_update(|l| l.retain(|x| *x != id));
    });
    // Each stack's frame, then the bodies of its panels, in reading order, so Tab goes through
    // one stack's strip and panel before the next; then the frames fading out, and the bodies of
    // closed panels.
    let items = move || {
        let mut out = Vec::new();
        dock.arranged.with(|a| {
            for stack in &a.stacks {
                out.push(Item::Frame(stack.id));
                out.extend(stack.tabs.iter().map(|p| Item::Body(*p)));
            }
        });
        let gone = leaving.with(|l| l.iter().map(|id| Item::Frame(*id)).collect::<Vec<_>>());
        let closed = PanelId::ALL.map(Item::Body);
        for item in gone.into_iter().chain(closed) {
            if !out.contains(&item) {
                out.push(item);
            }
        }
        out
    };
    let rulers = PanelId::ALL
        .into_iter()
        .map(|panel| {
            view! { text(node_ref = dock.rulers[panel as usize]) {{panel.title()}} }.into_view()
        })
        .collect::<Vec<_>>();
    let dividers = move || {
        dock.arranged
            .with(|a| a.dividers.iter().map(Divider::key).collect::<Vec<_>>())
    };
    view! {
        box(class = "dockw-dock") {
            box(node_ref = dock.field, class = "dockw-field", attr:data-gesture = gesture) {
                box(class = "dockw-rulers", a11y:hidden = true) {{rulers}}
                EmptyDock(dock = dock)
                for item in move || items(), key = |item: &Item| *item {
                    {match item {
                        Item::Frame(id) => AnyView::new(view! { StackFrame(ws = ws, id = id, gone = faded) }),
                        Item::Body(panel) => AnyView::new(view! { PanelBody(ws = ws, panel = panel) }),
                    }}
                }
                for key in move || dividers(), key = |key: &(NodeId, usize)| *key {
                    Splitter(dock = dock, split = key.0, index = key.1)
                }
                DropOverlay(dock = dock)
                DragGhost(dock = dock)
            }
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
enum Item {
    Frame(NodeId),
    Body(PanelId),
}
