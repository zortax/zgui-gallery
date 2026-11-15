use zgui::prelude::*;
use zgui::{component, view};

use super::dock_tab::DockTabProps;
use super::float_grip::{FloatGripProps, Grip};
use super::panel::PanelId;
use super::stack_actions::StackActionsProps;
use super::tree::NodeId;
use super::workspace::Workspace;

/// A stack's tabs and its actions. The tabs are placed along the strip by index, so a reorder
/// slides them; on a floating stack the empty part of the strip is the handle it is moved by.
#[component]
pub fn TabStrip(ws: Workspace, id: NodeId) -> impl IntoView {
    let dock = ws.dock;
    let tabs = move || dock.placed(id).map(|p| p.tabs).unwrap_or_default();
    let floating = move || dock.placed(id).is_some_and(|p| p.floating());

    view! {
        row(class = "dockw-strip") {
            box(class = "dockw-strip__tabs", a11y:role = {Role::TabList}) {
                if move || floating() {
                    FloatGrip(dock = dock, id = id, grip = Grip::Move)
                } else {}
                for panel in move || tabs(), key = |panel: &PanelId| *panel {
                    DockTab(ws = ws, stack = id, panel = panel)
                }
            }
            StackActions(ws = ws, id = id)
        }
    }
}
