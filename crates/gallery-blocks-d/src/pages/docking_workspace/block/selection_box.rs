use zgui::prelude::*;
use zgui::{component, view};

use super::data::{SCENE_H, SCENE_W, SceneNode};
use super::geometry::pct;
use super::workspace::Workspace;

/// The outline of the selected node on the stage, with its eight handles and its name. It is
/// placed in shares of the stage like the node itself, and passes presses through to the stage.
#[component]
pub fn SelectionBox(ws: Workspace) -> impl IntoView {
    let studio = ws.studio;
    let node = move || studio.node(studio.selected.get());
    let at = move |pick: fn(&SceneNode) -> f64, of: f64| node().map(|n| pct(pick(&n) / of));
    let handles = ["nw", "n", "ne", "e", "se", "s", "sw", "w"]
        .into_iter()
        .map(|corner| {
            view! { box(class = "dockw-select__handle", attr:data-at = corner) }.into_view()
        })
        .collect::<Vec<_>>();

    view! {
        box(
            class = "dockw-select",
            a11y:hidden = true,
            style:left = move || at(|n| n.x, SCENE_W),
            style:top = move || at(|n| n.y, SCENE_H),
            style:width = move || at(|n| n.w, SCENE_W),
            style:height = move || at(|n| n.h, SCENE_H),
            style:transform = move || node().map(|n| format!("rotate({:.1}deg)", n.rotation))
        ) {
            {handles}
            box(class = "dockw-select__name") { text {{move || node().map(|n| n.name)}} }
        }
    }
}
